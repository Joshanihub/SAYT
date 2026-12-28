//! Bounded WAV decoding and waveform extraction.

use std::fmt::Write as FmtWrite;
use std::{
    fs::File,
    io::{self, Read},
    path::Path,
    sync::Arc,
};

use sayt_decode::{Mp3FrameReader, WavFrameReader, MAX_TRACK_FRAMES, MAX_WAV_FILE_BYTES};
use sha2::{Digest, Sha256};

use crate::{
    decode_progress::DecodeProgress,
    disk_pcm::{DiskPcm, PcmSpool},
    stream::StreamSource,
};
pub(crate) use sayt_decode::StereoFrame;

#[cfg(test)]
use sayt_decode::{
    validate_frame_capacity as ensure_frame_capacity, MAX_SAMPLE_RATE_HZ, MIN_SAMPLE_RATE_HZ,
};
pub(crate) const WAVEFORM_BINS: usize = 160;

#[derive(Debug)]
pub(crate) struct Track {
    pub(crate) frames: Arc<[StereoFrame]>,
    pub(crate) disk: Option<Arc<DiskPcm>>,
    pub(crate) sample_rate: u32,
    pub(crate) channels: u16,
    pub(crate) duration_seconds: f64,
    pub(crate) filename: String,
    pub(crate) source_track_id: String,
    pub(crate) waveform: Arc<[f32]>,
    pub(crate) stream: Option<StreamSource>,
    pub(crate) local_mp3: bool,
}

impl Track {
    pub(crate) fn frame_count(&self) -> u64 {
        self.disk
            .as_ref()
            .map_or(self.frames.len() as u64, |disk| disk.len())
    }

    pub(crate) fn frame_at(&self, index: u64) -> Option<StereoFrame> {
        match &self.disk {
            Some(disk) => disk.frame(index),
            None => self.frames.get(usize::try_from(index).ok()?).copied(),
        }
    }
}

pub(crate) fn decode_track(path: &Path) -> Result<Track, String> {
    decode_track_with_progress(path, &DecodeProgress::default())
}

pub(crate) fn decode_track_with_progress(
    path: &Path,
    progress: &DecodeProgress,
) -> Result<Track, String> {
    let mut reader = WavFrameReader::open(path)?;
    let spec = reader.format();
    let total = u64::from(reader.duration_frames());
    progress.set_progress(0, total);
    let mut content_digest = Sha256::new();
    content_digest.update(b"SAYT decoded PCM track identity v1\0");
    content_digest.update(spec.sample_rate.to_le_bytes());
    content_digest.update(spec.channels.to_le_bytes());
    content_digest.update(spec.bits_per_sample.to_le_bytes());
    let mut frames = Vec::new();
    while let Some(frame) = reader.next_frame()? {
        if frames.len() % 4096 == 0 {
            progress.check()?;
            progress.set_progress(frames.len() as u64, total);
        }
        content_digest.update(frame.left_sample.to_le_bytes());
        if let Some(right_sample) = frame.right_sample {
            content_digest.update(right_sample.to_le_bytes());
        }
        frames.push(frame.pcm);
    }
    progress.check()?;
    progress.set_progress(frames.len() as u64, total);
    if frames.is_empty() {
        return Err("WAV file contains no audio frames".to_string());
    }

    let duration_seconds = frames.len() as f64 / f64::from(spec.sample_rate);
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Selected WAV file")
        .to_string();
    let mut source_track_id = String::with_capacity("sha256:".len() + 64);
    source_track_id.push_str("sha256:");
    for byte in content_digest.finalize() {
        write!(&mut source_track_id, "{byte:02x}")
            .expect("writing a hexadecimal digest into a String cannot fail");
    }
    let waveform = make_waveform(&frames, progress)?;
    Ok(Track {
        frames: Arc::from(frames),
        disk: None,
        sample_rate: spec.sample_rate,
        channels: spec.channels,
        duration_seconds,
        filename,
        source_track_id,
        waveform: Arc::from(waveform),
        stream: None,
        local_mp3: false,
    })
}

