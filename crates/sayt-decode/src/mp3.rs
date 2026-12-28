//! Incremental Layer III decoding. All reads and decoding belong on a worker thread.

use std::io::{self, Read};

use nanomp3_core::{DecodeError, Decoder, FrameInfo, MAX_SAMPLES_PER_FRAME};

const INPUT_BYTES: usize = 16 * 1024;
const REFILL_THRESHOLD_BYTES: usize = 4 * 1024;

/// A decoded MPEG frame, borrowed until the next read.
pub struct DecodedMp3Frame<'a> {
    pub sample_rate: u32,
    pub channels: u16,
    samples: &'a [f32],
}

impl DecodedMp3Frame<'_> {
    pub fn stereo_frames(&self) -> impl Iterator<Item = crate::StereoFrame> + '_ {
        self.samples
            .chunks_exact(usize::from(self.channels))
            .map(|samples| crate::StereoFrame {
                left: samples[0],
                right: if self.channels == 2 {
                    samples[1]
                } else {
                    samples[0]
                },
            })
    }
}

/// Keeps only a bounded encoded window and one decoded MPEG frame.
pub struct Mp3FrameReader<R> {
    input: R,
    decoder: Decoder,
    encoded: [u8; INPUT_BYTES],
    start: usize,
    end: usize,
    eof: bool,
    pcm: [f32; MAX_SAMPLES_PER_FRAME],
    format: Option<(u32, u16)>,
    failed: bool,
}

impl<R: Read> Mp3FrameReader<R> {
    pub fn new(input: R) -> Self {
        Self {
            input,
            decoder: Decoder::new(),
            encoded: [0; INPUT_BYTES],
            start: 0,
            end: 0,
            eof: false,
            pcm: [0.0; MAX_SAMPLES_PER_FRAME],
            format: None,
            failed: false,
        }
    }

    pub fn into_inner(self) -> R {
        self.input
    }

    pub fn next_frame(&mut self) -> Result<Option<DecodedMp3Frame<'_>>, String> {
        if self.failed {
            return Err("The MP3 decoder has stopped after an error.".into());
        }
        let result = self.decode_frame();
        match result {
            Ok(Some(info)) => {
                let channels = u16::from(info.channels.num());
                let sample_count = info
                    .samples_produced
                    .checked_mul(usize::from(channels))
                    .filter(|count| *count <= self.pcm.len())
                    .ok_or("Invalid MP3 frame sample count.")?;
                Ok(Some(DecodedMp3Frame {
                    sample_rate: info.sample_rate,
                    channels,
                    samples: &self.pcm[..sample_count],
                }))
            }
            Ok(None) => Ok(None),
            Err(error) => {
                self.failed = true;
                Err(error)
            }
        }
    }

    fn decode_frame(&mut self) -> Result<Option<FrameInfo>, String> {
        loop {
            if !self.eof && self.end - self.start < REFILL_THRESHOLD_BYTES {
                self.encoded.copy_within(self.start..self.end, 0);
                self.end -= self.start;
                self.start = 0;
                while self.end < self.encoded.len() {
                    match self.input.read(&mut self.encoded[self.end..]) {
                        Ok(0) => {
                            self.eof = true;
                            break;
                        }
                        Ok(count) => self.end += count,
                        Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                        Err(error) => return Err(format!("Could not read MP3 audio: {error}")),
                    }
                }
            }
            if self.start == self.end {
                return Ok(None);
            }
            if self.eof && self.format.is_some() {
                let remaining = &self.encoded[self.start..self.end];
                if layer3_frame_bytes(remaining).is_some_and(|size| remaining.len() < size) {
                    return Err("The MP3 ends with a truncated audio frame.".into());
                }
            }
            let (consumed, decoded) = self
                .decoder
                .decode(&self.encoded[self.start..self.end], &mut self.pcm);
            if consumed == 0 || consumed > self.end - self.start {
                return Err("The MP3 decoder could not advance.".into());
            }
            self.start += consumed;
            match decoded {
                Ok(info) => {
                    if info.layer != 3 {
                        return Err("Only MPEG Layer III audio is supported.".into());
                    }
                    let format = (info.sample_rate, u16::from(info.channels.num()));
                    if format.0 == 0 || !matches!(format.1, 1 | 2) {
                        return Err("Unsupported MP3 audio format.".into());
                    }
                    if self.format.is_some_and(|previous| previous != format) {
                        return Err(
                            "The MP3 changes sample rate or channel count mid-stream.".into()
                        );
                    }
                    self.format = Some(format);
                    if info.samples_produced != 0 {
                        return Ok(Some(info));
                    }
                }
                Err(DecodeError::NoFrame | DecodeError::ReservoirUnavailable(_)) => {}
                Err(DecodeError::Corrupt(_) | DecodeError::UnsupportedLayer(_)) => {
                    return Err("The MP3 contains a corrupt or unsupported audio frame.".into());
                }
                Err(_) => return Err("The MP3 decoder reported an unsupported error.".into()),
            }
        }
    }
}

