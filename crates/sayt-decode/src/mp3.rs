//! Incremental Layer III decoding. All reads and decoding belong on a worker thread.

use std::io::{self, Read};

use nanomp3_core::{DecodeError, Decoder, FrameInfo, MAX_SAMPLES_PER_FRAME};

const INPUT_BYTES: usize = 16 * 1024;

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
            if !self.eof {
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