fn make_waveform(frames: &[StereoFrame], progress: &DecodeProgress) -> Result<Vec<f32>, String> {
    progress.start_analysis(WAVEFORM_BINS as u64);
    (0..WAVEFORM_BINS)
        .map(|bin| {
            progress.check()?;
            progress.set_progress(bin as u64, WAVEFORM_BINS as u64);
            let start = bin * frames.len() / WAVEFORM_BINS;
            let end = ((bin + 1) * frames.len() / WAVEFORM_BINS).max(start + 1);
            let end = end.min(frames.len());
            Ok(frames[start..end]
                .iter()
                .map(|frame| (frame.left.abs() + frame.right.abs()) * 0.5)
                .fold(0.0_f32, f32::max)
                .clamp(0.0, 1.0))
        })
        .collect()
}

fn local_mp3_identity(path: &Path, progress: &DecodeProgress) -> Result<String, String> {
    let mut file =
        File::open(path).map_err(|error| format!("Could not inspect the selected MP3: {error}"))?;
    let total = file
        .metadata()
        .map_err(|error| format!("Could not inspect the selected MP3: {error}"))?
        .len();
    let mut completed = 0_u64;
    let mut identity = Sha256::new();
    identity.update(b"SAYT local MP3 content identity v1\0");
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        progress.check()?;
        let count = file
            .read(&mut buffer)
            .map_err(|error| format!("Could not identify the selected MP3: {error}"))?;
        if count == 0 {
            break;
        }
        identity.update(&buffer[..count]);
        completed = completed.saturating_add(count as u64);
        progress.set_progress(completed, total);
    }
    let mut source_track_id = String::from("sha256:");
    for byte in identity.finalize() {
        write!(&mut source_track_id, "{byte:02x}")
            .expect("writing a hexadecimal digest into a String cannot fail");
    }
    Ok(source_track_id)
}

/// Decode a bounded local file into the same seekable PCM path used by WAV.
/// Return None for files exceeding the cache limit so incremental playback remains available.
pub(crate) fn decode_local_mp3(
    path: &Path,
    progress: &DecodeProgress,
) -> Result<Option<Track>, String> {
    let file =
        File::open(path).map_err(|error| format!("Could not open the selected MP3: {error}"))?;
    let metadata = file
        .metadata()
        .map_err(|error| format!("Could not inspect the selected MP3: {error}"))?;
    if metadata.len() > MAX_WAV_FILE_BYTES {
        return Ok(None);
    }
    progress.set_progress(0, metadata.len());
    let mut digest = Sha256::new();
    digest.update(b"SAYT local MP3 content identity v1\0");
    let mut reader = Mp3FrameReader::new(ProgressReader {
        file,
        progress,
        read: 0,
        total: metadata.len(),
        digest,
    });
    let mut frames = Vec::new();
    let mut spool: Option<PcmSpool> = None;
    let mut format = None;
    while let Some(decoded) = reader.next_frame()? {
        progress.check()?;
        format = Some((decoded.sample_rate, decoded.channels));
        let decoded_frames = decoded.stereo_frames();
        for frame in decoded_frames {
            if spool.is_none() && frames.len() >= MAX_TRACK_FRAMES {
                let mut cache = PcmSpool::new()?;
                for (index, previous) in frames.drain(..).enumerate() {
                    if index % 4096 == 0 {
                        progress.check()?;
                    }
                    cache.push(previous)?;
                }
                frames = Vec::new();
                spool = Some(cache);
            }
            if let Some(cache) = &mut spool {
                cache.push(frame)?;
            } else {
                frames.push(frame);
            }
        }
    }
    let (sample_rate, channels) = format.ok_or("The MP3 contains no decodable audio.")?;
    let source_track_id = content_identity(reader.into_inner().digest);
    if frames.is_empty() && spool.is_none() {
        return Err("The MP3 contains no decoded PCM frames.".into());
    }
    let (disk, waveform, count) = match spool {
        Some(spool) => {
            let (disk, waveform) = spool.finish(progress)?;
            let count = disk.len();
            (Some(disk), waveform, count)
        }
        None => (None, make_waveform(&frames, progress)?, frames.len() as u64),
    };
    Ok(Some(Track {
        duration_seconds: count as f64 / f64::from(sample_rate),
        frames: Arc::from(frames),
        disk,
        sample_rate,
        channels,
        filename: path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Selected MP3 file")
            .to_string(),
        source_track_id,
        waveform: Arc::from(waveform),
        stream: None,
        local_mp3: true,
    }))
}