// A Layer III frame's length includes its four-byte header and optional padding.
fn layer3_frame_bytes(bytes: &[u8]) -> Option<usize> {
    let header = u32::from_be_bytes(bytes.get(..4)?.try_into().ok()?);
    let version = (header >> 19) & 3;
    let layer = (header >> 17) & 3;
    let bitrate_index = ((header >> 12) & 15) as usize;
    let sample_index = ((header >> 10) & 3) as usize;
    if header >> 21 != 0x7ff
        || version == 1
        || layer != 1
        || bitrate_index == 0
        || bitrate_index == 15
        || sample_index == 3
    {
        return None;
    }
    const MPEG1_KBPS: [u32; 15] = [
        0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320,
    ];
    const MPEG2_KBPS: [u32; 15] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160];
    const SAMPLE_RATES: [u32; 3] = [44_100, 48_000, 32_000];
    let divisor = match version {
        3 => 1,
        2 => 2,
        0 => 4,
        _ => return None,
    };
    let sample_rate = SAMPLE_RATES[sample_index] / divisor;
    let (bitrate, coefficient) = if version == 3 {
        (MPEG1_KBPS[bitrate_index], 144_000)
    } else {
        (MPEG2_KBPS[bitrate_index], 72_000)
    };
    Some((coefficient * bitrate / sample_rate + ((header >> 9) & 1)) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layer3_lengths_account_for_version_padding_and_invalid_headers() {
        assert_eq!(layer3_frame_bytes(&[0xff, 0xfb, 0x90, 0]), Some(417));
        assert_eq!(layer3_frame_bytes(&[0xff, 0xfb, 0x92, 0]), Some(418));
        assert_eq!(layer3_frame_bytes(&[0xff, 0xf3, 0x80, 0]), Some(208));
        assert_eq!(layer3_frame_bytes(&[0xff, 0xfb, 0xf0, 0]), None);
        assert_eq!(layer3_frame_bytes(&[0xff, 0xfb]), None);
    }

    #[test]
    #[ignore = "Set SAYT_TEST_MP3 to a local, authorized MP3 fixture"]
    fn local_mp3_publishes_non_silent_pcm() {
        let path = std::env::var_os("SAYT_TEST_MP3").expect("Set SAYT_TEST_MP3");
        let file = std::fs::File::open(path).expect("Open local MP3 fixture");
        let mut reader = Mp3FrameReader::new(file);
        let mut frames = 0_u64;
        let mut peak = 0.0_f32;
        let mut format = None;
        while let Some(decoded) = reader.next_frame().expect("Decode local MP3 fixture") {
            let current = (decoded.sample_rate, decoded.channels);
            assert!(format.is_none_or(|previous| previous == current));
            format = Some(current);
            for frame in decoded.stereo_frames() {
                assert!(frame.left.is_finite() && frame.right.is_finite());
                peak = peak.max(frame.left.abs()).max(frame.right.abs());
                frames += 1;
            }
        }
        assert!(frames > 0 && peak > 0.0);
        eprintln!("Decoded {frames} PCM frames, format {format:?}, peak {peak:.4}");
    }
}
