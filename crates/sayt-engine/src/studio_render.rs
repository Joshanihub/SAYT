//! Offline rendering of user selected catalog audio for Studio arrangements.

use std::{fs::OpenOptions, io::BufWriter, path::PathBuf};

use serde::Serialize;

use crate::decoder::decode_track;

const OUTPUT_RATE: u32 = 48_000;
const MAX_DURATION_MS: u64 = 600_000;
const MAX_CLIPS: usize = 64;
const OUTPUT_SCALE: f32 = 8_388_607.0;

pub struct StudioRenderClip {
    pub path: PathBuf,
    pub start_ms: u64,
    pub source_offset_ms: u64,
    pub duration_ms: u64,
    pub gain: f32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StudioRenderReport {
    pub duration_ms: u64,
    pub sample_rate: u32,
    pub peak_before_normalization: f32,
    pub applied_gain: f32,
}

pub fn render_studio_wav(
    clips: &[StudioRenderClip],
    destination: PathBuf,
) -> Result<StudioRenderReport, String> {
    if clips.is_empty() || clips.len() > MAX_CLIPS {
        return Err(format!("Choose between 1 and {MAX_CLIPS} clips to export."));
    }
    let mut duration_ms = 0;
    for clip in clips {
        let end = clip
            .start_ms
            .checked_add(clip.duration_ms)
            .ok_or_else(|| "A clip position is too large.".to_string())?;
        if clip.duration_ms == 0
            || end > MAX_DURATION_MS
            || !clip.gain.is_finite()
            || !(0.0..=2.0).contains(&clip.gain)
        {
            return Err(
                "Clips must fit within ten minutes and have a gain between 0 and 2.".to_string(),
            );
        }
        duration_ms = duration_ms.max(end);
    }
    let frame_count = (duration_ms * u64::from(OUTPUT_RATE) / 1_000) as usize;
    let mut mix = Vec::<[f32; 2]>::new();
    mix.try_reserve_exact(frame_count)
        .map_err(|_| "Not enough memory to render this arrangement.".to_string())?;
    mix.resize(frame_count, [0.0; 2]);
    for clip in clips {
        let track = decode_track(&clip.path)?;
        let source_end = clip
            .source_offset_ms
            .checked_add(clip.duration_ms)
            .ok_or_else(|| "A clip source range is too large.".to_string())?;
        if source_end as f64 / 1_000.0 > track.duration_seconds {
            return Err(
                "A clip extends beyond its source audio. Shorten its duration.".to_string(),
            );
        }
        let output_start = (clip.start_ms * u64::from(OUTPUT_RATE) / 1_000) as usize;
        let output_length = (clip.duration_ms * u64::from(OUTPUT_RATE) / 1_000) as usize;
        let source_start = clip.source_offset_ms as f64 * f64::from(track.sample_rate) / 1_000.0;
        let rate_ratio = f64::from(track.sample_rate) / f64::from(OUTPUT_RATE);
        for (index, frame) in mix[output_start..output_start + output_length]
            .iter_mut()
            .enumerate()
        {
            let position = source_start + index as f64 * rate_ratio;
            let first = (position as usize).min(track.frames.len() - 1);
            let second = (first + 1).min(track.frames.len() - 1);
            let fraction = (position - first as f64) as f32;
            let a = track.frames[first];
            let b = track.frames[second];
            frame[0] += (a.left + (b.left - a.left) * fraction) * clip.gain;
            frame[1] += (a.right + (b.right - a.right) * fraction) * clip.gain;
        }
    }
    let peak = mix
        .iter()
        .flat_map(|frame| frame.iter())
        .map(|sample| sample.abs())
        .fold(0.0_f32, f32::max);
    let applied_gain = if peak > 1.0 { 1.0 / peak } else { 1.0 };
    let file = OpenOptions::new().write(true).create_new(true).open(&destination)
        .map_err(|error| format!("Could not create the WAV. Choose a new file name and check available space. {error}"))?;
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: OUTPUT_RATE,
        bits_per_sample: 24,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::new(BufWriter::new(file), spec)
        .map_err(|error| format!("Could not start the WAV export: {error}"))?;
    for frame in mix {
        for sample in frame {
            let encoded = (sample * applied_gain * OUTPUT_SCALE)
                .round()
                .clamp(-OUTPUT_SCALE, OUTPUT_SCALE) as i32;
            writer
                .write_sample(encoded)
                .map_err(|error| format!("WAV export stopped before completion: {error}"))?;
        }
    }
    writer
        .finalize()
        .map_err(|error| format!("Could not finish the WAV export: {error}"))?;
    Ok(StudioRenderReport {
        duration_ms,
        sample_rate: OUTPUT_RATE,
        peak_before_normalization: peak,
        applied_gain,
    })
}
