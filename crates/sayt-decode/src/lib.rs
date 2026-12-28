//! Incremental decoding of user-selected integer PCM WAV files.
//!
//! Readers perform file I/O and must remain outside the audio callback.

use std::{fs, fs::File, io::BufReader, path::Path};

mod mp3;
pub use mp3::{DecodedMp3Frame, Mp3FrameReader};

pub const MAX_WAV_FILE_BYTES: u64 = 512 * 1024 * 1024;
pub const MAX_TRACK_FRAMES: usize = 32_000_000;
pub const MIN_SAMPLE_RATE_HZ: u32 = 8_000;
pub const MAX_SAMPLE_RATE_HZ: u32 = 192_000;

#[derive(Clone, Copy, Debug, Default)]
pub struct StereoFrame {
    pub left: f32,
    pub right: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct WavFormat {
    pub sample_rate: u32,
    pub channels: u16,
    pub bits_per_sample: u16,
}

/// The integer samples retain the exact PCM identity used by the engine.
#[derive(Clone, Copy, Debug)]
pub struct DecodedWavFrame {
    pub pcm: StereoFrame,
    pub left_sample: i32,
    pub right_sample: Option<i32>,
}

/// Reads one stereo-normalized frame at a time without retaining decoded audio.
pub struct WavFrameReader {
    reader: hound::WavReader<BufReader<File>>,
    format: WavFormat,
    frame_count: usize,
    scale: f32,
    state: ReaderState,
}

#[derive(Clone, Copy)]
enum ReaderState {
    Reading,
    Ended,
    Failed,
}

impl WavFrameReader {
    /// Opens a path already selected through the application's native picker.
    pub fn open(path: &Path) -> Result<Self, String> {
        let metadata =
            fs::metadata(path).map_err(|error| format!("Could not inspect WAV file: {error}"))?;
        if metadata.len() > MAX_WAV_FILE_BYTES {
            return Err(format!(
                "WAV file is {} bytes; the supported file-size limit is {} bytes",
                metadata.len(),
                MAX_WAV_FILE_BYTES
            ));
        }
        let reader = hound::WavReader::open(path)
            .map_err(|error| format!("Could not open WAV file: {error}"))?;
        let spec = reader.spec();
        if spec.sample_format != hound::SampleFormat::Int {
            return Err("Only uncompressed integer PCM WAV files are supported".into());
        }
        if !matches!(spec.bits_per_sample, 16 | 24 | 32) {
            return Err(format!(
                "Unsupported WAV bit depth: {} bits; use 16-, 24-, or 32-bit PCM",
                spec.bits_per_sample
            ));
        }
        if !matches!(spec.channels, 1 | 2) {
            return Err(format!(
                "Unsupported WAV channel count: {}; use mono or stereo",
                spec.channels
            ));
        }
        if !(MIN_SAMPLE_RATE_HZ..=MAX_SAMPLE_RATE_HZ).contains(&spec.sample_rate) {
            return Err(format!(
                "Unsupported WAV sample rate: {} Hz; supported range is {}–{} Hz",
                spec.sample_rate, MIN_SAMPLE_RATE_HZ, MAX_SAMPLE_RATE_HZ
            ));
        }
        Ok(Self {
            reader,
            format: WavFormat {
                sample_rate: spec.sample_rate,
                channels: spec.channels,
                bits_per_sample: spec.bits_per_sample,
            },
            frame_count: 0,
            scale: (1_i64 << (spec.bits_per_sample - 1)) as f32,
            state: ReaderState::Reading,
        })
    }

    pub fn format(&self) -> WavFormat {
        self.format
    }

    /// Number of audio frames declared by the WAV data chunk.
    pub fn duration_frames(&self) -> u32 {
        self.reader.duration()
    }

    /// Returns `None` at the end of the data chunk. An error terminates the read.
    pub fn next_frame(&mut self) -> Result<Option<DecodedWavFrame>, String> {
        match self.state {
            ReaderState::Ended => return Ok(None),
            ReaderState::Failed => {
                return Err("The WAV reader stopped after a decoding error.".into());
            }
            ReaderState::Reading => {}
        }
        let frame = self.read_frame();
        match &frame {
            Ok(None) => self.state = ReaderState::Ended,
            Err(_) => self.state = ReaderState::Failed,
            Ok(Some(_)) => {}
        }
        frame
    }

    fn read_frame(&mut self) -> Result<Option<DecodedWavFrame>, String> {
        let Some(left_sample) = self.next_sample()? else {
            return Ok(None);
        };
        validate_frame_capacity(self.frame_count)?;
        let right_sample = if self.format.channels == 2 {
            Some(self.next_sample()?.ok_or_else(|| {
                "Stereo WAV data ended with an incomplete audio frame".to_string()
            })?)
        } else {
            None
        };
        self.frame_count += 1;
        Ok(Some(DecodedWavFrame {
            pcm: StereoFrame {
                left: left_sample as f32 / self.scale,
                right: right_sample.unwrap_or(left_sample) as f32 / self.scale,
            },
            left_sample,
            right_sample,
        }))
    }

    fn next_sample(&mut self) -> Result<Option<i32>, String> {
        self.reader
            .samples::<i32>()
            .next()
            .transpose()
            .map_err(|error| format!("Invalid WAV sample data: {error}"))
    }
}

pub fn validate_frame_capacity(frame_count: usize) -> Result<(), String> {
    if frame_count >= MAX_TRACK_FRAMES {
        return Err(format!(
            "WAV track exceeds the decoded-frame limit of {MAX_TRACK_FRAMES}"
        ));
    }
    Ok(())
}
