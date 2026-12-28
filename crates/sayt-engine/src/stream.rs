//! Bounded, independent PCM streams. The audio callback is the sole consumer;
//! file/network reads and MP3 decoding stay on dedicated worker threads.

use std::{
    fs::File,
    io::{self, Read},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering},
        mpsc::{self, Receiver, SyncSender, TrySendError},
        Arc, OnceLock,
    },
    thread,
    time::Duration,
};

use reqwest::{
    blocking::Client,
    header::{CONTENT_RANGE, RANGE},
    redirect, StatusCode, Url,
};
use sayt_decode::Mp3FrameReader;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::decoder::StereoFrame;

const CAPACITY_FRAMES: usize = 131_072;
const START_FRAMES: usize = 4_096;
const WORKER_WAIT: Duration = Duration::from_millis(4);
const CHANNEL_POLL: Duration = Duration::from_millis(100);
const RANGE_CHUNK_BYTES: u64 = 256 * 1024;
const NETWORK_QUEUE_CHUNKS: usize = 4;
const MAX_METADATA_BYTES: u64 = 256 * 1024;
const MAX_REDIRECTS: usize = 5;
const HTTP_TIMEOUT: Duration = Duration::from_secs(30);
const HTTP_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

const RUNNING: u8 = 0;
const FINISHED: u8 = 1;
const FAILED: u8 = 2;
const CANCELLED: u8 = 3;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum StreamState {
    Buffering,
    Ready,
    Rebuffering,
    Ended,
    Failed,
    Cancelled,
}

#[derive(Clone, Debug)]
pub(crate) struct StreamAttribution {
    pub(crate) licensor: String,
    pub(crate) copyright_line: String,
    pub(crate) permalink: String,
    pub(crate) license_notice: String,
}

#[derive(Debug)]
struct StreamBuffer {
    frames: Box<[AtomicU64]>,
    read: AtomicUsize,
    written: AtomicUsize,
    terminal: AtomicU8,
    buffering: AtomicBool,
    started: AtomicBool,
    sample_rate: AtomicU32,
    channels: AtomicUsize,
    error: OnceLock<String>,
    attribution: OnceLock<StreamAttribution>,
}

impl StreamBuffer {
    fn new() -> Self {
        Self {
            frames: (0..CAPACITY_FRAMES).map(|_| AtomicU64::new(0)).collect(),
            read: AtomicUsize::new(0),
            written: AtomicUsize::new(0),
            terminal: AtomicU8::new(RUNNING),
            buffering: AtomicBool::new(true),
            started: AtomicBool::new(false),
            sample_rate: AtomicU32::new(0),
            channels: AtomicUsize::new(0),
            error: OnceLock::new(),
            attribution: OnceLock::new(),
        }
    }

    fn available(&self) -> usize {
        let read = self.read.load(Ordering::Relaxed);
        self.written.load(Ordering::Acquire).wrapping_sub(read)
    }

    fn set_format(&self, sample_rate: u32, channels: u16) {
        self.sample_rate.store(sample_rate, Ordering::Release);
        self.channels
            .store(usize::from(channels), Ordering::Release);
    }

    // Called by the producer only, including during initial prefill.
    fn push(&self, frame: StereoFrame) -> bool {
        let written = self.written.load(Ordering::Relaxed);
        let read = self.read.load(Ordering::Acquire);
        if written.wrapping_sub(read) >= CAPACITY_FRAMES {
            return false;
        }
        let packed = u64::from(frame.left.to_bits()) | (u64::from(frame.right.to_bits()) << 32);
        self.frames[written & (CAPACITY_FRAMES - 1)].store(packed, Ordering::Relaxed);
        self.written
            .store(written.wrapping_add(1), Ordering::Release);
        true
    }

    // Called by the consumer only after checking availability.
    fn peek(&self, offset: usize) -> StereoFrame {
        let read = self.read.load(Ordering::Relaxed);
        let packed =
            self.frames[read.wrapping_add(offset) & (CAPACITY_FRAMES - 1)].load(Ordering::Relaxed);
        StereoFrame {
            left: f32::from_bits(packed as u32),
            right: f32::from_bits((packed >> 32) as u32),
        }
    }

