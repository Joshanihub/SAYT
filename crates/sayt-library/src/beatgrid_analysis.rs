//! Constant-tempo grid estimation from the shared 100 Hz RMS envelope.
//! Scores are heuristics, not probabilities. No bar position is inferred from phase alone.
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

pub(crate) const VERSION: &str = "rms-onset-phase-v2";
const RATE: f64 = 100.0;
const MIN_LAG: usize = 30;
const MAX_LAG: usize = 100;
const MIN_WINDOWS: usize = 800;
const MAX_WINDOWS: usize = 400_001;
const MAX_PEAKS: usize = 50_000;
const MAX_ALTERNATIVES: usize = 4;
const PERIODICITY_FLOOR: f64 = 0.35;
const MIN_ALTERNATIVE_PERIODICITY: f64 = 0.10;
const PHASE_FLOOR: f64 = 0.65;
const AMBIGUITY_RATIO: f64 = 0.88;
const MIN_COMPLETE_BARS: usize = 12;
const MIN_BAR_MARGIN: f64 = 0.08;
const MIN_AGREEMENT: f64 = 0.70;
const MIN_SEGMENT_AGREEMENT: f64 = 0.60;
const MIN_STABLE_BARS: usize = 3;
const MIN_LOW_ATTACK_SHARE: f64 = 0.65;
const MIN_TEXTURE_CHANGE: f64 = 0.18;
const MIN_BAND_ENERGY: f64 = 1e-10;

