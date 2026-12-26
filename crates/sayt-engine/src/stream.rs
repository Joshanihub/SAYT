//! Bounded, independent PCM streams. The worker is the sole producer and the
//! audio callback is the sole consumer. The callback never waits for the worker.

use std::{
    fs::File,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, AtomicU8, AtomicUsize, Ordering},
        Arc, OnceLock,
    },
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use sayt_decode::Mp3FrameReader;

use crate::decoder::StereoFrame;

const CAPACITY_FRAMES: usize = 131_072;
const START_FRAMES: usize = 4_096;
const WORKER_WAIT: Duration = Duration::from_millis(4);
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

#[derive(Debug)]
struct StreamBuffer {
    frames: Box<[AtomicU64]>,
    read: AtomicUsize,
    written: AtomicUsize,
    terminal: AtomicU8,
    buffering: AtomicBool,
    started: AtomicBool,
    error: OnceLock<String>,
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
            error: OnceLock::new(),
        }
    }

    fn available(&self) -> usize {
        let read = self.read.load(Ordering::Relaxed);
        self.written.load(Ordering::Acquire).wrapping_sub(read)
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
        self.written.store(written.wrapping_add(1), Ordering::Release);
        true
    }

    // Called by the consumer only after checking availability.
    fn peek(&self, offset: usize) -> StereoFrame {
        let read = self.read.load(Ordering::Relaxed);
        let packed = self.frames[read.wrapping_add(offset) & (CAPACITY_FRAMES - 1)]
            .load(Ordering::Relaxed);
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
        let _ = self.terminal.compare_exchange(RUNNING, FAILED, Ordering::Release, Ordering::Relaxed);
    }
}

#[derive(Debug)]
pub(crate) struct StreamSource {
    path: PathBuf,
    buffer: Arc<StreamBuffer>,
}

impl StreamSource {
    pub(crate) fn open(path: &Path) -> Result<(Self, u32, u16), String> {
        let file = File::open(path).map_err(|error| format!("Could not open MP3 audio: {error}"))?;
        let mut reader = Mp3FrameReader::new(file);
        let buffer = Arc::new(StreamBuffer::new());
        let first = reader.next_frame()?.ok_or("The MP3 contains no decodable audio.")?;
        let sample_rate = first.sample_rate;
        let channels = first.channels;
        for frame in first.stereo_frames() {
            if !buffer.push(frame) {
                return Err("The first MP3 frame exceeds the stream buffer.".into());
            }
        }
        let worker_buffer = Arc::clone(&buffer);
        thread::Builder::new()
            .name("sayt-mp3-decoder".into())
            .spawn(move || {
                while worker_buffer.terminal.load(Ordering::Acquire) == RUNNING {
                    match reader.next_frame() {
                        Ok(Some(decoded)) => {
                            for frame in decoded.stereo_frames() {
                                loop {
                                    if worker_buffer.terminal.load(Ordering::Acquire) != RUNNING {
                                        return;
                                    }
                                    if worker_buffer.push(frame) {
                                        break;
                                    }
                                    thread::sleep(WORKER_WAIT);
                                }
                            }
                        }
                        Ok(None) => {
                            let _ = worker_buffer.terminal.compare_exchange(
                                RUNNING, FINISHED, Ordering::Release, Ordering::Relaxed,
                            );
                            return;
                        }
                        Err(error) => {
                            worker_buffer.fail(error);
                            return;
                        }
                    }
                }
            })
            .map_err(|error| format!("Could not start the MP3 decoder: {error}"))?;
        Ok((Self { path: path.to_path_buf(), buffer }, sample_rate, channels))
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn cancel(&self) {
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
                && self.buffer.available() < START_FRAMES => {
                if self.buffer.started.load(Ordering::Acquire) {
                    StreamState::Rebuffering
                } else {
                    StreamState::Buffering
                }
            },
            _ => StreamState::Ready,
        }
    }

    pub(crate) fn error(&self) -> Option<String> {
        self.buffer.error.get().cloned()
    }

    /// Resample from the rolling buffer. An underrun leaves the cursor unchanged.
    pub(crate) fn next_sample(
        &self,
        position: f64,
        increment: f64,
    ) -> StreamSample {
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
        if terminal != FINISHED
            && (available < required || (buffering && available < START_FRAMES))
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

pub(crate) enum StreamSample {
    Frame(StereoFrame),
    Waiting,
    Ended,
}