    fn consume(&self, count: usize) {
        let read = self.read.load(Ordering::Relaxed);
        self.read.store(read.wrapping_add(count), Ordering::Release);
    }

    fn fail(&self, error: String) {
        let _ = self.error.set(error);
        let _ =
            self.terminal
                .compare_exchange(RUNNING, FAILED, Ordering::Release, Ordering::Relaxed);
    }
}

#[derive(Clone, Debug)]
enum StreamOrigin {
    LocalMp3(PathBuf),
    Provider {
        provider_id: String,
        track_id: String,
    },
}

#[derive(Debug)]
pub(crate) struct StreamSource {
    origin: StreamOrigin,
    buffer: Arc<StreamBuffer>,
    cancelled: Arc<AtomicBool>,
}

impl StreamSource {
    pub(crate) fn open(path: &Path) -> Result<(Self, u32, u16), String> {
        let file =
            File::open(path).map_err(|error| format!("Could not open MP3 audio: {error}"))?;
        let mut reader = Mp3FrameReader::new(file);
        let buffer = Arc::new(StreamBuffer::new());
        let cancelled = Arc::new(AtomicBool::new(false));
        let first = reader
            .next_frame()?
            .ok_or("The MP3 contains no decodable audio.")?;
        let sample_rate = first.sample_rate;
        let channels = first.channels;
        buffer.set_format(sample_rate, channels);
        for frame in first.stereo_frames() {
            if !buffer.push(frame) {
                return Err("The first MP3 frame exceeds the stream buffer.".into());
            }
        }
        spawn_mp3_reader_worker(reader, Arc::clone(&buffer), Arc::clone(&cancelled))?;
        Ok((
            Self {
                origin: StreamOrigin::LocalMp3(path.to_path_buf()),
                buffer,
                cancelled,
            },
            sample_rate,
            channels,
        ))
    }

    pub(crate) fn open_audius(track_id: &str) -> Result<Self, String> {
        validate_audius_track_id(track_id)?;
        let buffer = Arc::new(StreamBuffer::new());
        let cancelled = Arc::new(AtomicBool::new(false));
        let (sender, receiver) = mpsc::sync_channel(NETWORK_QUEUE_CHUNKS);

        // The decoder blocks only on its own worker thread while waiting for network chunks.
        // The callback never observes this channel or performs any waiting.
        let reader = Mp3FrameReader::new(NetworkChunkReader::new(receiver, Arc::clone(&cancelled)));
        spawn_mp3_reader_worker(reader, Arc::clone(&buffer), Arc::clone(&cancelled))?;

        let worker_buffer = Arc::clone(&buffer);
        let worker_cancelled = Arc::clone(&cancelled);
        let id = track_id.to_string();
        thread::Builder::new()
            .name("sayt-audius-network".into())
            .spawn(move || {
                run_audius_network_worker(id, sender, worker_buffer, worker_cancelled);
            })
            .map_err(|error| {
                cancelled.store(true, Ordering::Release);
                buffer.fail(format!(
                    "Could not start the Audius network worker: {error}"
                ));
                format!("Could not start the Audius network worker: {error}")
            })?;

        Ok(Self {
            origin: StreamOrigin::Provider {
                provider_id: "audius".to_string(),
                track_id: track_id.to_string(),
            },
            buffer,
            cancelled,
        })
    }

    pub(crate) fn reopen(&self) -> Result<Self, String> {
        match &self.origin {
            StreamOrigin::LocalMp3(path) => Self::open(path).map(|(source, _, _)| source),
            StreamOrigin::Provider {
                provider_id,
                track_id,
            } => crate::provider::ProviderRegistry.open(provider_id, track_id),
        }
    }

    pub(crate) fn provider_id(&self) -> Option<&str> {
        match &self.origin {
            StreamOrigin::Provider { provider_id, .. } => Some(provider_id.as_str()),
            StreamOrigin::LocalMp3(_) => None,
        }
    }