/// Mean-square energy in low-pass and residual bands per 10 ms window.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct BandEnergy {
    pub low: f32,
    pub high: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TempoAlternative {
    pub bpm: f64,
    /// Normalized onset autocorrelation; it does not establish phase or bar one.
    pub score: f64,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum GridStatus {
    Pending,
    Analyzing,
    Candidate,
    Uncertain,
    Failed,
    Cancelled,
    Stale,
}

impl GridStatus {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Analyzing => "analyzing",
            Self::Candidate => "candidate",
            Self::Uncertain => "uncertain",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Stale => "stale",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum GridConfidence {
    High,
    Low,
}

/// Evidence for a four-beat spectral boundary, independent of tempo confidence.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DownbeatEvidence {
    pub score: f64,
    pub assessed_bars: usize,
    pub agreeing_bars: usize,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GridEstimate {
    pub candidate_bpm: Option<f64>,
    pub interval_ms: Option<f64>,
    pub phase_ms: Option<f64>,
    pub downbeat_ms: Option<f64>,
    #[serde(default)]
    pub downbeat_evidence: Option<DownbeatEvidence>,
    pub confidence: f64,
    pub classification: GridConfidence,
    pub alternatives: Vec<TempoAlternative>,
    pub status: GridStatus,
    pub reason: String,
}

fn uncertain(reason: &str) -> GridEstimate {
    GridEstimate {
        candidate_bpm: None,
        interval_ms: None,
        phase_ms: None,
        downbeat_ms: None,
        downbeat_evidence: None,
        confidence: 0.0,
        classification: GridConfidence::Low,
        alternatives: Vec::new(),
        status: GridStatus::Uncertain,
        reason: reason.into(),
    }
}

fn cancelled(flag: &AtomicBool) -> bool {
    flag.load(Ordering::Acquire)
}

fn correlation(onsets: &[f64], lag: usize, flag: &AtomicBool) -> Option<f64> {
    let mut product = 0.0;
    let mut left_energy = 0.0;
    let mut right_energy = 0.0;
    for (index, (left, right)) in onsets[..onsets.len() - lag]
        .iter()
        .zip(&onsets[lag..])
        .enumerate()
    {
        if index % 8192 == 0 && cancelled(flag) {
            return None;
        }
        product += left * right;
        left_energy += left * left;
        right_energy += right * right;
    }
    let norm = (left_energy * right_energy).sqrt();
    Some(if norm > f64::EPSILON {
        (product / norm).clamp(0.0, 1.0)
    } else {
        0.0
    })
}

fn refined_lag(scores: &[f64], lag: usize) -> f64 {
    if lag <= MIN_LAG || lag >= MAX_LAG {
        return lag as f64;
    }
    let curvature = scores[lag - 1] - 2.0 * scores[lag] + scores[lag + 1];
    if curvature.abs() < f64::EPSILON {
        return lag as f64;
    }
    lag as f64 + (0.5 * (scores[lag - 1] - scores[lag + 1]) / curvature).clamp(-0.5, 0.5)
}

fn refine_period(peaks: &[(f64, f64)], period: f64, flag: &AtomicBool) -> Option<f64> {
    let mut numerator = 0.0;
    let mut denominator = 0.0;
    for (index, &(time, weight)) in peaks.iter().enumerate() {
        if index % 1024 == 0 && cancelled(flag) {
            return None;
        }
        for &(later, later_weight) in peaks.iter().skip(index + 1).take(8) {
            let delta = later - time;
            let beats = (delta / period).round();
            if (1.0..=8.0).contains(&beats) && (delta - beats * period).abs() < period * 0.15 {
                let strength = weight.min(later_weight);
                numerator += strength * beats * delta;
                denominator += strength * beats * beats;
            }
        }
    }
    let refined = if denominator > f64::EPSILON {
        numerator / denominator
    } else {
        period
    };
    Some(if (refined - period).abs() < period * 0.03 {
        refined
    } else {
        period
    })
}

fn phase_evidence(
    peaks: &[(f64, f64)],
    period: f64,
    flag: &AtomicBool,
) -> Option<(f64, f64, f64, f64)> {
    let tau = std::f64::consts::TAU;
    let (mut sin_sum, mut cos_sum, mut weight_sum) = (0.0, 0.0, 0.0);
    for (index, &(time, weight)) in peaks.iter().enumerate() {
        if index % 1024 == 0 && cancelled(flag) {
            return None;
        }
        let angle = tau * (time / period).rem_euclid(1.0);
        sin_sum += weight * angle.sin();
        cos_sum += weight * angle.cos();
        weight_sum += weight;
    }
    let concentration = sin_sum.hypot(cos_sum) / weight_sum.max(f64::EPSILON);
    let raw_phase = (sin_sum.atan2(cos_sum) / tau).rem_euclid(1.0) * period;
    let phase = if raw_phase >= period - 1e-9 {
        0.0
    } else {
        raw_phase
    };
    let mut aligned_weight = 0.0;
    let mut first = None;
    let mut last = None;
    let mut occupied = 0usize;
    for (index, &(time, weight)) in peaks.iter().enumerate() {
        if index % 1024 == 0 && cancelled(flag) {
            return None;
        }
        let beat = ((time - phase) / period).round() as i64;
        if (time - (phase + beat as f64 * period)).abs() <= period * 0.15 {
            aligned_weight += weight;
            if last != Some(beat) {
                occupied += 1;
            }
            first.get_or_insert(beat);
            last = Some(beat);
        }
    }
    let slots = match (first, last) {
        (Some(first), Some(last)) => (last - first + 1).max(1) as f64,
        _ => 1.0,
    };
    Some((
        phase,
        concentration,
        aligned_weight / weight_sum.max(f64::EPSILON),
        (occupied as f64 / slots).min(1.0),
    ))
}

#[derive(Clone, Copy)]
struct BeatBands {
    kick_like: bool,
    texture: f64,
}

fn band_window(bands: &[BandEnergy], start: f64, end: f64) -> Option<(f64, f64)> {
    if start < 0.0 || end > bands.len() as f64 / RATE || end <= start {
        return None;
    }
    let start = (start * RATE).ceil() as usize;
    let end = (end * RATE).ceil() as usize;
    let window = bands.get(start..end)?;
    if window.is_empty() {
        return None;
    }
    let (low, high) = window.iter().fold((0.0, 0.0), |(low, high), band| {
        (low + f64::from(band.low), high + f64::from(band.high))
    });
    Some((low / window.len() as f64, high / window.len() as f64))
}

/// Compare attack spectrum with the preceding sound, and measure sustained
/// spectral balance well after the attack. These are separate observations.
fn beat_bands(bands: &[BandEnergy], time: f64, period: f64) -> Option<BeatBands> {
    let (before_low, before_high) = band_window(bands, time - period * 0.18, time - period * 0.04)?;
    let (attack_low, attack_high) = band_window(bands, time, time + period * 0.20)?;
    let (body_low, body_high) = band_window(bands, time + period * 0.35, time + period * 0.85)?;
    let body = body_low + body_high;
    if body < MIN_BAND_ENERGY {
        return None;
    }
    let low_rise = (attack_low - before_low).max(0.0);
    let high_rise = (attack_high - before_high).max(0.0);
    let rise = low_rise + high_rise;
    let attack = attack_low + attack_high;
    let kick_like = rise > MIN_BAND_ENERGY
        && attack > MIN_BAND_ENERGY
        && low_rise / rise >= MIN_LOW_ATTACK_SHARE
        && low_rise / attack >= 0.15;
    Some(BeatBands {
        kick_like,
        texture: body_low / body,
    })
}

fn unresolved_downbeat(
    reason: &str,
    assessed: usize,
    agreeing: usize,
    score: f64,
) -> (Option<f64>, DownbeatEvidence) {
    (
        None,
        DownbeatEvidence {
            score,
            assessed_bars: assessed,
            agreeing_bars: agreeing,
            reason: reason.into(),
        },
    )
}

/// Compare all four rotations using low-frequency attacks AND changes in
/// sustained spectral balance across two beats on either side. Neither a
/// repeated accent nor a kick alone identifies bar one.
fn downbeat_evidence(
    bands: &[BandEnergy],
    phase: f64,
    period: f64,
    flag: &AtomicBool,
) -> Option<(Option<f64>, DownbeatEvidence)> {
    if bands.is_empty()
        || bands.len() > MAX_WINDOWS
        || !(0.3..=1.0).contains(&period)
        || !(0.0..period).contains(&phase)
    {
        return Some(unresolved_downbeat(
            "Bar one remains unresolved: spectral evidence is unavailable.",
            0,
            0,
            0.0,
        ));
    }
    let beat_count = ((bands.len() as f64 / RATE - phase) / period)
        .floor()
        .max(0.0) as usize;
    let mut beats = Vec::with_capacity(beat_count);
    for index in 0..beat_count {
        if index % 256 == 0 && cancelled(flag) {
            return None;
        }
        beats.push(beat_bands(bands, phase + index as f64 * period, period));
    }
    let mut bars = Vec::new();
    for bar in 1..beat_count / 4 {
        if cancelled(flag) {
            return None;
        }
        let start = bar * 4;
        if start + 4 >= beat_count {
            break;
        }
        let mut scores = [0.0_f64; 4];
        let mut complete = true;
        for (slot, score) in scores.iter_mut().enumerate() {
            let index = start + slot;
            let (Some(before_two), Some(before_one), Some(current), Some(after)) = (
                beats[index - 2],
                beats[index - 1],
                beats[index],
                beats[index + 1],
            ) else {
                complete = false;
                break;
            };
            let change = ((current.texture + after.texture) / 2.0
                - (before_two.texture + before_one.texture) / 2.0)
                .abs();
            if current.kick_like && change >= MIN_TEXTURE_CHANGE {
                *score = change;
            }
        }
        if !complete {
            continue;
        }
        let mut order = [0, 1, 2, 3];
        order.sort_by(|a, b| scores[*b].total_cmp(&scores[*a]));
        let vote = (scores[order[0]] - scores[order[1]] >= MIN_BAR_MARGIN).then_some(order[0]);
        bars.push((bar, scores, vote));
    }
    if bars.len() < MIN_COMPLETE_BARS {
        return Some(unresolved_downbeat(
            "Bar one remains unresolved: too few complete bars with spectral evidence.",
            bars.len(),
            0,
            0.0,
        ));
    }
    let mut votes = [0usize; 4];
    let mut totals = [0.0_f64; 4];
    for (_, scores, vote) in &bars {
        if let Some(slot) = vote {
            votes[*slot] += 1;
        }
        for slot in 0..4 {
            totals[slot] += scores[slot];
        }
    }
    let winner = (0..4).max_by_key(|slot| votes[*slot]).unwrap_or(0);
    let agreeing = votes[winner];
    let agreement = agreeing as f64 / bars.len() as f64;
    let runner = (0..4)
        .filter(|slot| *slot != winner)
        .map(|slot| totals[slot])
        .fold(0.0_f64, f64::max);
    let margin = (totals[winner] - runner) / bars.len() as f64;
    let first = bars[0].0;
    let span = bars[bars.len() - 1].0 - first + 1;
    let mut segment_counts = [0usize; 3];
    let mut segment_votes = [0usize; 3];
    let mut run = 0usize;
    let mut run_start = 0usize;
    let mut previous = None;
    let mut stable_start = None;
    for (bar, _, vote) in &bars {
        if cancelled(flag) {
            return None;
        }
        let segment = ((bar - first) * 3 / span).min(2);
        segment_counts[segment] += 1;
        if *vote == Some(winner) {
            segment_votes[segment] += 1;
            if previous != Some(*bar - 1) {
                run = 0;
            }
            if run == 0 {
                run_start = *bar;
            }
            run += 1;
            if run >= MIN_STABLE_BARS && stable_start.is_none() {
                stable_start = Some(run_start);
            }
            previous = Some(*bar);
        } else {
            run = 0;
            previous = None;
        }
    }
    let segment_agreement = (0..3)
        .map(|index| segment_votes[index] as f64 / segment_counts[index].max(1) as f64)
        .fold(1.0_f64, f64::min);
    let score = (agreement * segment_agreement * (margin / 0.30).clamp(0.0, 1.0)).clamp(0.0, 1.0);
    if bars.len() as f64 / (span as f64) < 0.60
        || segment_counts.iter().any(|count| *count < 3)
        || agreement < MIN_AGREEMENT
        || segment_agreement < MIN_SEGMENT_AGREEMENT
        || margin < MIN_BAR_MARGIN
        || stable_start.is_none()
    {
        return Some(unresolved_downbeat(
            "Bar one could not be distinguished from competing rotations across the recording.",
            bars.len(),
            agreeing,
            score,
        ));
    }
    let bar = stable_start.unwrap();
    let time = phase + (bar * 4 + winner) as f64 * period;
    Some((Some((time * 1000.0).round()), DownbeatEvidence {
        score, assessed_bars: bars.len(), agreeing_bars: agreeing,
        reason: "Repeated low-frequency attacks and sustained spectral changes distinguish this estimated bar position.".into(),
    }))
}

pub(crate) fn estimate(
    envelope: &[f32],
    bands: &[BandEnergy],
    flag: &AtomicBool,
) -> Option<GridEstimate> {
    if cancelled(flag) {
        return None;
    }
    if envelope.len() < MIN_WINDOWS || envelope.len() > MAX_WINDOWS {
        return Some(uncertain(
            "The audio is too short or exceeds the analysis window.",
        ));
    }
    let mut onset = Vec::with_capacity(envelope.len() - 1);
    for (index, pair) in envelope.windows(2).enumerate() {
        if index % 8192 == 0 && cancelled(flag) {
            return None;
        }
        onset.push(f64::from((pair[1] - pair[0]).max(0.0)));
    }
    let maximum = onset.iter().copied().fold(0.0_f64, f64::max);
    if maximum < 0.000_01 {
        return Some(uncertain("No usable rhythmic onsets were detected."));
    }
    let mean = onset.iter().sum::<f64>() / onset.len() as f64;
    let mut peaks = Vec::new();
    for index in 1..onset.len().saturating_sub(1) {
        if index % 8192 == 0 && cancelled(flag) {
            return None;
        }
        let value = onset[index];
        if value >= maximum * 0.12 && value >= onset[index - 1] && value > onset[index + 1] {
            if peaks.len() == MAX_PEAKS {
                return Some(uncertain(
                    "Too many transients to evaluate a stable grid within the analysis limit.",
                ));
            }
            peaks.push(((index + 1) as f64 / RATE, value));
        }
    }
    if peaks.len() < 8 {
        return Some(uncertain(
            "Too few distinct transients to establish a grid.",
        ));
    }
    for value in &mut onset {
        *value -= mean;
    }
    let mut scores = vec![0.0; MAX_LAG + 1];
    for (lag, score) in scores
        .iter_mut()
        .enumerate()
        .take(MAX_LAG + 1)
        .skip(MIN_LAG)
    {
        *score = correlation(&onset, lag, flag)?;
    }
    let mut candidates: Vec<usize> = (MIN_LAG..=MAX_LAG)
        .filter(|&lag| {
            (lag == MIN_LAG || scores[lag] >= scores[lag - 1])
                && (lag == MAX_LAG || scores[lag] >= scores[lag + 1])
        })
        .collect();
    candidates.sort_by(|a, b| scores[*b].total_cmp(&scores[*a]).then(a.cmp(b)));
    if candidates.is_empty() {
        return Some(uncertain("No periodic tempo peak was found."));
    }
    // Evaluate a bounded set of autocorrelation peaks with phase and occupancy.
    // This penalizes a half-time grid that misses intervening strong transients.
    let mut evaluated = Vec::new();
    for &lag in candidates.iter().take(8) {
        if cancelled(flag) {
            return None;
        }
        let period = refine_period(&peaks, refined_lag(&scores, lag) / RATE, flag)?;
        if !(0.3..=1.0).contains(&period) {
            continue;
        }
        let (phase, concentration, coverage, occupancy) = phase_evidence(&peaks, period, flag)?;
        let quality = scores[lag] * (coverage * occupancy).sqrt();
        evaluated.push((lag, period, phase, concentration, quality));
    }
    evaluated.sort_by(|a, b| b.4.total_cmp(&a.4).then(a.0.cmp(&b.0)));
    let primary_period_lag = evaluated
        .first()
        .map(|candidate| (candidate.1 * RATE).round() as usize);
    if let Some(primary_period_lag) = primary_period_lag {
        for harmonic_lag in [primary_period_lag / 2, primary_period_lag.saturating_mul(2)] {
            if !(MIN_LAG..=MAX_LAG).contains(&harmonic_lag)
                || evaluated
                    .iter()
                    .any(|candidate| candidate.0 == harmonic_lag)
                || scores[harmonic_lag] < 0.10
            {
                continue;
            }
            let period = refine_period(&peaks, refined_lag(&scores, harmonic_lag) / RATE, flag)?;
            if !(0.3..=1.0).contains(&period) {
                continue;
            }
            let (phase, concentration, coverage, occupancy) = phase_evidence(&peaks, period, flag)?;
            let quality = scores[harmonic_lag] * (coverage * occupancy).sqrt();
            evaluated.push((harmonic_lag, period, phase, concentration, quality));
        }
        evaluated.sort_by(|a, b| b.4.total_cmp(&a.4).then(a.0.cmp(&b.0)));
    }
    let Some(&(best, period, phase, concentration, quality)) = evaluated.first() else {
        return Some(uncertain("No tempo peak falls within the supported range."));
    };
    let periodicity = scores[best];
    if periodicity < 0.10 {
        return Some(uncertain("Rhythmic periodicity is too weak."));
    }
    let mut alternative_candidates: Vec<_> = evaluated
        .iter()
        .filter(|candidate| {
            candidate.0 != best && scores[candidate.0] >= MIN_ALTERNATIVE_PERIODICITY
        })
        .collect();
    alternative_candidates.sort_by(|left, right| {
        scores[right.0]
            .total_cmp(&scores[left.0])
            .then(left.0.cmp(&right.0))
    });
    let alternatives: Vec<TempoAlternative> = alternative_candidates
        .into_iter()
        .take(MAX_ALTERNATIVES)
        .map(|(lag, period, _, _, _)| TempoAlternative {
            bpm: 60.0 / period,
            score: scores[*lag],
        })
        .collect();
    let ambiguous = quality >= 0.10
        && evaluated
            .iter()
            .any(|candidate| candidate.0 != best && candidate.4 >= quality * AMBIGUITY_RATIO);
    let confidence = quality.min(concentration).clamp(0.0, 1.0);
    let reliable = confidence >= PERIODICITY_FLOOR && concentration >= PHASE_FLOOR && !ambiguous;
    let (mut downbeat, mut evidence) = downbeat_evidence(bands, phase, period, flag)?;
    if !reliable || concentration < 0.80 {
        downbeat = None;
        evidence.reason = "Bar one remains unresolved because beat timing is uncertain.".into();
    }
    let reason = if ambiguous {
        "Multiple tempo peaks are plausible, including possible half/double time."
    } else if concentration < PHASE_FLOOR {
        "Beat phase is unstable or the rhythm is irregular."
    } else if confidence < PERIODICITY_FLOOR {
        "Tempo periodicity or beat coverage is weak."
    } else if downbeat.is_none() {
        "Beat phase is supported; four-beat bar position remains unresolved."
    } else {
        "Repeated spectral boundary evidence supports a downbeat estimate."
    };
    if cancelled(flag) {
        return None;
    }
    Some(GridEstimate {
        candidate_bpm: Some(60.0 / period),
        interval_ms: Some(period * 1000.0),
        phase_ms: Some(phase * 1000.0),
        downbeat_ms: if reliable { downbeat } else { None },
        downbeat_evidence: Some(evidence),
        confidence,
        classification: if reliable {
            GridConfidence::High
        } else {
            GridConfidence::Low
        },
        alternatives,
        status: if reliable {
            GridStatus::Candidate
        } else {
            GridStatus::Uncertain
        },
        reason: reason.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn estimate(envelope: &[f32], flag: &AtomicBool) -> Option<GridEstimate> {
        super::estimate(envelope, &[], flag)
    }

    fn pulses(period: usize, phase: usize, length: usize) -> Vec<f32> {
        (0..length)
            .map(|index| {
                if index >= phase && (index - phase).is_multiple_of(period) {
                    1.0
                } else {
                    0.0
                }
            })
            .collect()
    }

    #[test]
    fn phase_is_measured_and_equal_pulses_do_not_establish_bar_one() {
        let grid = estimate(&pulses(50, 13, 3000), &AtomicBool::new(false)).unwrap();
        assert!((grid.candidate_bpm.unwrap() - 120.0).abs() < 2.0);
        assert!((grid.phase_ms.unwrap() - 130.0).abs() < 15.0);
        assert!(grid.downbeat_ms.is_none());
        assert_eq!(grid.status, GridStatus::Candidate);
        assert!(grid
            .downbeat_evidence
            .as_ref()
            .unwrap()
            .reason
            .contains("unresolved"));
        assert!(
            grid.alternatives.iter().any(|alternative| {
                (alternative.bpm - 60.0).abs() < 2.0 && alternative.score >= 0.8
            }),
            "{grid:#?}"
        );
    }

    #[test]
    fn silence_short_sparse_and_cancelled_are_not_confident() {
        let flag = AtomicBool::new(false);
        assert_eq!(
            estimate(&vec![0.0; 2000], &flag).unwrap().status,
            GridStatus::Uncertain
        );
        assert!(estimate(&pulses(50, 13, 200), &flag)
            .unwrap()
            .candidate_bpm
            .is_none());
        assert!(estimate(&pulses(500, 13, 2000), &flag)
            .unwrap()
            .candidate_bpm
            .is_none());
        assert!(estimate(&pulses(50, 13, 3000), &AtomicBool::new(true)).is_none());
    }

    #[test]
    fn competing_periodicities_keep_alternative_tempos() {
        let first = pulses(40, 11, 3000);
        let second = pulses(50, 17, 3000);
        let mixed: Vec<f32> = first.iter().zip(second).map(|(a, b)| a + b).collect();
        let grid = estimate(&mixed, &AtomicBool::new(false)).unwrap();
        assert!(!grid.alternatives.is_empty());
    }

    #[test]
    fn accented_and_irregular_patterns_expose_ambiguity() {
        let mut envelope = pulses(50, 13, 3000);
        for index in (13..envelope.len()).step_by(200) {
            envelope[index] = 2.0;
        }
        let grid = estimate(&envelope, &AtomicBool::new(false)).unwrap();
        assert!(grid.candidate_bpm.is_some());
        assert!(grid.downbeat_ms.is_none());
        let irregular: Vec<f32> = (0..3000)
            .map(|index| {
                if (index * index + 17 * index) % 137 == 0 {
                    1.0
                } else {
                    0.0
                }
            })
            .collect();
        assert_ne!(
            estimate(&irregular, &AtomicBool::new(false))
                .unwrap()
                .status,
            GridStatus::Candidate
        );
    }

    // Construct independent attack and sustained-band observations on a known
    // grid. Loud high-band backbeats do not supply low-frequency attack evidence.
    fn band_fixture(
        rotations: &[usize],
        intro_seconds: usize,
        dual_kicks: bool,
    ) -> Vec<BandEnergy> {
        let period = 0.5;
        let phase = 0.13;
        let length = ((intro_seconds as f64 + phase + rotations.len() as f64 * 4.0 * period) * RATE)
            as usize;
        (0..length)
            .map(|window| {
                let time = window as f64 / RATE - intro_seconds as f64;
                if time < phase {
                    return BandEnergy::default();
                }
                let beat = ((time - phase) / period).floor() as usize;
                let bar = beat / 4;
                if bar >= rotations.len() {
                    return BandEnergy::default();
                }
                let slot = (beat % 4 + 4 - rotations[bar] % 4) % 4;
                let position = (time - phase).rem_euclid(period);
                if position < 0.10 {
                    if slot == 0 || (dual_kicks && slot == 2) {
                        BandEnergy {
                            low: 2.0,
                            high: 0.1,
                        }
                    } else {
                        BandEnergy {
                            low: 0.1,
                            high: if slot % 2 == 1 { 8.0 } else { 2.0 },
                        }
                    }
                } else {
                    let low = if slot < 2 { 0.8 } else { 0.2 };
                    BandEnergy {
                        low,
                        high: 1.0 - low,
                    }
                }
            })
            .collect()
    }

    #[test]
    fn repeated_spectral_boundary_can_support_a_rotation_despite_loud_backbeats() {
        let bands = band_fixture(&[1; 32], 0, false);
        let (position, evidence) =
            downbeat_evidence(&bands, 0.13, 0.5, &AtomicBool::new(false)).unwrap();
        let position = position.unwrap();
        assert!(((position - 630.0) / 500.0).round() as i64 % 4 == 0);
        assert!(evidence.agreeing_bars >= MIN_COMPLETE_BARS);
        assert!(evidence.score > 0.0);
    }

    #[test]
    fn equal_accents_backbeat_only_and_competing_kicks_do_not_establish_bar_one() {
        let flag = AtomicBool::new(false);
        let mut equal = band_fixture(&[0; 32], 0, false);
        equal.fill(BandEnergy {
            low: 0.5,
            high: 0.5,
        });
        assert!(downbeat_evidence(&equal, 0.13, 0.5, &flag)
            .unwrap()
            .0
            .is_none());
        let competing = band_fixture(&[0; 32], 0, true);
        assert!(downbeat_evidence(&competing, 0.13, 0.5, &flag)
            .unwrap()
            .0
            .is_none());
        let mut loud = band_fixture(&[0; 32], 0, false);
        for (index, band) in loud.iter_mut().enumerate() {
            if index > 100 {
                *band = BandEnergy {
                    low: 0.5,
                    high: 0.5,
                };
            }
        }
        assert!(downbeat_evidence(&loud, 0.13, 0.5, &flag)
            .unwrap()
            .0
            .is_none());
    }

    #[test]
    fn intro_and_changing_rotations_require_sustained_evidence() {
        let flag = AtomicBool::new(false);
        let intro = band_fixture(&[0; 32], 40, false);
        let position = downbeat_evidence(&intro, 0.13, 0.5, &flag)
            .unwrap()
            .0
            .unwrap();
        assert!(position >= 40_130.0);
        let mut changing = [0; 32];
        changing[16..].fill(1);
        let bands = band_fixture(&changing, 0, false);
        assert!(downbeat_evidence(&bands, 0.13, 0.5, &flag)
            .unwrap()
            .0
            .is_none());
        let short = band_fixture(&[0; 4], 0, false);
        assert!(downbeat_evidence(&short, 0.13, 0.5, &flag)
            .unwrap()
            .0
            .is_none());
        assert!(downbeat_evidence(&intro, 0.13, 0.5, &AtomicBool::new(true)).is_none());
    }
}
