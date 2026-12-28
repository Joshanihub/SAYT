//! Bounded, review-only structural proposals from the shared PCM decode.
//! Boundary and label scores are heuristics, not probabilities.
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

use crate::PhraseSectionKind;

pub(crate) const VERSION: &str = "multiscale-structure-v1";
const ENVELOPE_WINDOWS_PER_SECOND: usize = 100;
const WINDOWS_PER_FEATURE_FRAME: usize = 25;
const FEATURE_FRAMES_PER_SECOND: usize = ENVELOPE_WINDOWS_PER_SECOND / WINDOWS_PER_FEATURE_FRAME;
const MAX_FEATURE_FRAMES: usize = 16_001;
const MIN_ANALYSIS_SECONDS: usize = 16;
const CONTEXT_SECONDS: [usize; 3] = [2, 8, 24];
const MIN_BOUNDARY_SCORE: f64 = 0.24;
const MIN_BOUNDARY_SPACING_SECONDS: usize = 6;
const MIN_SECTION_SECONDS: usize = 6;
const MAX_INTERNAL_BOUNDARIES: usize = 24;
const FEATURE_EPSILON: f64 = 0.000_01;
const ENERGY_LOG_RANGE: f64 = 1.5;
const ATTACK_RANGE: f64 = 0.35;
const FLUX_RANGE: f64 = 0.35;
const ENERGY_WEIGHT: f64 = 0.35;
const SPECTRAL_WEIGHT: f64 = 0.35;
const ATTACK_WEIGHT: f64 = 0.20;
const FLUX_WEIGHT: f64 = 0.10;
const INTRO_OUTRO_ENERGY_RATIO: f64 = 0.72;
const BREAK_ENERGY_RATIO: f64 = 0.68;
const DROP_ENERGY_RATIO: f64 = 1.35;
const BUILD_ENERGY_RATIO: f64 = 1.30;
const GROOVE_SIMILARITY: f64 = 0.72;
const GROOVE_ACTIVITY_FLOOR: f64 = 0.005;
const GROOVE_MIN_VARIANCE: f64 = 0.000_1;
const MAX_ALIGNMENT_DRIFT_MS: f64 = 500.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct PhraseFrame {
    pub rms: f32,
    pub low: f32,
    pub mid: f32,
    pub high: f32,
    pub attack: f32,
    pub flux: f32,
}

/// Compact quarter-second summaries. Memory is capped by the decoder's 32M-frame limit.
pub(crate) struct PhraseFeatureCollector {
    count: usize,
    energy_sum: f64,
    band_sum: [f64; 3],
    attack_sum: f64,
    flux_sum: f64,
    previous_rms: Option<f64>,
    previous_bands: [f64; 3],
    frames: Vec<PhraseFrame>,
}

impl PhraseFeatureCollector {
    pub(crate) fn new() -> Self {
        Self {
            count: 0,
            energy_sum: 0.0,
            band_sum: [0.0; 3],
            attack_sum: 0.0,
            flux_sum: 0.0,
            previous_rms: None,
            previous_bands: [0.0; 3],
            frames: Vec::with_capacity(MAX_FEATURE_FRAMES),
        }
    }

    /// Add one 10 ms RMS and three-band energy observation.
    pub(crate) fn push(&mut self, rms: f64, low: f64, mid: f64, high: f64) {
        let energy = low.max(0.0) + mid.max(0.0) + high.max(0.0);
        let bands = if energy > f64::EPSILON {
            [
                low.max(0.0) / energy,
                mid.max(0.0) / energy,
                high.max(0.0) / energy,
            ]
        } else {
            [0.0; 3]
        };
        let normalized_rms = rms.max(0.0);
        if let Some(previous) = self.previous_rms {
            self.attack_sum += (normalized_rms - previous).max(0.0)
                / (normalized_rms + previous + FEATURE_EPSILON);
            self.flux_sum += bands
                .iter()
                .zip(self.previous_bands)
                .map(|(current, previous)| (current - previous).abs())
                .sum::<f64>()
                * 0.5;
        }
        self.previous_rms = Some(normalized_rms);
        self.previous_bands = bands;
        self.energy_sum += normalized_rms * normalized_rms;
        for band in 0..3 {
            self.band_sum[band] += bands[band];
        }
        self.count += 1;
        if self.count == WINDOWS_PER_FEATURE_FRAME {
            self.flush();
        }
    }