    pub(crate) fn sample_rate(&self) -> Option<u32> {
        let value = self.buffer.sample_rate.load(Ordering::Acquire);
        (value > 0).then_some(value)
    }

    pub(crate) fn channels(&self) -> Option<u16> {
        let value = self.buffer.channels.load(Ordering::Acquire);
        u16::try_from(value).ok().filter(|channels| *channels > 0)
    }

    pub(crate) fn attribution(&self) -> Option<StreamAttribution> {
        self.buffer.attribution.get().cloned()
    }

    pub(crate) fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
        self.buffer.terminal.store(CANCELLED, Ordering::Release);
    }

    pub(crate) fn state(&self) -> StreamState {
        let terminal = self.buffer.terminal.load(Ordering::Acquire);
        match terminal {
            FAILED => StreamState::Failed,
            CANCELLED => StreamState::Cancelled,
            FINISHED if self.buffer.available() == 0 => StreamState::Ended,
            FINISHED => StreamState::Ready,
            _ if self.buffer.buffering.load(Ordering::Acquire)
                && self.buffer.available() < START_FRAMES =>
            {
                if self.buffer.started.load(Ordering::Acquire) {
                    StreamState::Rebuffering
                } else {
                    StreamState::Buffering
                }
            }
            _ => StreamState::Ready,
        }
    }

    pub(crate) fn error(&self) -> Option<String> {
        self.buffer.error.get().cloned()
    }

    /// Resample from the rolling buffer. An underrun leaves the cursor unchanged.
    pub(crate) fn next_sample(&self, position: f64, increment: f64) -> StreamSample {
        let terminal = self.buffer.terminal.load(Ordering::Acquire);
        if terminal == FAILED || terminal == CANCELLED {
            return StreamSample::Ended;
        }
        let available = self.buffer.available();
        if terminal == FINISHED && available == 0 {
            return StreamSample::Ended;
        }
        let fraction = position.fract();
        let advance = (fraction + increment).floor() as usize;
        let required = advance.max(2);
        let buffering = self.buffer.buffering.load(Ordering::Relaxed);
        if terminal != FINISHED && (available < required || (buffering && available < START_FRAMES))
        {
            self.buffer.buffering.store(true, Ordering::Release);
            return StreamSample::Waiting;
        }
        if available == 0 {
            return StreamSample::Waiting;
        }
        self.buffer.buffering.store(false, Ordering::Release);
        self.buffer.started.store(true, Ordering::Release);
        let first = self.buffer.peek(0);
        let second = self.buffer.peek(usize::from(available > 1));
        let mix = fraction as f32;
        self.buffer.consume(advance.min(available));
        StreamSample::Frame(StereoFrame {
            left: first.left + (second.left - first.left) * mix,
            right: first.right + (second.right - first.right) * mix,
        })
    }
}

impl Drop for StreamSource {
    fn drop(&mut self) {
        self.cancel();
    }
}

fn spawn_mp3_reader_worker<R>(
    mut reader: Mp3FrameReader<R>,
    buffer: Arc<StreamBuffer>,
    cancelled: Arc<AtomicBool>,
) -> Result<(), String>
where
    R: Read + Send + 'static,
{
    thread::Builder::new()
        .name("sayt-mp3-decoder".into())
        .spawn(move || {
            let mut expected_format: Option<(u32, u16)> = None;
            while !cancelled.load(Ordering::Acquire)
                && buffer.terminal.load(Ordering::Acquire) == RUNNING
            {
                match reader.next_frame() {
                    Ok(Some(decoded)) => {
                        let format = (decoded.sample_rate, decoded.channels);
                        if let Some(expected) = expected_format {
                            if expected != format {
                                buffer
                                    .fail("The MP3 stream changed sample format mid-track.".into());
                                return;
                            }
                        } else {
                            expected_format = Some(format);
                            buffer.set_format(format.0, format.1);
                        }
                        for frame in decoded.stereo_frames() {
                            loop {
                                if cancelled.load(Ordering::Acquire)
                                    || buffer.terminal.load(Ordering::Acquire) != RUNNING
                                {
                                    return;
                                }
                                if buffer.push(frame) {
                                    break;
                                }
                                thread::sleep(WORKER_WAIT);
                            }
                        }
                    }
                    Ok(None) => {
                        let _ = buffer.terminal.compare_exchange(
                            RUNNING,
                            FINISHED,
                            Ordering::Release,
                            Ordering::Relaxed,
                        );
                        return;
                    }
                    Err(error) => {
                        if !cancelled.load(Ordering::Acquire) {
                            buffer.fail(error);
                        }
                        return;
                    }
                }
            }
        })
        .map_err(|error| format!("Could not start the MP3 decoder: {error}"))?;
    Ok(())
}