struct ProgressReader<'a> {
    file: File,
    progress: &'a DecodeProgress,
    read: u64,
    total: u64,
    digest: Sha256,
}

impl Read for ProgressReader<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.progress.check().map_err(io::Error::other)?;
        let count = self.file.read(buffer)?;
        self.digest.update(&buffer[..count]);
        self.read = self.read.saturating_add(count as u64);
        self.progress.set_progress(self.read, self.total);
        Ok(count)
    }
}

fn content_identity(digest: Sha256) -> String {
    let mut identity = String::from("sha256:");
    for byte in digest.finalize() {
        write!(&mut identity, "{byte:02x}")
            .expect("writing a hexadecimal digest into a String cannot fail");
    }
    identity
}

/// Opens a user-selected MP3 without retaining the complete decoded track.
pub(crate) fn open_stream_track(path: &Path, progress: &DecodeProgress) -> Result<Track, String> {
    let source_track_id = local_mp3_identity(path, progress)?;
    let (stream, sample_rate, channels) = StreamSource::open(path)?;
    Ok(Track {
        frames: Arc::from([]),
        disk: None,
        sample_rate,
        channels,
        duration_seconds: 0.0,
        filename: path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Selected MP3 file")
            .to_string(),
        source_track_id,
        waveform: Arc::from([]),
        stream: Some(stream),
        local_mp3: true,
    })
}

