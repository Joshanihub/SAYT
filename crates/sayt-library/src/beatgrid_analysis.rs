//! Constant-tempo grid estimation from the shared 100 Hz RMS envelope.
//! Scores are heuristics, not probabilities. No bar position is inferred from phase alone.
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

pub(crate) const VERSION: &str = "rms-onset-phase-v1";
const RATE: f64 = 100.0;
const MIN_LAG: usize = 30;
const MAX_LAG: usize = 100;
const MIN_WINDOWS: usize = 800;
const MAX_WINDOWS: usize = 400_001;
const MAX_PEAKS: usize = 50_000;
const MAX_ALTERNATIVES: usize = 4;
const PERIODICITY_FLOOR: f64 = 0.35;
const PHASE_FLOOR: f64 = 0.65;
const AMBIGUITY_RATIO: f64 = 0.88;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TempoAlternative {
    pub bpm: f64,
    pub score: f64,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum GridStatus { Pending, Analyzing, Candidate, Uncertain, Failed, Cancelled, Stale }

impl GridStatus {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending", Self::Analyzing => "analyzing",
            Self::Candidate => "candidate", Self::Uncertain => "uncertain",
            Self::Failed => "failed", Self::Cancelled => "cancelled", Self::Stale => "stale",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum GridConfidence { High, Low }

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GridEstimate {
    pub candidate_bpm: Option<f64>,
    pub interval_ms: Option<f64>,
    pub phase_ms: Option<f64>,
    pub downbeat_ms: Option<f64>,
    pub confidence: f64,
    pub classification: GridConfidence,
    pub alternatives: Vec<TempoAlternative>,
    pub status: GridStatus,
    pub reason: String,
}

fn uncertain(reason: &str) -> GridEstimate {
    GridEstimate {
        candidate_bpm: None, interval_ms: None, phase_ms: None, downbeat_ms: None,
        confidence: 0.0, classification: GridConfidence::Low, alternatives: Vec::new(),
        status: GridStatus::Uncertain, reason: reason.into(),
    }
}

fn cancelled(flag: &AtomicBool) -> bool {
    flag.load(Ordering::Acquire)
}

fn correlation(onsets: &[f64], lag: usize, flag: &AtomicBool) -> Option<f64> {
    let mut product = 0.0;
    let mut left_energy = 0.0;
    let mut right_energy = 0.0;
    for (index, (left, right)) in onsets[..onsets.len() - lag].iter().zip(&onsets[lag..]).enumerate() {
        if index % 8192 == 0 && cancelled(flag) { return None; }
        product += left * right;
        left_energy += left * left;
        right_energy += right * right;
    }
    let norm = (left_energy * right_energy).sqrt();
    Some(if norm > f64::EPSILON { (product / norm).clamp(0.0, 1.0) } else { 0.0 })
}

fn refined_lag(scores: &[f64], lag: usize) -> f64 {
    if lag <= MIN_LAG || lag >= MAX_LAG { return lag as f64; }
    let curvature = scores[lag - 1] - 2.0 * scores[lag] + scores[lag + 1];
    if curvature.abs() < f64::EPSILON { return lag as f64; }
    lag as f64 + (0.5 * (scores[lag - 1] - scores[lag + 1]) / curvature).clamp(-0.5, 0.5)
}

fn refine_period(peaks: &[(f64, f64)], period: f64, flag: &AtomicBool) -> Option<f64> {
    let mut numerator = 0.0;
    let mut denominator = 0.0;
    for (index, &(time, weight)) in peaks.iter().enumerate() {
        if index % 1024 == 0 && cancelled(flag) { return None; }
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
    let refined = if denominator > f64::EPSILON { numerator / denominator } else { period };
    Some(if (refined - period).abs() < period * 0.03 { refined } else { period })
}

fn phase_evidence(peaks: &[(f64, f64)], period: f64, flag: &AtomicBool) -> Option<(f64, f64, f64, f64)> {
    let tau = std::f64::consts::TAU;
    let (mut sin_sum, mut cos_sum, mut weight_sum) = (0.0, 0.0, 0.0);
    for (index, &(time, weight)) in peaks.iter().enumerate() {
        if index % 1024 == 0 && cancelled(flag) { return None; }
        let angle = tau * (time / period).rem_euclid(1.0);
        sin_sum += weight * angle.sin();
        cos_sum += weight * angle.cos();
        weight_sum += weight;
    }
    let concentration = sin_sum.hypot(cos_sum) / weight_sum.max(f64::EPSILON);
    let raw_phase = (sin_sum.atan2(cos_sum) / tau).rem_euclid(1.0) * period;
    let phase = if raw_phase >= period - 1e-9 { 0.0 } else { raw_phase };
    let mut aligned_weight = 0.0;
    let mut first = None;
    let mut last = None;
    let mut occupied = 0usize;
    for (index, &(time, weight)) in peaks.iter().enumerate() {
        if index % 1024 == 0 && cancelled(flag) { return None; }
        let beat = ((time - phase) / period).round() as i64;
        if (time - (phase + beat as f64 * period)).abs() <= period * 0.15 {
            aligned_weight += weight;
            if last != Some(beat) { occupied += 1; }
            first.get_or_insert(beat);
            last = Some(beat);
        }
    }
    let slots = match (first, last) { (Some(first), Some(last)) => (last - first + 1).max(1) as f64, _ => 1.0 };
    Some((phase, concentration, aligned_weight / weight_sum.max(f64::EPSILON), (occupied as f64 / slots).min(1.0)))
}

pub(crate) fn estimate(envelope: &[f32], flag: &AtomicBool) -> Option<GridEstimate> {
    if cancelled(flag) { return None; }
    if envelope.len() < MIN_WINDOWS || envelope.len() > MAX_WINDOWS {
        return Some(uncertain("The audio is too short or exceeds the analysis window."));
    }
    let mut onset = Vec::with_capacity(envelope.len() - 1);
    for (index, pair) in envelope.windows(2).enumerate() {
        if index % 8192 == 0 && cancelled(flag) { return None; }
        onset.push(f64::from((pair[1] - pair[0]).max(0.0)));
    }
    let maximum = onset.iter().copied().fold(0.0_f64, f64::max);
    if maximum < 0.000_01 { return Some(uncertain("No usable rhythmic onsets were detected.")); }
    let mean = onset.iter().sum::<f64>() / onset.len() as f64;
    let mut peaks = Vec::new();
    for index in 1..onset.len().saturating_sub(1) {
        if index % 8192 == 0 && cancelled(flag) { return None; }
        let value = onset[index];
        if value >= maximum * 0.12 && value >= onset[index - 1] && value > onset[index + 1] {
            if peaks.len() == MAX_PEAKS {
                return Some(uncertain("Too many transients to evaluate a stable grid within the analysis limit."));
            }
            peaks.push(((index + 1) as f64 / RATE, value));
        }
    }
    if peaks.len() < 8 { return Some(uncertain("Too few distinct transients to establish a grid.")); }
    for value in &mut onset { *value -= mean; }
    let mut scores = vec![0.0; MAX_LAG + 1];
    for lag in MIN_LAG..=MAX_LAG {
        scores[lag] = correlation(&onset, lag, flag)?;
    }
    let mut candidates: Vec<usize> = (MIN_LAG..=MAX_LAG)
        .filter(|&lag| (lag == MIN_LAG || scores[lag] >= scores[lag - 1])
            && (lag == MAX_LAG || scores[lag] >= scores[lag + 1]))
        .collect();
    candidates.sort_by(|a, b| scores[*b].total_cmp(&scores[*a]).then(a.cmp(b)));
    if candidates.is_empty() { return Some(uncertain("No periodic tempo peak was found.")); }
    // Evaluate a bounded set of autocorrelation peaks with phase and occupancy.
    // This penalizes a half-time grid that misses intervening strong transients.
    let mut evaluated = Vec::new();
    for &lag in candidates.iter().take(8) {
        if cancelled(flag) { return None; }
        let period = refine_period(&peaks, refined_lag(&scores, lag) / RATE, flag)?;
        if !(0.3..=1.0).contains(&period) { continue; }
        let (phase, concentration, coverage, occupancy) = phase_evidence(&peaks, period, flag)?;
        let quality = scores[lag] * (coverage * occupancy).sqrt();
        evaluated.push((lag, period, phase, concentration, quality));
    }
    evaluated.sort_by(|a, b| b.4.total_cmp(&a.4).then(a.0.cmp(&b.0)));
    let Some(&(best, period, phase, concentration, quality)) = evaluated.first() else {
        return Some(uncertain("No tempo peak falls within the supported range."));
    };
    let periodicity = scores[best];
    if periodicity < 0.10 { return Some(uncertain("Rhythmic periodicity is too weak.")); }
    let mut accents = [0.0_f64; 4];
    let mut counts = [0_usize; 4];
    let mut first_times = [f64::INFINITY; 4];
    for &(time, weight) in &peaks {
        let beat = ((time - phase) / period).round();
        if (time - (phase + beat * period)).abs() <= period * 0.15 {
            let slot = (beat as i64).rem_euclid(4) as usize;
            accents[slot] += weight;
            counts[slot] += 1;
            first_times[slot] = first_times[slot].min(time);
        }
    }
    let means: [f64; 4] = std::array::from_fn(|index| accents[index] / counts[index].max(1) as f64);
    let accent_slot = (0..4).max_by(|a, b| means[*a].total_cmp(&means[*b])).unwrap_or(0);
    let other_mean = (means.iter().sum::<f64>() - means[accent_slot]) / 3.0;
    let mut recurring_accents = 0usize;
    for (index, &(time, weight)) in peaks.iter().enumerate() {
        if index % 1024 == 0 && cancelled(flag) { return None; }
        let beat = ((time - phase) / period).round();
        if (beat as i64).rem_euclid(4) as usize == accent_slot
            && (time - (phase + beat * period)).abs() <= period * 0.15
            && weight > other_mean * 1.25 {
            recurring_accents += 1;
        }
    }
    // Repeated accents support a bar-one estimate. A single loud onset cannot establish it.
    let downbeat = if concentration >= 0.80 && counts.iter().all(|count| *count >= 8)
        && recurring_accents * 10 >= counts[accent_slot] * 7
        && means[accent_slot] > other_mean * 1.5 && first_times[accent_slot].is_finite() {
        let first_beat = ((first_times[accent_slot] - phase) / period).round();
        Some(((phase + first_beat * period) * 1000.0).max(0.0).round())
    } else { None };
    let alternatives: Vec<TempoAlternative> = evaluated.iter().skip(1)
        .take(MAX_ALTERNATIVES)
        .map(|(_, period, _, _, score)| TempoAlternative { bpm: 60.0 / period, score: *score })
        .collect();
    let ambiguous = quality >= 0.10 && alternatives.iter().any(|alternative| alternative.score >= quality * AMBIGUITY_RATIO);
    let confidence = quality.min(concentration).clamp(0.0, 1.0);
    let reliable = confidence >= PERIODICITY_FLOOR && concentration >= PHASE_FLOOR && !ambiguous;
    let reason = if ambiguous { "Multiple tempo peaks are plausible, including possible half/double time." }
        else if concentration < PHASE_FLOOR { "Beat phase is unstable or the rhythm is irregular." }
        else if confidence < PERIODICITY_FLOOR { "Tempo periodicity or beat coverage is weak." }
        else if downbeat.is_none() { "Beat phase is supported; four-beat bar position remains unresolved." }
        else { "Repeated four-beat accent evidence supports a downbeat candidate." };
    if cancelled(flag) { return None; }
    Some(GridEstimate {
        candidate_bpm: Some(60.0 / period), interval_ms: Some(period * 1000.0),
        phase_ms: Some(phase * 1000.0), downbeat_ms: if reliable { downbeat } else { None },
        confidence, classification: if reliable { GridConfidence::High } else { GridConfidence::Low },
        alternatives, status: if reliable { GridStatus::Candidate } else { GridStatus::Uncertain },
        reason: reason.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pulses(period: usize, phase: usize, length: usize) -> Vec<f32> {
        (0..length).map(|index| if index >= phase && (index - phase) % period == 0 { 1.0 } else { 0.0 }).collect()
    }

    #[test]
    fn phase_is_measured_and_equal_pulses_do_not_establish_bar_one() {
        let grid = estimate(&pulses(50, 13, 3000), &AtomicBool::new(false)).unwrap();
        assert!((grid.candidate_bpm.unwrap() - 120.0).abs() < 2.0);
        assert!((grid.phase_ms.unwrap() - 130.0).abs() < 15.0);
        assert!(grid.downbeat_ms.is_none());
        assert!(grid.alternatives.iter().any(|alternative| (alternative.bpm - 60.0).abs() < 2.0));
    }

    #[test]
    fn silence_short_sparse_and_cancelled_are_not_confident() {
        let flag = AtomicBool::new(false);
        assert_eq!(estimate(&vec![0.0; 2000], &flag).unwrap().status, GridStatus::Uncertain);
        assert!(estimate(&pulses(50, 13, 200), &flag).unwrap().candidate_bpm.is_none());
        assert!(estimate(&pulses(500, 13, 2000), &flag).unwrap().candidate_bpm.is_none());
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
        for index in (13..envelope.len()).step_by(200) { envelope[index] = 2.0; }
        let grid = estimate(&envelope, &AtomicBool::new(false)).unwrap();
        assert!(grid.candidate_bpm.is_some());
        assert!(grid.downbeat_ms.is_some());
        let irregular: Vec<f32> = (0..3000).map(|index| if (index * index + 17 * index) % 137 == 0 { 1.0 } else { 0.0 }).collect();
        assert_ne!(estimate(&irregular, &AtomicBool::new(false)).unwrap().status, GridStatus::Candidate);
    }
}