enum NetworkChunk {
    Data(Vec<u8>),
    Finished,
    Failed(String),
}

struct NetworkChunkReader {
    receiver: Receiver<NetworkChunk>,
    cancelled: Arc<AtomicBool>,
    current: Vec<u8>,
    offset: usize,
    ended: bool,
}

impl NetworkChunkReader {
    fn new(receiver: Receiver<NetworkChunk>, cancelled: Arc<AtomicBool>) -> Self {
        Self {
            receiver,
            cancelled,
            current: Vec::new(),
            offset: 0,
            ended: false,
        }
    }
}

impl Read for NetworkChunkReader {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        if output.is_empty() {
            return Ok(0);
        }
        loop {
            if self.cancelled.load(Ordering::Acquire) {
                return Err(io::Error::new(
                    io::ErrorKind::Interrupted,
                    "Audius stream cancelled",
                ));
            }
            if self.offset < self.current.len() {
                let count = output.len().min(self.current.len() - self.offset);
                output[..count].copy_from_slice(&self.current[self.offset..self.offset + count]);
                self.offset += count;
                return Ok(count);
            }
            if self.ended {
                return Ok(0);
            }
            self.current.clear();
            self.offset = 0;
            match self.receiver.recv_timeout(CHANNEL_POLL) {
                Ok(NetworkChunk::Data(bytes)) => {
                    self.current = bytes;
                }
                Ok(NetworkChunk::Finished) => {
                    self.ended = true;
                }
                Ok(NetworkChunk::Failed(error)) => {
                    self.ended = true;
                    return Err(io::Error::other(error));
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    self.ended = true;
                    return Ok(0);
                }
            }
        }
    }
}

fn send_network_chunk(
    sender: &SyncSender<NetworkChunk>,
    mut chunk: NetworkChunk,
    cancelled: &AtomicBool,
) -> bool {
    loop {
        if cancelled.load(Ordering::Acquire) {
            return false;
        }
        match sender.try_send(chunk) {
            Ok(()) => return true,
            Err(TrySendError::Full(returned)) => {
                chunk = returned;
                thread::sleep(WORKER_WAIT);
            }
            Err(TrySendError::Disconnected(_)) => return false,
        }
    }
}

fn fail_network_worker(
    sender: &SyncSender<NetworkChunk>,
    buffer: &StreamBuffer,
    cancelled: &AtomicBool,
    error: String,
) {
    if cancelled.load(Ordering::Acquire) {
        return;
    }
    buffer.fail(error.clone());
    let _ = send_network_chunk(sender, NetworkChunk::Failed(error), cancelled);
}

