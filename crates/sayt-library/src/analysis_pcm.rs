//! Shared decoded sample input for local preparation analysis.

use std::{
    fs::File,
    io::BufReader,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

use sayt_decode::{Mp3FrameReader, WavFrameReader, MAX_TRACK_FRAMES, MAX_WAV_FILE_BYTES};

pub(crate) struct AnalysisPcm {
    pub sample_rate: u32,
    pub channels: u16,
    pub total_frames: u64,
    source: Source,
}

enum Source {
    Wav {
        reader: WavFrameReader,
        scale: f64,
        right: Option<f64>,
    },
    Mp3 {
        reader: Box<Mp3FrameReader<BufReader<File>>>,
        samples: Vec<f64>,
        position: usize,
    },
}

impl AnalysisPcm {
    pub(crate) fn open(
        path: &Path,
        cancellation: &AtomicBool,
        progress: &mut impl FnMut(u64, Option<u64>),
    ) -> Result<Option<Self>, String> {
        let size = std::fs::metadata(path)
            .map_err(|error| format!("Could not inspect the selected audio: {error}"))?
            .len();
        if size > MAX_WAV_FILE_BYTES {
            return Err("Local analysis is limited to 512 MiB files.".into());
        }
        let extension = path.extension().and_then(|value| value.to_str());
        if extension.is_some_and(|value| value.eq_ignore_ascii_case("wav")) {
            let reader = WavFrameReader::open(path)?;
            let format = reader.format();
            let total_frames = u64::from(reader.duration_frames());
            if total_frames == 0 || total_frames > MAX_TRACK_FRAMES as u64 {
                return Err(
                    "The WAV duration is empty or exceeds the analysis frame limit.".into(),
                );
            }
            return Ok(Some(Self {
                sample_rate: format.sample_rate,
                channels: format.channels,
                total_frames,
                source: Source::Wav {
                    reader,
                    scale: 2.0_f64.powi(i32::from(format.bits_per_sample) - 1),
                    right: None,
                },
            }));
        }
        if !extension.is_some_and(|value| value.eq_ignore_ascii_case("mp3")) {
            return Err("Local analysis supports integer PCM WAV and MP3 files.".into());
        }

        // MP3 frame counts can vary with encoding and padding. Count decoded
        // samples first so waveform bins use the same timeline as the decoder.
        let open_mp3 = || {
            File::open(path)
                .map(|file| Mp3FrameReader::new(BufReader::new(file)))
                .map_err(|error| format!("Could not open the selected MP3: {error}"))
        };
        let mut counter = open_mp3()?;
        let mut total_frames = 0_u64;
        let mut format = None;
        loop {
            if cancellation.load(Ordering::Acquire) {
                return Ok(None);
            }
            let Some(block) = counter.next_frame()? else {
                break;
            };
            if !(8_000..=192_000).contains(&block.sample_rate) {
                return Err("The MP3 sample rate is outside the analysis range.".into());
            }
            format = Some((block.sample_rate, block.channels));
            total_frames += block.stereo_frames().count() as u64;
            if total_frames > MAX_TRACK_FRAMES as u64 {
                return Err("The MP3 exceeds the analysis frame limit.".into());
            }
            if total_frames % 48_000 < 1_152 {
                progress(total_frames, None);
            }
        }
        let Some((sample_rate, channels)) = format.filter(|_| total_frames > 0) else {
            return Err("The MP3 contains no decodable audio frames.".into());
        };
        progress(0, Some(total_frames));
        Ok(Some(Self {
            sample_rate,
            channels,
            total_frames,
            source: Source::Mp3 {
                reader: Box::new(open_mp3()?),
                samples: Vec::with_capacity(2_304),
                position: 0,
            },
        }))
    }

    pub(crate) fn next_sample(&mut self) -> Result<Option<f64>, String> {
        match &mut self.source {
            Source::Wav {
                reader,
                scale,
                right,
            } => {
                if let Some(sample) = right.take() {
                    return Ok(Some(sample));
                }
                let Some(frame) = reader.next_frame()? else {
                    return Ok(None);
                };
                *right = frame.right_sample.map(|sample| f64::from(sample) / *scale);
                Ok(Some(f64::from(frame.left_sample) / *scale))
            }
            Source::Mp3 {
                reader,
                samples,
                position,
            } => {
                if *position == samples.len() {
                    let Some(block) = reader.next_frame()? else {
                        return Ok(None);
                    };
                    samples.clear();
                    for frame in block.stereo_frames() {
                        samples.push(f64::from(frame.left));
                        if self.channels == 2 {
                            samples.push(f64::from(frame.right));
                        }
                    }
                    *position = 0;
                }
                let sample = samples.get(*position).copied();
                *position += usize::from(sample.is_some());
                Ok(sample)
            }
        }
    }
}
