//! Bounded WAV decoding and waveform extraction.

use std::fmt::Write as FmtWrite;
use std::{path::Path, sync::Arc};

use sayt_decode::WavFrameReader;
use sha2::{Digest, Sha256};

use crate::stream::StreamSource;
pub(crate) use sayt_decode::StereoFrame;

#[cfg(test)]
use sayt_decode::{
    validate_frame_capacity as ensure_frame_capacity, MAX_SAMPLE_RATE_HZ, MAX_TRACK_FRAMES,
    MAX_WAV_FILE_BYTES, MIN_SAMPLE_RATE_HZ,
};
pub(crate) const WAVEFORM_BINS: usize = 160;

#[derive(Debug)]
pub(crate) struct Track {
    pub(crate) frames: Arc<[StereoFrame]>,
    pub(crate) sample_rate: u32,
    pub(crate) channels: u16,
    pub(crate) duration_seconds: f64,
    pub(crate) filename: String,
    pub(crate) source_track_id: String,
    pub(crate) waveform: Arc<[f32]>,
    pub(crate) stream: Option<StreamSource>,
}

pub(crate) fn decode_track(path: &Path) -> Result<Track, String> {
    let mut reader = WavFrameReader::open(path)?;
    let spec = reader.format();
    let mut content_digest = Sha256::new();
    content_digest.update(b"SAYT decoded PCM track identity v1\0");
    content_digest.update(spec.sample_rate.to_le_bytes());
    content_digest.update(spec.channels.to_le_bytes());
    content_digest.update(spec.bits_per_sample.to_le_bytes());
    let mut frames = Vec::new();
    while let Some(frame) = reader.next_frame()? {
        content_digest.update(frame.left_sample.to_le_bytes());
        if let Some(right_sample) = frame.right_sample {
            content_digest.update(right_sample.to_le_bytes());
        }
        frames.push(frame.pcm);
    }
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
    let waveform = make_waveform(&frames);
    Ok(Track {
        frames: Arc::from(frames),
        sample_rate: spec.sample_rate,
        channels: spec.channels,
        duration_seconds,
        filename,
        source_track_id,
        waveform: Arc::from(waveform),
        stream: None,
    })
}

fn make_waveform(frames: &[StereoFrame]) -> Vec<f32> {
    (0..WAVEFORM_BINS)
        .map(|bin| {
            let start = bin * frames.len() / WAVEFORM_BINS;
            let end = ((bin + 1) * frames.len() / WAVEFORM_BINS).max(start + 1);
            let end = end.min(frames.len());
            frames[start..end]
                .iter()
                .map(|frame| (frame.left.abs() + frame.right.abs()) * 0.5)
                .fold(0.0_f32, f32::max)
                .clamp(0.0, 1.0)
        })
        .collect()
}

/// Opens a user-selected MP3 without retaining the complete decoded track.
pub(crate) fn open_stream_track(path: &Path) -> Result<Track, String> {
    let metadata = std::fs::metadata(path)
        .map_err(|error| format!("Could not inspect the selected MP3: {error}"))?;
    let mut identity = Sha256::new();
    identity.update(b"SAYT local MP3 source identity v1\0");
    identity.update(path.to_string_lossy().as_bytes());
    identity.update(metadata.len().to_le_bytes());
    if let Ok(modified) = metadata.modified().and_then(|time| {
        time.duration_since(std::time::UNIX_EPOCH)
            .map_err(std::io::Error::other)
    }) {
        identity.update(modified.as_nanos().to_le_bytes());
    }
    let mut source_track_id = String::from("local-mp3:");
    for byte in identity.finalize() {
        write!(&mut source_track_id, "{byte:02x}")
            .expect("writing a hexadecimal digest into a String cannot fail");
    }
    let (stream, sample_rate, channels) = StreamSource::open(path)?;
    Ok(Track {
        frames: Arc::from([]),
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