fn run_audius_network_worker(
    track_id: String,
    sender: SyncSender<NetworkChunk>,
    buffer: Arc<StreamBuffer>,
    cancelled: Arc<AtomicBool>,
) {
    let client = match build_audius_client() {
        Ok(client) => client,
        Err(error) => {
            fail_network_worker(&sender, &buffer, &cancelled, error);
            return;
        }
    };

    let metadata_url = format!("https://api.audius.co/v1/tracks/{track_id}?app_name=SAYT");
    let metadata_response = match client.get(metadata_url).send() {
        Ok(response) => response,
        Err(error) => {
            fail_network_worker(
                &sender,
                &buffer,
                &cancelled,
                format!("Audius track lookup failed: {error}"),
            );
            return;
        }
    };
    if !is_audius_https_url(metadata_response.url()) {
        fail_network_worker(
            &sender,
            &buffer,
            &cancelled,
            "Audius resolved the track lookup to an untrusted URL.".into(),
        );
        return;
    }
    if !metadata_response.status().is_success() {
        fail_network_worker(
            &sender,
            &buffer,
            &cancelled,
            format!(
                "Audius track lookup returned HTTP {}.",
                metadata_response.status()
            ),
        );
        return;
    }
    if metadata_response
        .content_length()
        .is_some_and(|length| length > MAX_METADATA_BYTES)
    {
        fail_network_worker(
            &sender,
            &buffer,
            &cancelled,
            "Audius track metadata exceeded the 256 KiB response limit.".into(),
        );
        return;
    }
    let mut metadata_bytes = Vec::new();
    let read_result = metadata_response
        .take(MAX_METADATA_BYTES + 1)
        .read_to_end(&mut metadata_bytes);
    if let Err(error) = read_result {
        fail_network_worker(
            &sender,
            &buffer,
            &cancelled,
            format!("Could not read Audius track metadata: {error}"),
        );
        return;
    }
    if metadata_bytes.len() as u64 > MAX_METADATA_BYTES {
        fail_network_worker(
            &sender,
            &buffer,
            &cancelled,
            "Audius track metadata exceeded the 256 KiB response limit.".into(),
        );
        return;
    }
    if cancelled.load(Ordering::Acquire) {
        return;
    }
    let payload: Value = match serde_json::from_slice(&metadata_bytes) {
        Ok(value) => value,
        Err(error) => {
            fail_network_worker(
                &sender,
                &buffer,
                &cancelled,
                format!("Audius returned invalid track metadata: {error}"),
            );
            return;
        }
    };
    let Some(track) = track_object(&payload) else {
        fail_network_worker(
            &sender,
            &buffer,
            &cancelled,
            "Audius did not return a track record.".into(),
        );
        return;
    };
    if track.get("id").and_then(Value::as_str) != Some(track_id.as_str()) {
        fail_network_worker(
            &sender,
            &buffer,
            &cancelled,
            "Audius returned metadata for a different track ID.".into(),
        );
        return;
    }
    let attribution = match validate_audius_track(track) {
        Ok(attribution) => attribution,
        Err(error) => {
            fail_network_worker(&sender, &buffer, &cancelled, error);
            return;
        }
    };
    let _ = buffer.attribution.set(attribution);

    let stream_url = match resolve_audius_stream_url(&client, &track_id, &cancelled) {
        Ok(url) => url,
        Err(error) => {
            fail_network_worker(&sender, &buffer, &cancelled, error);
            return;
        }
    };
    let mut offset = 0_u64;
    let mut total_bytes: Option<u64> = None;
    while !cancelled.load(Ordering::Acquire) {
        let requested_end = offset.saturating_add(RANGE_CHUNK_BYTES - 1);
        let response = match client
            .get(stream_url.clone())
            .header(RANGE, format!("bytes={offset}-{requested_end}"))
            .send()
        {
            Ok(response) => response,
            Err(error) => {
                fail_network_worker(
                    &sender,
                    &buffer,
                    &cancelled,
                    format!("Audius stream request failed at byte {offset}: {error}"),
                );
                return;
            }
        };
        if !is_audius_https_url(response.url()) {
            fail_network_worker(
                &sender,
                &buffer,
                &cancelled,
                "Audius redirected the audio request outside trusted HTTPS Audius hosts.".into(),
            );
            return;
        }
        // Some Audius content-node/API deployments report the documented
        // vendor partial-content status 216; ordinary HTTP origins use 206.
        if response.status() != StatusCode::PARTIAL_CONTENT && response.status().as_u16() != 216 {
            fail_network_worker(
                &sender,
                &buffer,
                &cancelled,
                format!(
                    "Audius did not honor the bounded Range request (HTTP {}).",
                    response.status()
                ),
            );
            return;
        }
        if let Some(content_type) = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
        {
            let content_type = content_type.to_ascii_lowercase();
            if !content_type.starts_with("audio/")
                && !content_type.starts_with("application/octet-stream")
            {
                fail_network_worker(
                    &sender,
                    &buffer,
                    &cancelled,
                    format!("Audius returned an unexpected audio content type: {content_type}."),
                );
                return;
            }
        }
        let Some(content_range) = response
            .headers()
            .get(CONTENT_RANGE)
            .and_then(|value| value.to_str().ok())
        else {
            fail_network_worker(
                &sender,
                &buffer,
                &cancelled,
                "Audius returned a partial response without Content-Range.".into(),
            );
            return;
        };
        let Some((range_start, range_end, total)) = parse_content_range(content_range) else {
            fail_network_worker(
                &sender,
                &buffer,
                &cancelled,
                "Audius returned an invalid Content-Range header.".into(),
            );
            return;
        };
        if range_start != offset
            || range_end < range_start
            || range_end > requested_end
            || total <= range_end
        {
            fail_network_worker(
                &sender,
                &buffer,
                &cancelled,
                "Audius returned an inconsistent byte range.".into(),
            );
            return;
        }
        if total_bytes.is_some_and(|known| known != total) {
            fail_network_worker(
                &sender,
                &buffer,
                &cancelled,
                "Audius changed the total stream size during playback.".into(),
            );
            return;
        }
        total_bytes = Some(total);
        let expected_bytes = range_end - range_start + 1;
        if response
            .content_length()
            .is_some_and(|length| length != expected_bytes)
        {
            fail_network_worker(
                &sender,
                &buffer,
                &cancelled,
                "Audius response length did not match the requested partial byte range.".into(),
            );
            return;
        }

        let mut response = response;
        let mut bytes = Vec::with_capacity(expected_bytes as usize);
        let mut scratch = [0_u8; 16 * 1024];
        loop {
            if cancelled.load(Ordering::Acquire) {
                return;
            }
            let remaining = expected_bytes.saturating_sub(bytes.len() as u64);
            if remaining == 0 {
                break;
            }
            let read_len = scratch.len().min(remaining as usize);
            match response.read(&mut scratch[..read_len]) {
                Ok(0) => break,
                Ok(count) => bytes.extend_from_slice(&scratch[..count]),
                Err(error) => {
                    fail_network_worker(
                        &sender,
                        &buffer,
                        &cancelled,
                        format!("Audius audio transfer failed at byte {offset}: {error}"),
                    );
                    return;
                }
            }
        }
        if bytes.len() as u64 != expected_bytes {
            fail_network_worker(
                &sender,
                &buffer,
                &cancelled,
                "Audius returned an incomplete byte range.".into(),
            );
            return;
        }
        if !send_network_chunk(&sender, NetworkChunk::Data(bytes), &cancelled) {
            return;
        }
        offset = range_end + 1;
        if offset >= total {
            let _ = send_network_chunk(&sender, NetworkChunk::Finished, &cancelled);
            return;
        }
    }
}