#[cfg(test)]
mod tests {
    use std::{
        fs::{self, File},
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    use super::*;

    static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

    struct TempWav(PathBuf);

    impl TempWav {
        fn new(extension: &str) -> Self {
            let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
            Self(std::env::temp_dir().join(format!(
                "sayt-decoder-{}-{id}.{extension}",
                std::process::id()
            )))
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempWav {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    #[test]
    fn cancelled_decode_does_not_publish_a_track() {
        let temp = TempWav::new("wav");
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(temp.path(), spec).unwrap();
        writer.write_sample(8_192_i16).unwrap();
        writer.finalize().unwrap();
        let progress = DecodeProgress::default();
        progress.cancel();
        let error = decode_track_with_progress(temp.path(), &progress).unwrap_err();
        assert!(error.contains("cancelled"), "{error}");
    }

    /// Supply local fixtures through the platform path-list separator. No output device is opened.
    #[test]
    #[ignore = "requires local files in SAYT_TEST_AUDIO"]
    fn local_audio_fixture_waveforms_and_capabilities() {
        let paths = std::env::var_os("SAYT_TEST_AUDIO").expect("SAYT_TEST_AUDIO is required");
        let mut count = 0;
        for path in std::env::split_paths(&paths) {
            let mut engine = crate::Engine::new().unwrap();
            let snapshot = engine.load_track(0, &path).unwrap();
            let deck = snapshot.deck_a;
            assert!(!deck.playing);
            assert!(deck
                .source_track_id
                .as_deref()
                .is_some_and(|id| id.starts_with("sha256:")));
            assert!(deck.duration_seconds > 0.0);
            assert_eq!(deck.waveform.len(), WAVEFORM_BINS);
            let nonzero = deck.waveform.iter().filter(|peak| **peak > 0.0001).count();
            assert!(nonzero > 0);
            let capabilities = deck.capabilities.unwrap();
            assert!(capabilities.can_seek && capabilities.can_cue && capabilities.can_loop);
            assert!(capabilities.can_jog && capabilities.can_scratch && capabilities.can_pitch);
            let seek = engine.seek(0, deck.duration_seconds * 0.75).unwrap();
            assert!(!seek.deck_a.playing);
            println!(
                "fixture {count}: {:.2}s, {} Hz, {} channels, {nonzero}/{WAVEFORM_BINS} nonzero peaks; seek and capabilities passed",
                deck.duration_seconds, deck.sample_rate, deck.channels
            );
            count += 1;
        }
        assert!(count > 0, "provide at least one fixture");
    }

    #[test]
    #[ignore = "requires a synthetic MP3 fixture in SAYT_TEST_MP3"]
    fn local_mp3_identity_and_truncation() {
        let path = std::env::var_os("SAYT_TEST_MP3").expect("SAYT_TEST_MP3 is required");
        let bytes = fs::read(path).unwrap();
        assert!(bytes.len() > 256);
        let original = TempWav::new("mp3");
        let copy = TempWav::new("mp3");
        fs::write(original.path(), &bytes).unwrap();
        fs::write(copy.path(), &bytes).unwrap();
        let first = decode_local_mp3(original.path(), &DecodeProgress::default())
            .unwrap()
            .unwrap();
        let second = decode_local_mp3(copy.path(), &DecodeProgress::default())
            .unwrap()
            .unwrap();
        assert_eq!(first.source_track_id, second.source_track_id);
        assert!(first.source_track_id.starts_with("sha256:"));
        fs::write(copy.path(), &bytes[..bytes.len() - 64]).unwrap();
        assert!(decode_local_mp3(copy.path(), &DecodeProgress::default()).is_err());
    }

    #[test]
    fn decodes_mono_wav_and_builds_actual_waveform_peaks() {
        let temp = TempWav::new("wav");
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(temp.path(), spec).unwrap();
        for sample in [0_i16, 8_192, -16_384, 32_767] {
            writer.write_sample(sample).unwrap();
        }
        writer.finalize().unwrap();

        let track = decode_track(temp.path()).unwrap();
        assert_eq!(track.channels, 1);
        assert_eq!(track.frames.len(), 4);
        assert_eq!(track.frames[2].left, track.frames[2].right);
        assert_eq!(track.waveform.len(), WAVEFORM_BINS);
        assert!(track.waveform.iter().any(|peak| *peak > 0.4));
    }

    #[test]
    fn decodes_stereo_24_and_32_bit_pcm_with_normalized_samples() {
        const NORMALIZATION_TOLERANCE: f32 = 0.000_001;
        let fixtures = [
            (24_u16, 4_194_304_i32, -8_388_608_i32),
            (32_u16, 1_073_741_824_i32, i32::MIN),
        ];

        for (bits_per_sample, left_sample, right_sample) in fixtures {
            let temp = TempWav::new("wav");
            let spec = hound::WavSpec {
                channels: 2,
                sample_rate: 48_000,
                bits_per_sample,
                sample_format: hound::SampleFormat::Int,
            };
            let mut writer = hound::WavWriter::create(temp.path(), spec).unwrap();
            writer.write_sample(left_sample).unwrap();
            writer.write_sample(right_sample).unwrap();
            writer.finalize().unwrap();

            let track = decode_track(temp.path()).unwrap();
            assert_eq!(track.channels, 2);
            assert_eq!(track.frames.len(), 1);
            assert!((track.frames[0].left - 0.5).abs() <= NORMALIZATION_TOLERANCE);
            assert!((track.frames[0].right + 1.0).abs() <= NORMALIZATION_TOLERANCE);
            assert!((track.waveform[0] - 0.75).abs() <= NORMALIZATION_TOLERANCE);
        }
    }

    #[test]
    fn rejects_float_wav_with_actionable_message() {
        let temp = TempWav::new("wav");
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: 48_000,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        let mut writer = hound::WavWriter::create(temp.path(), spec).unwrap();
        writer.write_sample(0.25_f32).unwrap();
        writer.write_sample(-0.25_f32).unwrap();
        writer.finalize().unwrap();

        let error = decode_track(temp.path()).unwrap_err();
        assert!(error.contains("integer PCM"));
    }

    #[test]
    fn rejects_truncated_pcm_sample_data_with_actionable_message() {
        let temp = TempWav::new("wav");
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(temp.path(), spec).unwrap();
        writer.write_sample(12_345_i16).unwrap();
        writer.finalize().unwrap();

        let complete_length = fs::metadata(temp.path()).unwrap().len();
        fs::OpenOptions::new()
            .write(true)
            .open(temp.path())
            .unwrap()
            .set_len(complete_length - 1)
            .unwrap();

        let error = decode_track(temp.path()).unwrap_err();
        assert!(error.contains("Invalid WAV sample data"), "{error}");
    }

    #[test]
    fn rejects_empty_wav_with_actionable_message() {
        let temp = TempWav::new("wav");
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let writer = hound::WavWriter::create(temp.path(), spec).unwrap();
        writer.finalize().unwrap();

        let error = decode_track(temp.path()).unwrap_err();
        assert!(error.contains("contains no audio frames"), "{error}");
    }

    #[test]
    fn rejects_unsupported_channel_count_with_actionable_message() {
        const UNSUPPORTED_CHANNEL_COUNT: u16 = 3;

        let temp = TempWav::new("wav");
        let spec = hound::WavSpec {
            channels: UNSUPPORTED_CHANNEL_COUNT,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let writer = hound::WavWriter::create(temp.path(), spec).unwrap();
        writer.finalize().unwrap();

        let error = decode_track(temp.path()).unwrap_err();
        assert!(error.contains("use mono or stereo"), "{error}");
    }

    #[test]
    fn rejects_sample_rates_outside_the_supported_range() {
        for sample_rate in [MIN_SAMPLE_RATE_HZ - 1, MAX_SAMPLE_RATE_HZ + 1] {
            let temp = TempWav::new("wav");
            let spec = hound::WavSpec {
                channels: 1,
                sample_rate,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            };
            let writer = hound::WavWriter::create(temp.path(), spec).unwrap();
            writer.finalize().unwrap();

            let error = decode_track(temp.path()).unwrap_err();
            assert!(error.contains("Unsupported WAV sample rate"), "{error}");
        }
    }

    #[test]
    fn rejects_oversized_file_before_parsing_its_header() {
        let temp = TempWav::new("wav");
        let file = File::create(temp.path()).unwrap();
        file.set_len(MAX_WAV_FILE_BYTES + 1).unwrap();

        let error = decode_track(temp.path()).unwrap_err();
        assert!(error.contains("supported file-size limit"));
    }

    #[test]
    fn frame_limit_allows_the_last_supported_frame_and_rejects_the_next() {
        assert!(ensure_frame_capacity(MAX_TRACK_FRAMES - 1).is_ok());

        let error = ensure_frame_capacity(MAX_TRACK_FRAMES).unwrap_err();
        assert!(error.contains("decoded-frame limit"), "{error}");
    }

    #[test]
    fn missing_path_returns_a_file_error() {
        let temp = TempWav::new("missing.wav");
        let error = decode_track(temp.path()).unwrap_err();
        assert!(error.contains("Could not inspect WAV file"));
    }

    #[test]
    fn source_identity_tracks_decoded_pcm_instead_of_filename() {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let first_file = TempWav::new("first-name.wav");
        let renamed_copy = TempWav::new("renamed-copy.wav");
        let changed_audio = TempWav::new("changed-audio.wav");

        for (path, sample) in [
            (first_file.path(), 12_345_i16),
            (renamed_copy.path(), 12_345_i16),
            (changed_audio.path(), -12_345_i16),
        ] {
            let mut writer = hound::WavWriter::create(path, spec).unwrap();
            writer.write_sample(sample).unwrap();
            writer.finalize().unwrap();
        }

        let first = decode_track(first_file.path()).unwrap();
        let renamed = decode_track(renamed_copy.path()).unwrap();
        let changed = decode_track(changed_audio.path()).unwrap();

        assert!(first.source_track_id.starts_with("sha256:"));
        assert_eq!(first.source_track_id, renamed.source_track_id);
        assert_ne!(first.source_track_id, changed.source_track_id);
    }
}