    fn flush(&mut self) {
        if self.count == 0 {
            return;
        }
        if self.frames.len() >= MAX_FEATURE_FRAMES {
            self.count = 0;
            self.energy_sum = 0.0;
            self.band_sum = [0.0; 3];
            self.attack_sum = 0.0;
            self.flux_sum = 0.0;
            return;
        }
        let count = self.count as f64;
        self.frames.push(PhraseFrame {
            rms: (self.energy_sum / count).sqrt() as f32,
            low: (self.band_sum[0] / count) as f32,
            mid: (self.band_sum[1] / count) as f32,
            high: (self.band_sum[2] / count) as f32,
            attack: (self.attack_sum / count) as f32,
            flux: (self.flux_sum / count) as f32,
        });
        self.count = 0;
        self.energy_sum = 0.0;
        self.band_sum = [0.0; 3];
        self.attack_sum = 0.0;
        self.flux_sum = 0.0;
    }

    pub(crate) fn finish(mut self) -> Vec<PhraseFrame> {
        self.flush();
        self.frames
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PhraseAlignment {
    ManualBarAnchor,
    EstimatedDownbeat,
    EstimatedBeatPhase,
    ElapsedTime,
    TrackEdge,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PhraseConfidence {
    Low,
    Moderate,
    Strong,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PhraseBoundaryEvidence {
    pub heuristic_score: f64,
    pub energy_change: f64,
    pub spectral_change: f64,
    pub transient_change: f64,
    pub flux_change: f64,
    pub alignment: PhraseAlignment,
}

#[derive(Clone, Debug)]
pub(crate) struct DetectedPhraseProposal {
    pub start_ms: u64,
    pub end_ms: u64,
    pub kind: Option<PhraseSectionKind>,
    pub heuristic_score: f64,
    pub confidence: PhraseConfidence,
    pub start_evidence: PhraseBoundaryEvidence,
    pub end_evidence: PhraseBoundaryEvidence,
    pub explanation: String,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct BeatAlignment {
    pub interval_ms: Option<f64>,
    pub phase_ms: Option<f64>,
    pub estimated_downbeat_ms: Option<f64>,
    pub manual_anchor_ms: Option<u64>,
}

#[derive(Clone, Copy, Debug, Default)]
struct Components {
    energy: f64,
    spectral: f64,
    attack: f64,
    flux: f64,
}

impl Components {
    fn score(self) -> f64 {
        (self.energy * ENERGY_WEIGHT
            + self.spectral * SPECTRAL_WEIGHT
            + self.attack * ATTACK_WEIGHT
            + self.flux * FLUX_WEIGHT)
            .clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy, Debug)]
struct Boundary {
    position_ms: u64,
    evidence: PhraseBoundaryEvidence,
}

fn cancelled(flag: &AtomicBool) -> bool {
    flag.load(Ordering::Acquire)
}

fn prefix(frames: &[PhraseFrame]) -> Vec<[f64; 6]> {
    let mut sums = Vec::with_capacity(frames.len() + 1);
    sums.push([0.0; 6]);
    for frame in frames {
        let previous = *sums.last().unwrap_or(&[0.0; 6]);
        sums.push([
            previous[0] + f64::from(frame.rms),
            previous[1] + f64::from(frame.low),
            previous[2] + f64::from(frame.mid),
            previous[3] + f64::from(frame.high),
            previous[4] + f64::from(frame.attack),
            previous[5] + f64::from(frame.flux),
        ]);
    }
    sums
}

fn average(prefix: &[[f64; 6]], start: usize, end: usize) -> [f64; 6] {
    let count = end.saturating_sub(start).max(1) as f64;
    std::array::from_fn(|index| (prefix[end][index] - prefix[start][index]) / count)
}

fn change(before: [f64; 6], after: [f64; 6]) -> Components {
    let energy = ((before[0] + FEATURE_EPSILON) / (after[0] + FEATURE_EPSILON))
        .ln()
        .abs()
        .min(ENERGY_LOG_RANGE)
        / ENERGY_LOG_RANGE;
    let spectral = ((before[1] - after[1]).abs()
        + (before[2] - after[2]).abs()
        + (before[3] - after[3]).abs())
        * 0.5;
    let attack = (before[4] - after[4]).abs().min(ATTACK_RANGE) / ATTACK_RANGE;
    let flux = (before[5] - after[5]).abs().min(FLUX_RANGE) / FLUX_RANGE;
    Components {
        energy,
        spectral,
        attack,
        flux,
    }
}

fn score_boundaries(frames: &[PhraseFrame], flag: &AtomicBool) -> Option<Vec<(f64, Components)>> {
    let sums = prefix(frames);
    let mut result = vec![(0.0, Components::default()); frames.len()];
    for (boundary, result_at_boundary) in result
        .iter_mut()
        .enumerate()
        .take(frames.len().saturating_sub(1))
        .skip(1)
    {
        if boundary % 256 == 0 && cancelled(flag) {
            return None;
        }
        let mut total = Components::default();
        let mut contexts = 0.0;
        for seconds in CONTEXT_SECONDS {
            let width = seconds * FEATURE_FRAMES_PER_SECOND;
            if boundary < width || boundary + width > frames.len() {
                continue;
            }
            let current = change(
                average(&sums, boundary - width, boundary),
                average(&sums, boundary, boundary + width),
            );
            total.energy += current.energy;
            total.spectral += current.spectral;
            total.attack += current.attack;
            total.flux += current.flux;
            contexts += 1.0;
        }
        if contexts > 0.0 {
            total.energy /= contexts;
            total.spectral /= contexts;
            total.attack /= contexts;
            total.flux /= contexts;
            *result_at_boundary = (total.score(), total);
        }
    }
    Some(result)
}

fn smooth_scores(scores: &[(f64, Components)]) -> Vec<f64> {
    (0..scores.len())
        .map(|index| {
            let start = index.saturating_sub(1);
            let end = (index + 2).min(scores.len());
            scores[start..end].iter().map(|entry| entry.0).sum::<f64>() / (end - start) as f64
        })
        .collect()
}

fn align_boundary(position_ms: u64, timing: BeatAlignment) -> Boundary {
    let try_snap = |origin: f64, interval: f64, beats_per_bar: f64, alignment| {
        if !origin.is_finite() || !interval.is_finite() || interval <= 0.0 {
            return None;
        }
        let spacing = interval * beats_per_bar;
        let snapped = origin + ((position_ms as f64 - origin) / spacing).round() * spacing;
        let maximum_drift = (interval * 0.20).min(MAX_ALIGNMENT_DRIFT_MS);
        ((snapped - position_ms as f64).abs() <= maximum_drift && snapped >= 0.0)
            .then_some((snapped.round() as u64, alignment))
    };
    let aligned = timing.interval_ms.and_then(|interval| {
        timing
            .manual_anchor_ms
            .and_then(|origin| {
                try_snap(
                    origin as f64,
                    interval,
                    4.0,
                    PhraseAlignment::ManualBarAnchor,
                )
            })
            .or_else(|| {
                timing.estimated_downbeat_ms.and_then(|origin| {
                    try_snap(origin, interval, 4.0, PhraseAlignment::EstimatedDownbeat)
                })
            })
            .or_else(|| {
                timing.phase_ms.and_then(|origin| {
                    try_snap(origin, interval, 1.0, PhraseAlignment::EstimatedBeatPhase)
                })
            })
    });
    let (position_ms, alignment) = aligned.unwrap_or((position_ms, PhraseAlignment::ElapsedTime));
    Boundary {
        position_ms,
        evidence: PhraseBoundaryEvidence {
            heuristic_score: 0.0,
            energy_change: 0.0,
            spectral_change: 0.0,
            transient_change: 0.0,
            flux_change: 0.0,
            alignment,
        },
    }
}

fn boundary_from_score(
    position_ms: u64,
    score: f64,
    components: Components,
    timing: BeatAlignment,
) -> Boundary {
    let mut boundary = align_boundary(position_ms, timing);
    boundary.evidence.heuristic_score = score;
    boundary.evidence.energy_change = components.energy;
    boundary.evidence.spectral_change = components.spectral;
    boundary.evidence.transient_change = components.attack;
    boundary.evidence.flux_change = components.flux;
    boundary
}

fn mean_rms(frames: &[PhraseFrame], start_ms: u64, end_ms: u64) -> f64 {
    let frames_per_second = FEATURE_FRAMES_PER_SECOND as u64;
    let start = start_ms
        .saturating_mul(frames_per_second)
        .saturating_div(1_000) as usize;
    let end = end_ms
        .saturating_mul(frames_per_second)
        .saturating_add(999)
        .saturating_div(1_000) as usize;
    if start >= end || start >= frames.len() {
        return 0.0;
    }
    frames[start..end.min(frames.len())]
        .iter()
        .map(|frame| f64::from(frame.rms))
        .sum::<f64>()
        / (end.min(frames.len()) - start) as f64
}

fn repeated_activity(frames: &[PhraseFrame], start_ms: u64, end_ms: u64) -> Option<f64> {
    let frames_per_second = FEATURE_FRAMES_PER_SECOND as u64;
    let start = start_ms
        .saturating_mul(frames_per_second)
        .saturating_div(1_000) as usize;
    let end = end_ms
        .saturating_mul(frames_per_second)
        .saturating_add(999)
        .saturating_div(1_000) as usize;
    let segment = frames.get(start..end.min(frames.len()))?;
    if segment.len() < 6 * FEATURE_FRAMES_PER_SECOND {
        return None;
    }
    let accents: Vec<f64> = segment
        .iter()
        .map(|frame| f64::from(frame.attack) * 0.65 + f64::from(frame.flux) * 0.35)
        .collect();
    let mean = accents.iter().sum::<f64>() / accents.len() as f64;
    let variance = accents
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / accents.len() as f64;
    if mean < GROOVE_ACTIVITY_FLOOR || variance < GROOVE_MIN_VARIANCE {
        return None;
    }
    let mut best: f64 = 0.0;
    // At four observations per second, two to four frames cover beat periods
    // from roughly 60 to 120 BPM. Longer-lag correlations admitted accidental
    // pseudo-periodicity in smooth but non-rhythmic material.
    for lag in 2..=(4.min(segment.len() / 2)) {
        let count = segment.len() - lag;
        let left_mean = accents[..count].iter().sum::<f64>() / count as f64;
        let right_mean = accents[lag..].iter().sum::<f64>() / count as f64;
        let mut product = 0.0;
        let mut left_energy = 0.0;
        let mut right_energy = 0.0;
        for index in 0..count {
            let left = accents[index] - left_mean;
            let right = accents[index + lag] - right_mean;
            product += left * right;
            left_energy += left * left;
            right_energy += right * right;
        }
        let norm = (left_energy * right_energy).sqrt();
        if norm > f64::EPSILON {
            best = best.max((product / norm).clamp(0.0, 1.0));
        }
    }
    Some(best)
}

fn classify_section(
    frames: &[PhraseFrame],
    start_ms: u64,
    end_ms: u64,
    index: usize,
    section_count: usize,
    global_rms: f64,
) -> (Option<PhraseSectionKind>, String) {
    let section_rms = mean_rms(frames, start_ms, end_ms);
    let before_rms = if start_ms >= 3_000 {
        mean_rms(frames, start_ms - 3_000, start_ms)
    } else {
        section_rms
    };
    let after_rms = mean_rms(frames, end_ms, end_ms.saturating_add(3_000));
    if index == 0
        && section_rms < global_rms * INTRO_OUTRO_ENERGY_RATIO
        && section_rms
            < mean_rms(frames, end_ms, end_ms.saturating_add(8_000)) * INTRO_OUTRO_ENERGY_RATIO
    {
        return (
            Some(PhraseSectionKind::Intro),
            "The opening section has lower RMS energy than the following passage.".into(),
        );
    }
    if index + 1 == section_count
        && section_rms < global_rms * INTRO_OUTRO_ENERGY_RATIO
        && section_rms
            < mean_rms(frames, start_ms.saturating_sub(8_000), start_ms) * INTRO_OUTRO_ENERGY_RATIO
    {
        return (
            Some(PhraseSectionKind::Outro),
            "The ending section has lower RMS energy than the preceding passage.".into(),
        );
    }
    if index > 0
        && index + 1 < section_count
        && section_rms < before_rms * BREAK_ENERGY_RATIO
        && section_rms < after_rms * BREAK_ENERGY_RATIO
    {
        return (
            Some(PhraseSectionKind::Break),
            "Energy falls between stronger passages on both sides.".into(),
        );
    }
    let first_third_end = start_ms + (end_ms - start_ms) / 3;
    let last_third_start = start_ms + (end_ms - start_ms) * 2 / 3;
    let early = mean_rms(frames, start_ms, first_third_end);
    let late = mean_rms(frames, last_third_start, end_ms);
    if late > early * BUILD_ENERGY_RATIO && late - early > 0.03 {
        return (
            Some(PhraseSectionKind::Build),
            "RMS energy rises across the section.".into(),
        );
    }
    if index > 0 && section_rms > before_rms * DROP_ENERGY_RATIO {
        return (
            Some(PhraseSectionKind::Drop),
            "The section begins with a marked RMS-energy increase.".into(),
        );
    }
    if repeated_activity(frames, start_ms, end_ms).is_some_and(|score| score >= GROOVE_SIMILARITY) {
        return (
            Some(PhraseSectionKind::Groove),
            "Transient and spectral-flux activity repeats across multiple seconds.".into(),
        );
    }
    (
        None,
        "A multi-scale audio change brackets this passage, but its musical role is unresolved."
            .into(),
    )
}

fn confidence(score: f64) -> PhraseConfidence {
    if score >= 0.60 {
        PhraseConfidence::Strong
    } else if score >= 0.40 {
        PhraseConfidence::Moderate
    } else {
        PhraseConfidence::Low
    }
}

/// Detect transitions from complete-track quarter-second features, then propose intervals.
/// Returns `None` when cancelled. Beat phase never implies bar one.
pub(crate) fn detect(
    frames: &[PhraseFrame],
    coverage_ms: u64,
    timing: BeatAlignment,
    flag: &AtomicBool,
) -> Option<Vec<DetectedPhraseProposal>> {
    if cancelled(flag) {
        return None;
    }
    if frames.len() < MIN_ANALYSIS_SECONDS * FEATURE_FRAMES_PER_SECOND {
        return Some(Vec::new());
    }
    let scored = score_boundaries(frames, flag)?;
    let smoothed = smooth_scores(&scored);
    let mut ranked: Vec<usize> = (1..smoothed.len().saturating_sub(1))
        .filter(|index| {
            smoothed[*index] >= MIN_BOUNDARY_SCORE
                && smoothed[*index] >= smoothed[*index - 1]
                && smoothed[*index] > smoothed[*index + 1]
        })
        .collect();
    ranked.sort_by(|left, right| {
        smoothed[*right]
            .total_cmp(&smoothed[*left])
            .then(left.cmp(right))
    });
    let mut chosen = Vec::new();
    for index in ranked {
        if cancelled(flag) {
            return None;
        }
        if chosen.iter().all(|other: &usize| {
            other.abs_diff(index) >= MIN_BOUNDARY_SPACING_SECONDS * FEATURE_FRAMES_PER_SECOND
        }) {
            chosen.push(index);
            if chosen.len() == MAX_INTERNAL_BOUNDARIES {
                break;
            }
        }
    }
    chosen.sort_unstable();
    if chosen.is_empty() {
        if let Some(repetition_score) =
            repeated_activity(frames, 0, coverage_ms).filter(|score| *score >= GROOVE_SIMILARITY)
        {
            let (kind, mut explanation) = classify_section(
                frames,
                0,
                coverage_ms,
                0,
                1,
                frames.iter().map(|frame| f64::from(frame.rms)).sum::<f64>() / frames.len() as f64,
            );
            explanation.push_str(&format!(
                " Whole-track repeated-activity similarity scored {:.0}% (heuristic).",
                repetition_score * 100.0
            ));
            let edge = PhraseBoundaryEvidence {
                heuristic_score: 0.0,
                energy_change: 0.0,
                spectral_change: 0.0,
                transient_change: 0.0,
                flux_change: 0.0,
                alignment: PhraseAlignment::TrackEdge,
            };
            return Some(vec![DetectedPhraseProposal {
                start_ms: 0,
                end_ms: coverage_ms,
                kind,
                heuristic_score: repetition_score,
                confidence: confidence(repetition_score),
                start_evidence: edge,
                end_evidence: edge,
                explanation,
            }]);
        }
        return Some(Vec::new());
    }
    let mut boundaries = vec![Boundary {
        position_ms: 0,
        evidence: PhraseBoundaryEvidence {
            heuristic_score: 0.0,
            energy_change: 0.0,
            spectral_change: 0.0,
            transient_change: 0.0,
            flux_change: 0.0,
            alignment: PhraseAlignment::TrackEdge,
        },
    }];
    for index in chosen {
        let raw_position =
            (index * 1_000 / FEATURE_FRAMES_PER_SECOND).min(coverage_ms as usize) as u64;
        let boundary = boundary_from_score(raw_position, smoothed[index], scored[index].1, timing);
        if boundary.position_ms > boundaries.last().map_or(0, |last| last.position_ms)
            && boundary.position_ms < coverage_ms
        {
            boundaries.push(boundary);
        }
    }
    boundaries.push(Boundary {
        position_ms: coverage_ms,
        evidence: PhraseBoundaryEvidence {
            heuristic_score: 0.0,
            energy_change: 0.0,
            spectral_change: 0.0,
            transient_change: 0.0,
            flux_change: 0.0,
            alignment: PhraseAlignment::TrackEdge,
        },
    });
    let global_rms =
        frames.iter().map(|frame| f64::from(frame.rms)).sum::<f64>() / frames.len() as f64;
    let segment_count = boundaries.len().saturating_sub(1);
    let mut proposals = Vec::new();
    for index in 0..segment_count {
        if cancelled(flag) {
            return None;
        }
        let start = boundaries[index];
        let end = boundaries[index + 1];
        if end.position_ms.saturating_sub(start.position_ms) < (MIN_SECTION_SECONDS as u64) * 1_000
        {
            continue;
        }
        let (kind, explanation) = classify_section(
            frames,
            start.position_ms,
            end.position_ms,
            index,
            segment_count,
            global_rms,
        );
        let scores: Vec<f64> = [start.evidence.heuristic_score, end.evidence.heuristic_score]
            .into_iter()
            .filter(|score| *score > 0.0)
            .collect();
        let heuristic_score = if scores.is_empty() {
            0.0
        } else {
            scores.iter().sum::<f64>() / scores.len() as f64
        };
        proposals.push(DetectedPhraseProposal {
            start_ms: start.position_ms,
            end_ms: end.position_ms,
            kind,
            heuristic_score,
            confidence: confidence(heuristic_score),
            start_evidence: start.evidence,
            end_evidence: end.evidence,
            explanation,
        });
    }
    Some(proposals)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(rms: f32, attack: f32, flux: f32) -> PhraseFrame {
        PhraseFrame {
            rms,
            low: 0.55,
            mid: 0.30,
            high: 0.15,
            attack,
            flux,
        }
    }

    fn frames_for_seconds(
        seconds: usize,
        mut make_frame: impl FnMut(usize, usize) -> PhraseFrame,
    ) -> Vec<PhraseFrame> {
        (0..seconds * FEATURE_FRAMES_PER_SECOND)
            .map(|index| {
                make_frame(
                    index / FEATURE_FRAMES_PER_SECOND,
                    index % FEATURE_FRAMES_PER_SECOND,
                )
            })
            .collect()
    }

    fn rhythmic_frame(rms: f32, quarter: usize) -> PhraseFrame {
        let accent = if quarter.is_multiple_of(2) {
            0.45
        } else {
            0.04
        };
        PhraseFrame {
            rms,
            low: 0.48,
            mid: 0.35,
            high: 0.17,
            attack: accent,
            flux: accent * 0.8,
        }
    }

    #[test]
    fn multiscale_changes_propose_long_opening_and_ending_sections() {
        let frames = frames_for_seconds(44, |second, quarter| {
            if !(10..34).contains(&second) {
                frame(0.04, 0.01, 0.01)
            } else {
                rhythmic_frame(0.40, quarter)
            }
        });
        let proposals = detect(
            &frames,
            44_000,
            BeatAlignment::default(),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(proposals
            .iter()
            .any(|proposal| proposal.start_ms == 0 && proposal.end_ms.abs_diff(10_000) < 2_000));
        assert!(proposals.iter().any(
            |proposal| proposal.start_ms.abs_diff(34_000) < 2_000 && proposal.end_ms == 44_000
        ));
    }

    #[test]
    fn gradual_rise_inside_a_structural_section_can_support_build_label() {
        let frames = frames_for_seconds(40, |second, quarter| {
            if second < 10 {
                rhythmic_frame(0.08, quarter)
            } else if second < 30 {
                rhythmic_frame(0.08 + (second - 10) as f32 * 0.016, quarter)
            } else {
                rhythmic_frame(0.45, quarter)
            }
        });
        let proposals = detect(
            &frames,
            40_000,
            BeatAlignment::default(),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(proposals
            .iter()
            .any(|proposal| proposal.kind == Some(PhraseSectionKind::Build)));
    }

    #[test]
    fn reduced_energy_between_stronger_passages_can_support_break_label() {
        let frames = frames_for_seconds(40, |second, quarter| {
            if (12..24).contains(&second) {
                rhythmic_frame(0.06, quarter)
            } else {
                rhythmic_frame(0.42, quarter)
            }
        });
        let proposals = detect(
            &frames,
            40_000,
            BeatAlignment::default(),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(proposals
            .iter()
            .any(|proposal| proposal.kind == Some(PhraseSectionKind::Break)));
    }

    #[test]
    fn stable_repeating_activity_can_support_a_groove_proposal() {
        let frames = frames_for_seconds(40, |_, quarter| rhythmic_frame(0.3, quarter));
        let proposals = detect(
            &frames,
            40_000,
            BeatAlignment::default(),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(proposals.len(), 1);
        assert_eq!(proposals[0].kind, Some(PhraseSectionKind::Groove));
        assert_eq!(proposals[0].start_ms, 0);
        assert_eq!(proposals[0].end_ms, 40_000);
        assert!(proposals[0].heuristic_score >= GROOVE_SIMILARITY);
        assert_eq!(proposals[0].confidence, PhraseConfidence::Strong);
        assert!(proposals[0].explanation.contains("similarity scored"));
        assert!(proposals[0].explanation.contains("(heuristic)"));
    }

    #[test]
    fn silence_and_ambiguous_flat_material_do_not_get_forced_labels() {
        let silence = frames_for_seconds(40, |_, _| PhraseFrame::default());
        assert!(detect(
            &silence,
            40_000,
            BeatAlignment::default(),
            &AtomicBool::new(false)
        )
        .unwrap()
        .is_empty());
        let ambiguous = frames_for_seconds(40, |second, quarter| {
            let seed = (second * 37 + quarter * 19) as f32;
            PhraseFrame {
                rms: 0.2,
                low: 0.3 + (seed * 0.31).sin().abs() * 0.1,
                mid: 0.3,
                high: 0.4,
                attack: (seed * 0.73).sin().abs() * 0.25,
                flux: (seed * 1.13).cos().abs() * 0.2,
            }
        });
        let proposals = detect(
            &ambiguous,
            40_000,
            BeatAlignment::default(),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(
            proposals.iter().all(|proposal| proposal.kind.is_none()),
            "{proposals:#?}"
        );
    }

    #[test]
    fn beat_phase_never_claims_bar_alignment() {
        let timing = BeatAlignment {
            interval_ms: Some(500.0),
            phase_ms: Some(0.0),
            ..BeatAlignment::default()
        };
        let boundary = align_boundary(7_950, timing);
        assert_eq!(boundary.position_ms, 8_000);
        assert_eq!(
            boundary.evidence.alignment,
            PhraseAlignment::EstimatedBeatPhase
        );
    }

    #[test]
    fn manual_anchor_can_align_a_boundary_to_a_four_beat_bar() {
        let timing = BeatAlignment {
            interval_ms: Some(500.0),
            manual_anchor_ms: Some(0),
            ..BeatAlignment::default()
        };
        let boundary = align_boundary(7_950, timing);
        assert_eq!(boundary.position_ms, 8_000);
        assert_eq!(
            boundary.evidence.alignment,
            PhraseAlignment::ManualBarAnchor
        );
    }

    #[test]
    fn estimated_downbeat_supports_bar_alignment_but_inaccurate_phase_does_not() {
        let downbeat = BeatAlignment {
            interval_ms: Some(500.0),
            estimated_downbeat_ms: Some(100.0),
            ..BeatAlignment::default()
        };
        let aligned = align_boundary(8_050, downbeat);
        assert_eq!(aligned.position_ms, 8_100);
        assert_eq!(
            aligned.evidence.alignment,
            PhraseAlignment::EstimatedDownbeat
        );
        let inaccurate = BeatAlignment {
            interval_ms: Some(500.0),
            phase_ms: Some(100.0),
            ..BeatAlignment::default()
        };
        assert_eq!(
            align_boundary(7_950, inaccurate).evidence.alignment,
            PhraseAlignment::ElapsedTime
        );
    }

    #[test]
    fn feature_collector_stays_within_its_fixed_capacity() {
        let mut collector = PhraseFeatureCollector::new();
        for _ in 0..(MAX_FEATURE_FRAMES + 500) * WINDOWS_PER_FEATURE_FRAME {
            collector.push(0.2, 0.1, 0.06, 0.04);
        }
        assert_eq!(collector.finish().len(), MAX_FEATURE_FRAMES);
    }

    #[test]
    fn cancellation_stops_transition_scoring() {
        let frames = vec![frame(0.2, 0.3, 0.2); 100];
        assert!(detect(
            &frames,
            100_000,
            BeatAlignment::default(),
            &AtomicBool::new(true)
        )
        .is_none());
    }
}