fn resolve_audius_stream_url(
    client: &Client,
    track_id: &str,
    cancelled: &AtomicBool,
) -> Result<Url, String> {
    let endpoint =
        format!("https://api.audius.co/v1/tracks/{track_id}/stream?app_name=SAYT&no_redirect=true");
    let response = client
        .get(endpoint)
        .send()
        .map_err(|error| format!("Audius stream resolution failed: {error}"))?;
    if !is_audius_https_url(response.url()) {
        return Err(
            "Audius stream resolution redirected outside trusted HTTPS Audius hosts.".into(),
        );
    }
    if !response.status().is_success() {
        return Err(format!(
            "Audius stream resolution returned HTTP {}.",
            response.status()
        ));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_METADATA_BYTES)
    {
        return Err("Audius stream URL response exceeded the 256 KiB limit.".into());
    }
    let mut bytes = Vec::new();
    response
        .take(MAX_METADATA_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("Could not read Audius stream URL: {error}"))?;
    if bytes.len() as u64 > MAX_METADATA_BYTES {
        return Err("Audius stream URL response exceeded the 256 KiB limit.".into());
    }
    if cancelled.load(Ordering::Acquire) {
        return Err("Audius stream resolution was cancelled.".into());
    }
    let payload: Value = serde_json::from_slice(&bytes)
        .map_err(|error| format!("Audius returned invalid stream URL JSON: {error}"))?;
    let data = payload
        .get("data")
        .ok_or("Audius stream URL response did not contain data.")?;
    let raw_url = data
        .as_str()
        .or_else(|| data.get("url").and_then(Value::as_str))
        .or_else(|| data.get("stream_url").and_then(Value::as_str))
        .ok_or("Audius did not return a stream URL.")?;
    let url =
        Url::parse(raw_url).map_err(|_| "Audius returned an invalid stream URL.".to_string())?;
    if !is_audius_https_url(&url) {
        return Err("Audius returned a stream URL outside trusted HTTPS Audius hosts.".into());
    }
    Ok(url)
}

