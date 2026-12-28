//! Bounded, offline BPM estimation for supported integer PCM WAV files.
//!
//! The estimate is a periodicity heuristic, not a probability. Tracks with weak
//! onset periodicity or unresolved half/double-tempo peaks are returned as
//! uncertain so callers can keep the candidate separate from a user's choice.

use std::{
    fs,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

use hound::{SampleFormat, WavReader};

const ANALYSIS_VERSION: &str = "rms-onset-autocorrelation-v1";
const ENVELOPE_RATE_HZ: usize = 100;
pub(crate) const WAVEFORM_PEAK_COUNT: usize = 160;
const MIN_ANALYSIS_SECONDS: usize = 8;
const MIN_BPM: f64 = 60.0;
const MAX_BPM: f64 = 200.0;
const MIN_PERIODICITY: f64 = 0.35;
const OCTAVE_AMBIGUITY_RATIO: f64 = 0.80;
const MAX_FILE_BYTES: u64 = 512 * 1024 * 1024;
const MAX_AUDIO_FRAMES: u64 = 32_000_000;
const PROGRESS_FRAME_INTERVAL: u64 = 48_000;
const GRID_LOW_PASS_HZ: f64 = 150.0;
const PHRASE_LOW_PASS_HZ: f64 = 180.0;
const PHRASE_MID_PASS_HZ: f64 = 2_000.0;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum AnalysisAttempt {
    Cancelled,
    Complete(Box<AudioAnalysisResult>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AudioAnalysisResult {
    pub tempo: TempoEstimate,
    pub waveform_peaks: Vec<f32>,
    pub beatgrid: Option<crate::beatgrid_analysis::GridEstimate>,
    pub key: Option<crate::key_analysis::KeyEstimate>,
    pub phrase_frames: Option<Vec<crate::phrase_analysis::PhraseFrame>>,
    pub coverage_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TempoEstimate {
    pub candidate_bpm: Option<f64>,
    pub confidence: f64,
    pub status: TempoStatus,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TempoStatus {
    Estimated,
    Uncertain,
}

impl TempoStatus {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Estimated => "estimated",
            Self::Uncertain => "uncertain",
        }
    }
}

pub(crate) fn algorithm_version() -> &'static str {
    ANALYSIS_VERSION
}

pub(crate) fn analyze_wav(
    path: &Path,
    cancellation: &AtomicBool,
    progress: impl FnMut(u64, Option<u64>),
) -> Result<AnalysisAttempt, String> {
    analyze_wav_with_grid(path, cancellation, progress, false)
}

pub(crate) fn analyze_wav_with_grid(
    path: &Path,
    cancellation: &AtomicBool,
    progress: impl FnMut(u64, Option<u64>),
    include_grid: bool,
) -> Result<AnalysisAttempt, String> {
    analyze_wav_with_features(path, cancellation, progress, include_grid, false, false)
}

pub(crate) fn analyze_wav_with_features(
    path: &Path,
    cancellation: &AtomicBool,
    mut progress: impl FnMut(u64, Option<u64>),
    include_grid: bool,
    include_key: bool,
    include_phrases: bool,
) -> Result<AnalysisAttempt, String> {
    let metadata = fs::metadata(path)
        .map_err(|error| format!("Could not inspect the track for BPM analysis: {error}"))?;
    if metadata.len() > MAX_FILE_BYTES {
        return Err(format!(
            "This file is {} bytes; BPM analysis is limited to {} bytes",
            metadata.len(),
            MAX_FILE_BYTES
        ));
    }

    let reader = WavReader::open(path)
        .map_err(|error| format!("Could not open this WAV for BPM analysis: {error}"))?;
    let spec = reader.spec();
    if spec.sample_format != SampleFormat::Int || !matches!(spec.bits_per_sample, 16 | 24 | 32) {
        return Err(
            "BPM analysis currently supports 16-, 24-, or 32-bit integer PCM WAV files".to_string(),
        );
    }
    if !matches!(spec.channels, 1 | 2) {
        return Err("BPM analysis currently supports mono or stereo WAV files".to_string());
    }
    if !(8_000..=192_000).contains(&spec.sample_rate) {
        return Err("BPM analysis supports WAV sample rates from 8,000 to 192,000 Hz".to_string());
    }

    // `hound::WavReader::duration` is already expressed in frames, independent
    // of channel count. Keep progress in frames to match `processed_frames`.
    let total_frames = u64::from(reader.duration());
    if total_frames == 0 {
        return Err("This WAV contains no audio frames to analyze".to_string());
    }
    if total_frames > MAX_AUDIO_FRAMES {
        return Err("This WAV exceeds the 32,000,000-frame BPM analysis limit".to_string());
    }
    let mut samples = reader.into_samples::<i32>();
    let mut envelope = Vec::with_capacity(
        (total_frames.min(MAX_AUDIO_FRAMES) as usize
            / usize::try_from(spec.sample_rate).unwrap_or(1))
            * ENVELOPE_RATE_HZ,
    );
    let mut next_window_end = (u64::from(spec.sample_rate) / ENVELOPE_RATE_HZ as u64).max(1);
    let mut frame_samples = 0_u16;
    let mut frame_energy = 0.0_f64;
    let mut frame_peak = 0.0_f32;
    let mut window_energy = 0.0_f64;
    // Per-channel one-pole low pass. The residual supplies a contrasting
    // high band without an FFT or a second decode.
    let low_pass_alpha =
        1.0 - (-std::f64::consts::TAU * GRID_LOW_PASS_HZ / f64::from(spec.sample_rate)).exp();
    let mut low_pass = [0.0_f64; 2];
    let mut frame_low = 0.0_f64;
    let mut frame_high = 0.0_f64;
    let mut window_low = 0.0_f64;
    let mut window_high = 0.0_f64;
    let mut bands = Vec::new();
    let mut key_collector =
        include_key.then(|| crate::key_analysis::KeyCollector::new(spec.sample_rate));
    let phrase_low_alpha =
        1.0 - (-std::f64::consts::TAU * PHRASE_LOW_PASS_HZ / f64::from(spec.sample_rate)).exp();
    let phrase_mid_alpha =
        1.0 - (-std::f64::consts::TAU * PHRASE_MID_PASS_HZ / f64::from(spec.sample_rate)).exp();
    let mut phrase_low_pass = [0.0_f64; 2];
    let mut phrase_mid_pass = [0.0_f64; 2];
    let mut phrase_frame_bands = [0.0_f64; 3];
    let mut phrase_window_bands = [0.0_f64; 3];
    let mut phrase_collector =
        include_phrases.then(crate::phrase_analysis::PhraseFeatureCollector::new);
    let mut frame_mono = 0.0_f64;
    let mut window_frames = 0_u64;
    let mut processed_frames = 0_u64;
    let mut waveform_peaks = vec![0.0_f32; WAVEFORM_PEAK_COUNT];
    let scale = 2.0_f64.powi(i32::from(spec.bits_per_sample) - 1);

    loop {
        if processed_frames.is_multiple_of(4_096) && cancellation.load(Ordering::Acquire) {
            return Ok(AnalysisAttempt::Cancelled);
        }
        let Some(sample) = samples.next() else {
            break;
        };
        let sample =
            sample.map_err(|error| format!("Invalid PCM data during BPM analysis: {error}"))?;
        let normalized = f64::from(sample) / scale;
        if include_key {
            frame_mono += normalized;
        }
        if include_grid {
            let channel = usize::from(frame_samples);
            low_pass[channel] += low_pass_alpha * (normalized - low_pass[channel]);
            let residual = normalized - low_pass[channel];
            frame_low += low_pass[channel] * low_pass[channel];
            frame_high += residual * residual;
        }
        if include_phrases {
            let channel = usize::from(frame_samples);
            phrase_low_pass[channel] += phrase_low_alpha * (normalized - phrase_low_pass[channel]);
            phrase_mid_pass[channel] += phrase_mid_alpha * (normalized - phrase_mid_pass[channel]);
            let mid = phrase_mid_pass[channel] - phrase_low_pass[channel];
            let high = normalized - phrase_mid_pass[channel];
            phrase_frame_bands[0] += phrase_low_pass[channel] * phrase_low_pass[channel];
            phrase_frame_bands[1] += mid * mid;
            phrase_frame_bands[2] += high * high;
        }
        frame_energy += normalized * normalized;
        frame_peak = frame_peak.max(normalized.abs() as f32);
        frame_samples += 1;
        if frame_samples < spec.channels {
            continue;
        }

        frame_samples = 0;
        if let Some(collector) = key_collector.as_mut() {
            if !collector.push(frame_mono / f64::from(spec.channels), cancellation) {
                return Ok(AnalysisAttempt::Cancelled);
            }
            frame_mono = 0.0;
        }
        let frame_index = processed_frames;
        processed_frames += 1;
        if processed_frames > MAX_AUDIO_FRAMES {
            return Err("This WAV exceeds the 32,000,000-frame BPM analysis limit".to_string());
        }
        let waveform_bin =
            (frame_index.saturating_mul(WAVEFORM_PEAK_COUNT as u64) / total_frames.max(1)) as usize;
        if let Some(peak) = waveform_peaks.get_mut(waveform_bin) {
            *peak = peak.max(frame_peak.clamp(0.0, 1.0));
        }
        frame_peak = 0.0;
        let channel_mean_square = frame_energy / f64::from(spec.channels);
        frame_energy = 0.0;
        window_energy += channel_mean_square;
        if include_grid {
            window_low += frame_low / f64::from(spec.channels);
            window_high += frame_high / f64::from(spec.channels);
            frame_low = 0.0;
            frame_high = 0.0;
        }
        if include_phrases {
            for band in 0..3 {
                phrase_window_bands[band] += phrase_frame_bands[band] / f64::from(spec.channels);
            }
            phrase_frame_bands = [0.0; 3];
        }
        window_frames += 1;

        if processed_frames >= next_window_end {
            let rms = (window_energy / window_frames as f64).sqrt();
            envelope.push(rms as f32);
            if include_grid {
                bands.push(crate::beatgrid_analysis::BandEnergy {
                    low: (window_low / window_frames as f64) as f32,
                    high: (window_high / window_frames as f64) as f32,
                });
                window_low = 0.0;
                window_high = 0.0;
            }
            if let Some(collector) = phrase_collector.as_mut() {
                collector.push(
                    rms,
                    phrase_window_bands[0] / window_frames as f64,
                    phrase_window_bands[1] / window_frames as f64,
                    phrase_window_bands[2] / window_frames as f64,
                );
                phrase_window_bands = [0.0; 3];
            }
            window_energy = 0.0;
            window_frames = 0;
            let completed_windows = envelope.len() as u64;
            next_window_end = completed_windows
                .saturating_add(1)
                .saturating_mul(u64::from(spec.sample_rate))
                .div_ceil(ENVELOPE_RATE_HZ as u64);
        }

        if processed_frames.is_multiple_of(PROGRESS_FRAME_INTERVAL) {
            progress(processed_frames, Some(total_frames));
        }
    }
    if frame_samples != 0 {
        return Err("Stereo WAV data ended with an incomplete PCM frame".to_string());
    }
    if window_frames > 0 {
        let rms = (window_energy / window_frames as f64).sqrt();
        envelope.push(rms as f32);
        if include_grid {
            bands.push(crate::beatgrid_analysis::BandEnergy {
                low: (window_low / window_frames as f64) as f32,
                high: (window_high / window_frames as f64) as f32,
            });
        }
        if let Some(collector) = phrase_collector.as_mut() {
            collector.push(
                rms,
                phrase_window_bands[0] / window_frames as f64,
                phrase_window_bands[1] / window_frames as f64,
                phrase_window_bands[2] / window_frames as f64,
            );
        }
    }
    if cancellation.load(Ordering::Acquire) {
        return Ok(AnalysisAttempt::Cancelled);
    }
    progress(processed_frames, Some(total_frames));

    let Some(estimate) = estimate_envelope(&envelope, cancellation) else {
        return Ok(AnalysisAttempt::Cancelled);
    };
    let beatgrid = if include_grid {
        let Some(grid) = crate::beatgrid_analysis::estimate(&envelope, &bands, cancellation) else {
            return Ok(AnalysisAttempt::Cancelled);
        };
        Some(grid)
    } else {
        None
    };
    Ok(AnalysisAttempt::Complete(Box::new(AudioAnalysisResult {
        tempo: estimate,
        waveform_peaks,
        beatgrid,
        key: key_collector.map(crate::key_analysis::KeyCollector::finish),
        phrase_frames: phrase_collector.map(crate::phrase_analysis::PhraseFeatureCollector::finish),
        coverage_ms: (processed_frames.saturating_mul(1_000) / u64::from(spec.sample_rate)),
    })))
}

fn estimate_envelope(envelope: &[f32], cancellation: &AtomicBool) -> Option<TempoEstimate> {
    if envelope.len() < ENVELOPE_RATE_HZ * MIN_ANALYSIS_SECONDS {
        return Some(uncertain(None, 0.0));
    }

    let mut onset = Vec::with_capacity(envelope.len().saturating_sub(1));
    for pair in envelope.windows(2) {
        onset.push((pair[1] - pair[0]).max(0.0) as f64);
    }
    let mean = onset.iter().sum::<f64>() / onset.len().max(1) as f64;
    for value in &mut onset {
        *value -= mean;
    }
    let total_energy = onset.iter().map(|value| value * value).sum::<f64>();
    if total_energy <= f64::EPSILON {
        return Some(uncertain(None, 0.0));
    }

    let min_lag = (60.0 * ENVELOPE_RATE_HZ as f64 / MAX_BPM).floor() as usize;
    let max_lag = (60.0 * ENVELOPE_RATE_HZ as f64 / MIN_BPM).ceil() as usize;
    let max_lag = max_lag.min(onset.len().saturating_sub(1));
    let mut scores = vec![0.0_f64; max_lag + 1];
    for lag in min_lag..=max_lag {
        if lag.is_multiple_of(8) && cancellation.load(Ordering::Acquire) {
            return None;
        }
        let overlap = onset.len() - lag;
        let (product, left_energy, right_energy) = onset[..overlap].iter().zip(&onset[lag..]).fold(
            (0.0, 0.0, 0.0),
            |(product, left_sum, right_sum), (left, right)| {
                (
                    product + left * right,
                    left_sum + left * left,
                    right_sum + right * right,
                )
            },
        );
        let normalization = (left_energy * right_energy).sqrt();
        if normalization > f64::EPSILON {
            scores[lag] = (product / normalization).clamp(-1.0, 1.0);
        }
    }

    let best_lag =
        (min_lag..=max_lag).max_by(|left, right| scores[*left].total_cmp(&scores[*right]));
    let Some(best_lag) = best_lag else {
        return Some(uncertain(None, 0.0));
    };
    let best_score = scores[best_lag].max(0.0);
    if best_score <= 0.0 {
        return Some(uncertain(None, 0.0));
    }

    let mut refined_lag = best_lag as f64;
    if best_lag > min_lag && best_lag < max_lag {
        let before = scores[best_lag - 1];
        let center = scores[best_lag];
        let after = scores[best_lag + 1];
        let curvature = before - 2.0 * center + after;
        if curvature.abs() > f64::EPSILON {
            let adjustment = (0.5 * (before - after) / curvature).clamp(-0.5, 0.5);
            refined_lag += adjustment;
        }
    }
    let candidate_bpm = (60.0 * ENVELOPE_RATE_HZ as f64 / refined_lag).clamp(MIN_BPM, MAX_BPM);

    let octave_lag = if candidate_bpm >= 2.0 * MIN_BPM {
        (60.0 * ENVELOPE_RATE_HZ as f64 / (candidate_bpm * 0.5)).round() as usize
    } else if candidate_bpm * 2.0 <= MAX_BPM {
        (60.0 * ENVELOPE_RATE_HZ as f64 / (candidate_bpm * 2.0)).round() as usize
    } else {
        0
    };
    let octave_ambiguous = octave_lag >= min_lag
        && octave_lag <= max_lag
        && octave_lag.abs_diff(best_lag) > 2
        && scores[octave_lag] >= best_score * OCTAVE_AMBIGUITY_RATIO;
    let confidence = best_score.clamp(0.0, 1.0);

    if confidence < MIN_PERIODICITY || octave_ambiguous {
        Some(uncertain(Some(candidate_bpm), confidence))
    } else {
        Some(TempoEstimate {
            candidate_bpm: Some(candidate_bpm),
            confidence,
            status: TempoStatus::Estimated,
        })
    }
}

fn uncertain(candidate_bpm: Option<f64>, confidence: f64) -> TempoEstimate {
    TempoEstimate {
        candidate_bpm,
        confidence: confidence.clamp(0.0, 1.0),
        status: TempoStatus::Uncertain,
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::{Path, PathBuf},
        sync::atomic::{AtomicBool, AtomicU64, Ordering},
    };

    use hound::{SampleFormat, WavSpec, WavWriter};

    use super::*;

    static NEXT_FIXTURE_ID: AtomicU64 = AtomicU64::new(0);

    struct WavFixture(PathBuf);

    impl WavFixture {
        fn new() -> Self {
            let id = NEXT_FIXTURE_ID.fetch_add(1, Ordering::Relaxed);
            Self(
                std::env::temp_dir()
                    .join(format!("sayt-bpm-analysis-{}-{id}.wav", std::process::id())),
            )
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for WavFixture {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    fn write_click_track(path: &Path, bpm: f64, duration_seconds: usize) {
        const SAMPLE_RATE: u32 = 48_000;
        let mut writer = WavWriter::create(
            path,
            WavSpec {
                channels: 1,
                sample_rate: SAMPLE_RATE,
                bits_per_sample: 16,
                sample_format: SampleFormat::Int,
            },
        )
        .unwrap();
        let samples_per_beat = (f64::from(SAMPLE_RATE) * 60.0 / bpm).round() as usize;
        let total_samples = SAMPLE_RATE as usize * duration_seconds;
        for sample_index in 0..total_samples {
            let within_beat = sample_index % samples_per_beat;
            let sample = if within_beat < 240 {
                let envelope = 1.0 - within_beat as f64 / 240.0;
                (i16::MAX as f64 * envelope * (within_beat as f64 * 0.1).sin()) as i16
            } else {
                0_i16
            };
            writer.write_sample(sample).unwrap();
        }
        writer.finalize().unwrap();
    }

    #[test]
    fn loud_backbeats_in_pcm_do_not_confirm_bar_one() {
        const SAMPLE_RATE: u32 = 16_000;
        let fixture = WavFixture::new();
        let mut writer = WavWriter::create(
            fixture.path(),
            WavSpec {
                channels: 2,
                sample_rate: SAMPLE_RATE,
                bits_per_sample: 16,
                sample_format: SampleFormat::Int,
            },
        )
        .unwrap();
        for frame in 0..SAMPLE_RATE * 32 {
            let beat = frame / (SAMPLE_RATE / 2);
            let within = frame % (SAMPLE_RATE / 2);
            let time = f64::from(within) / f64::from(SAMPLE_RATE);
            let attack = if time < 0.08 {
                let (frequency, level) = if beat.is_multiple_of(2) {
                    (75.0, 0.35)
                } else {
                    (1800.0, 0.8)
                };
                level * (1.0 - time / 0.08) * (std::f64::consts::TAU * frequency * time).sin()
            } else {
                0.0
            };
            let sample = (attack * f64::from(i16::MAX)) as i16;
            writer.write_sample(sample).unwrap();
            writer.write_sample(sample).unwrap();
        }
        writer.finalize().unwrap();
        let attempt =
            analyze_wav_with_grid(fixture.path(), &AtomicBool::new(false), |_, _| {}, true)
                .unwrap();
        let AnalysisAttempt::Complete(analysis) = attempt else {
            panic!("analysis cancelled");
        };
        let grid = analysis.beatgrid.unwrap();
        assert!(grid.phase_ms.is_some());
        assert!(grid.downbeat_ms.is_none());
    }

    #[test]
    fn shared_pcm_decoder_collects_tonal_evidence_only_when_requested() {
        let fixture = WavFixture::new();
        const SAMPLE_RATE: u32 = 16_000;
        let mut writer = WavWriter::create(
            fixture.path(),
            WavSpec {
                channels: 1,
                sample_rate: SAMPLE_RATE,
                bits_per_sample: 16,
                sample_format: SampleFormat::Int,
            },
        )
        .unwrap();
        let frequencies = [261.6256, 329.6276, 391.9954, 523.2511];
        for frame in 0..SAMPLE_RATE * 16 {
            let note = (frame / SAMPLE_RATE) as usize % frequencies.len();
            let time = f64::from(frame % SAMPLE_RATE) / f64::from(SAMPLE_RATE);
            let sample = (0.3
                * f64::from(i16::MAX)
                * (std::f64::consts::TAU * frequencies[note] * time).sin())
                as i16;
            writer.write_sample(sample).unwrap();
        }
        writer.finalize().unwrap();
        let AnalysisAttempt::Complete(plain) =
            analyze_wav(fixture.path(), &AtomicBool::new(false), |_, _| {}).unwrap()
        else {
            panic!("analysis cancelled");
        };
        assert!(plain.key.is_none());
        let AnalysisAttempt::Complete(analysis) = analyze_wav_with_features(
            fixture.path(),
            &AtomicBool::new(false),
            |_, _| {},
            false,
            true,
            false,
        )
        .unwrap() else {
            panic!("analysis cancelled");
        };
        let key = analysis.key.unwrap();
        assert!(key.analyzed_windows >= 8);
        assert!(key.candidate.is_some());
        assert!(key.score.is_finite());
    }

    #[test]
    fn reports_half_double_tempo_ambiguity_for_a_regular_120_bpm_pulse() {
        let fixture = WavFixture::new();
        write_click_track(fixture.path(), 120.0, 16);
        let result = analyze_wav(fixture.path(), &AtomicBool::new(false), |_, _| {}).unwrap();
        let AnalysisAttempt::Complete(analysis) = result else {
            panic!("analysis should complete");
        };

        let candidate = analysis
            .tempo
            .candidate_bpm
            .expect("a tempo candidate is available");
        assert!(
            (candidate - 60.0).abs() < 2.0 || (candidate - 120.0).abs() < 2.0,
            "candidate was {candidate}"
        );
        assert!(analysis.tempo.confidence > 0.5);
        assert_eq!(analysis.tempo.status, TempoStatus::Uncertain);
        assert_eq!(analysis.waveform_peaks.len(), WAVEFORM_PEAK_COUNT);
        assert!(analysis.waveform_peaks.iter().any(|peak| *peak > 0.9));
    }

    #[test]
    fn estimates_an_unambiguous_60_bpm_pulse() {
        let fixture = WavFixture::new();
        write_click_track(fixture.path(), 60.0, 16);
        let result = analyze_wav(fixture.path(), &AtomicBool::new(false), |_, _| {}).unwrap();
        let AnalysisAttempt::Complete(analysis) = result else {
            panic!("analysis should complete");
        };

        let candidate = analysis
            .tempo
            .candidate_bpm
            .expect("a tempo candidate is available");
        assert!((candidate - 60.0).abs() < 2.0, "candidate was {candidate}");
        assert!(analysis.tempo.confidence > 0.5);
        assert_eq!(analysis.tempo.status, TempoStatus::Estimated);
        assert_eq!(analysis.waveform_peaks.len(), WAVEFORM_PEAK_COUNT);
        assert!(analysis.waveform_peaks.iter().any(|peak| *peak > 0.9));
    }

    #[test]
    fn reports_silence_as_uncertain_without_inventing_a_tempo() {
        let fixture = WavFixture::new();
        let mut writer = WavWriter::create(
            fixture.path(),
            WavSpec {
                channels: 1,
                sample_rate: 48_000,
                bits_per_sample: 16,
                sample_format: SampleFormat::Int,
            },
        )
        .unwrap();
        for _ in 0..48_000 * 10 {
            writer.write_sample(0_i16).unwrap();
        }
        writer.finalize().unwrap();
        let result = analyze_wav(fixture.path(), &AtomicBool::new(false), |_, _| {}).unwrap();
        let AnalysisAttempt::Complete(analysis) = result else {
            panic!("silence analysis should complete");
        };
        assert_eq!(analysis.tempo, uncertain(None, 0.0));
        assert!(analysis.waveform_peaks.iter().all(|peak| *peak == 0.0));
    }

    #[test]
    fn reports_stereo_progress_in_frames_not_channel_samples() {
        const SAMPLE_RATE: u32 = 48_000;
        const DURATION_SECONDS: u32 = 10;
        let fixture = WavFixture::new();
        let mut writer = WavWriter::create(
            fixture.path(),
            WavSpec {
                channels: 2,
                sample_rate: SAMPLE_RATE,
                bits_per_sample: 16,
                sample_format: SampleFormat::Int,
            },
        )
        .unwrap();
        for _ in 0..SAMPLE_RATE * DURATION_SECONDS {
            writer.write_sample(0_i16).unwrap();
            writer.write_sample(0_i16).unwrap();
        }
        writer.finalize().unwrap();

        let mut last_progress = None;
        let result = analyze_wav(
            fixture.path(),
            &AtomicBool::new(false),
            |processed, total| {
                last_progress = Some((processed, total));
            },
        )
        .unwrap();

        let AnalysisAttempt::Complete(analysis) = result else {
            panic!("stereo analysis should complete");
        };
        assert_eq!(analysis.waveform_peaks.len(), WAVEFORM_PEAK_COUNT);
        assert_eq!(
            last_progress,
            Some((
                u64::from(SAMPLE_RATE * DURATION_SECONDS),
                Some(u64::from(SAMPLE_RATE * DURATION_SECONDS))
            ))
        );
    }

    #[test]
    fn rejects_short_and_unsupported_input_and_honors_cancellation() {
        let fixture = WavFixture::new();
        write_click_track(fixture.path(), 120.0, 2);
        let result = analyze_wav(fixture.path(), &AtomicBool::new(false), |_, _| {}).unwrap();
        let AnalysisAttempt::Complete(estimate) = result else {
            panic!("short analysis should complete as uncertain");
        };
        assert_eq!(estimate.tempo.status, TempoStatus::Uncertain);
        assert_eq!(estimate.tempo.candidate_bpm, None);

        let cancelled = AtomicBool::new(true);
        assert_eq!(
            analyze_wav(fixture.path(), &cancelled, |_, _| {}).unwrap(),
            AnalysisAttempt::Cancelled
        );
        fs::write(fixture.path(), b"not a wave file").unwrap();
        assert!(analyze_wav(fixture.path(), &AtomicBool::new(false), |_, _| {}).is_err());

        let float_fixture = WavFixture::new();
        let mut writer = WavWriter::create(
            float_fixture.path(),
            WavSpec {
                channels: 1,
                sample_rate: 48_000,
                bits_per_sample: 32,
                sample_format: SampleFormat::Float,
            },
        )
        .unwrap();
        for _ in 0..48_000 {
            writer.write_sample(0.0_f32).unwrap();
        }
        writer.finalize().unwrap();
        assert!(
            analyze_wav(float_fixture.path(), &AtomicBool::new(false), |_, _| {})
                .unwrap_err()
                .contains("integer PCM WAV")
        );
    }

    #[test]
    fn cancellation_during_pcm_analysis_stops_before_estimation_finishes() {
        let fixture = WavFixture::new();
        write_click_track(fixture.path(), 120.0, 16);
        let cancellation = AtomicBool::new(false);
        let result = analyze_wav(fixture.path(), &cancellation, |processed, _| {
            if processed > 0 {
                cancellation.store(true, Ordering::Release);
            }
        })
        .unwrap();
        assert_eq!(result, AnalysisAttempt::Cancelled);
    }

    #[test]
    fn cancellation_during_tempo_correlation_exits_without_a_candidate() {
        let mut envelope = vec![0.0_f32; 100_000];
        for index in (0..envelope.len()).step_by(50) {
            envelope[index] = 1.0;
        }
        assert!(estimate_envelope(&envelope, &AtomicBool::new(true)).is_none());
    }
}