fn build_audius_client() -> Result<Client, String> {
    let redirect_policy = redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= MAX_REDIRECTS || !is_audius_https_url(attempt.url()) {
            attempt.stop()
        } else {
            attempt.follow()
        }
    });
    Client::builder()
        .user_agent("SAYT/0.1 (Audius streaming provider)")
        .connect_timeout(HTTP_CONNECT_TIMEOUT)
        .timeout(HTTP_TIMEOUT)
        .redirect(redirect_policy)
        .build()
        .map_err(|error| format!("Could not initialize secure Audius networking: {error}"))
}

fn is_audius_https_url(url: &Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    url.scheme() == "https"
        && (host == "audius.co" || host.ends_with(".audius.co"))
        && matches!(url.port(), None | Some(443))
        && url.username().is_empty()
        && url.password().is_none()
}

fn validate_audius_track_id(track_id: &str) -> Result<(), String> {
    if track_id.is_empty()
        || track_id.len() > 128
        || !track_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        return Err("Audius track ID is invalid.".into());
    }
    Ok(())
}

fn track_object(payload: &Value) -> Option<&Value> {
    let data = payload.get("data")?;
    if let Some(rows) = data.as_array() {
        rows.first()
    } else {
        Some(data)
    }
}

fn validate_audius_track(track: &Value) -> Result<StreamAttribution, String> {
    // Audius's OML governs public API use by third-party services. Creator
    // controls remain authoritative: opt-outs, gated and unlisted tracks,
    // API-key-only tracks and programmable-access tracks are not public.
    if !flag_value(first_field(track, &["is_streamable", "isStreamable"])) {
        return Err("Audius does not mark this track as publicly streamable. The creator may have disabled API access.".into());
    }
    if flag_value(first_field(track, &["is_stream_gated", "isStreamGated"])) {
        return Err("This Audius track is gated and needs creator-authorized access.".into());
    }
    if flag_value(first_field(track, &["is_unlisted", "isUnlisted"])) {
        return Err("This Audius track is unlisted and requires its designated share key.".into());
    }
    if first_field(track, &["is_available", "isAvailable"]).and_then(Value::as_bool) == Some(false)
        || flag_value(first_field(track, &["is_delete", "isDelete"]))
        || flag_value(first_field(track, &["is_private", "isPrivate"]))
        || flag_value(first_field(
            track,
            &["is_scheduled_release", "isScheduledRelease"],
        ))
    {
        return Err("This Audius track is currently unavailable or not yet released.".into());
    }
    if array_is_nonempty(first_field(
        track,
        &["access_authorities", "accessAuthorities"],
    )) || array_is_nonempty(first_field(track, &["allowed_api_keys", "allowedApiKeys"]))
        || object_is_nonempty(first_field(
            track,
            &["stream_conditions", "streamConditions"],
        ))
    {
        return Err("This Audius track has restricted stream access that SAYT has not been authorized to satisfy.".into());
    }
    // The public API's creator-license field defaults to "All Rights Reserved".
    // OML separately governs API use. Any non-default creator-selected license
    // (including a URI/custom license) is an alternative license and fails
    // closed until SAYT implements its own licence-specific decision path.
    let creator_license = track
        .get("license")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
        .replace('_', "-");
    if !creator_license.is_empty()
        && !matches!(
            creator_license.as_str(),
            "all rights reserved" | "all-rights-reserved" | "arr"
        )
    {
        return Err("This Audius track declares an alternative creator license. SAYT has not enabled playback for alternative-licensed tracks.".into());
    }
    if first_field(
        track,
        &[
            "alternative_license_uri",
            "alternativeLicenseUri",
            "license_uri",
            "licenseUri",
        ],
    )
    .and_then(Value::as_str)
    .is_some_and(|uri| !uri.trim().is_empty())
    {
        return Err("This Audius track declares an alternative license URI. SAYT has not enabled playback for alternative-licensed tracks.".into());
    }

    let user = track.get("user");
    let licensor = user
        .and_then(|value| value.get("name"))
        .and_then(Value::as_str)
        .or_else(|| {
            user.and_then(|value| value.get("handle"))
                .and_then(Value::as_str)
        })
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or("Audius did not provide the track licensor's identity for attribution.")?;

    let permalink = track
        .get("permalink")
        .and_then(Value::as_str)
        .ok_or("Audius did not provide a canonical track link for attribution.")?;
    let permalink_url = Url::parse(permalink)
        .map_err(|_| "Audius returned an invalid canonical track link.".to_string())?;
    if !is_audius_permalink(&permalink_url) {
        return Err("Audius returned a track link outside audius.co.".into());
    }

    let copyright_line = format_copyright_line(
        first_field(track, &["copyright_line", "copyrightLine"]),
        licensor,
    );
    Ok(StreamAttribution {
        licensor: licensor.to_string(),
        copyright_line,
        permalink: permalink_url.to_string(),
        license_notice: "Audius Open Music License".into(),
    })
}

fn is_audius_permalink(url: &Url) -> bool {
    let host = url.host_str().unwrap_or_default();
    url.scheme() == "https"
        && matches!(host, "audius.co" | "www.audius.co")
        && matches!(url.port(), None | Some(443))
        && url.username().is_empty()
        && url.password().is_none()
}

fn format_copyright_line(value: Option<&Value>, licensor: &str) -> String {
    if let Some(value) = value {
        if let Some(text) = value
            .as_str()
            .map(str::trim)
            .filter(|text| !text.is_empty())
        {
            return text.to_string();
        }
        if let Some(object) = value.as_object() {
            let year = object.get("year").and_then(Value::as_u64);
            let text = object
                .get("text")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty());
            if let (Some(year), Some(text)) = (year, text) {
                return format!("© {year} {text}");
            }
        }
    }
    format!("© {licensor}")
}

fn first_field<'a>(value: &'a Value, names: &[&str]) -> Option<&'a Value> {
    names.iter().find_map(|name| value.get(*name))
}

fn flag_value(value: Option<&Value>) -> bool {
    value.is_some_and(|value| {
        value.as_bool() == Some(true)
            || value
                .as_str()
                .is_some_and(|text| text.eq_ignore_ascii_case("true") || text == "1")
    })
}

fn array_is_nonempty(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_array)
        .is_some_and(|rows| !rows.is_empty())
}

fn object_is_nonempty(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_object)
        .is_some_and(|object| !object.is_empty())
}

fn parse_content_range(value: &str) -> Option<(u64, u64, u64)> {
    let value = value.strip_prefix("bytes ")?;
    let (range, total) = value.split_once('/')?;
    let (start, end) = range.split_once('-')?;
    Some((start.parse().ok()?, end.parse().ok()?, total.parse().ok()?))
}

pub(crate) enum StreamSample {
    Frame(StereoFrame),
    Waiting,
    Ended,
}
