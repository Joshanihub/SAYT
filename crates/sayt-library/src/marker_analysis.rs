//! Review-only cue and loop candidates from bounded PCM structure summaries.
//! Similarity and transition values are heuristics, not calibrated accuracy.

use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

use crate::{
    phrase_analysis::{BeatAlignment, PhraseFrame},
    PhraseAlignment, PhraseSectionKind, PreparationCuePoint, PreparationLoopRegion,
};

pub(crate) const VERSION: &str = "pcm-cue-loop-suggestions-v1";
const FRAME_MS: u64 = 250;
const MIN_TRANSITION_SCORE: f64 = 0.34;
const MIN_CUE_SPACING_MS: u64 = 6_000;
const SECTION_MATCH_RADIUS_MS: u64 = 1_500;
const MIN_LOOP_PERIOD_FRAMES: usize = 8;
const MAX_LOOP_PERIOD_FRAMES: usize = 64;
const LOOP_PERIOD_STEP_FRAMES: usize = 2;
const LOOP_START_STEP_FRAMES: usize = 4;
const MIN_LOOP_SIMILARITY: f64 = 0.78;
const MIN_LOOP_CORRELATION: f64 = 0.60;
const MIN_LOOP_RMS: f64 = 0.02;
const MIN_ACCENT_MEAN: f64 = 0.02;
const MIN_ACCENT_VARIANCE: f64 = 0.000_05;
const MIN_SPECTRAL_MOTION: f64 = 0.01;
const FEATURE_EPSILON: f64 = 0.000_01;
const MAX_ALIGNMENT_DRIFT_MS: f64 = 500.0;
const MAX_SUGGESTIONS_PER_TYPE: usize = 8;
const ENERGY_WEIGHT: f64 = 0.30;
const SPECTRAL_WEIGHT: f64 = 0.30;
const TRANSIENT_WEIGHT: f64 = 0.25;
const FLUX_WEIGHT: f64 = 0.15;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MarkerSuggestionType {
    Cue,
    Loop,
}

impl MarkerSuggestionType {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Cue => "cue",
            Self::Loop => "loop",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "cue" => Ok(Self::Cue),
            "loop" => Ok(Self::Loop),
            _ => Err("A saved cue/loop suggestion has an invalid type.".into()),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MarkerSuggestionStatus {
    Proposed,
    Conflict,
    Accepted,
    Rejected,
}

impl MarkerSuggestionStatus {
    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "proposed" => Ok(Self::Proposed),
            "conflict" => Ok(Self::Conflict),
            "accepted" => Ok(Self::Accepted),
            "rejected" => Ok(Self::Rejected),
            _ => Err("A saved cue/loop suggestion has an invalid review state.".into()),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MarkerConfidence {
    Low,
    Moderate,
    Strong,
}

impl MarkerConfidence {
    pub(crate) fn from_score(score: f64) -> Self {
        if score >= 0.65 {
            Self::Strong
        } else if score >= 0.45 {
            Self::Moderate
        } else {
            Self::Low
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Moderate => "moderate",
            Self::Strong => "strong",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MarkerEvidence {
    pub transition_score: Option<f64>,
    pub repetition_score: Option<f64>,
    pub transient_similarity: Option<f64>,
    pub spectral_similarity: Option<f64>,
    pub energy_similarity: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MarkerSuggestion {
    pub id: i64,
    pub candidate_key: String,
    pub suggestion_type: MarkerSuggestionType,
    pub suggested_name: String,
    pub suggested_position_ms: Option<u64>,
    pub suggested_start_ms: Option<u64>,
    pub suggested_end_ms: Option<u64>,
    pub name: String,
    pub position_ms: Option<u64>,
    pub start_ms: Option<u64>,
    pub end_ms: Option<u64>,
    pub duration_ms: Option<u64>,
    pub heuristic_score: f64,
    pub confidence: MarkerConfidence,
    pub evidence: MarkerEvidence,
    pub explanation: String,
    pub alignment: PhraseAlignment,
    pub source_section_id: Option<i64>,
    pub source_phrase_proposal_id: Option<i64>,
    pub source_section_kind: Option<PhraseSectionKind>,
    pub status: MarkerSuggestionStatus,
    pub review_message: Option<String>,
    pub accepted_marker_id: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkerAnalysisRecord {
    pub id: i64,
    pub source_sha256: String,
    pub algorithm_version: String,
    pub analyzed_at: i64,
    pub coverage_ms: u64,
    pub stale: bool,
    pub suggestions: Vec<MarkerSuggestion>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkerPreparation {
    pub analysis: Option<MarkerAnalysisRecord>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkerAcceptance {
    pub suggestion: MarkerSuggestion,
    pub cue_point: Option<PreparationCuePoint>,
    pub loop_region: Option<PreparationLoopRegion>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkerAnalysisProgress {
    pub track_id: String,
    pub state: String,
    pub processed_frames: u64,
    pub total_frames: Option<u64>,
    pub message: String,
}

#[derive(Clone, Debug)]
pub(crate) struct ReviewedSection {
    pub id: i64,
    pub kind: PhraseSectionKind,
    pub start_ms: u64,
    pub end_ms: u64,
    pub accepted_phrase_proposal_id: Option<i64>,
}

#[derive(Clone, Debug)]
pub(crate) struct DetectedSuggestion {
    pub suggestion_type: MarkerSuggestionType,
    pub name: String,
    pub position_ms: Option<u64>,
    pub start_ms: Option<u64>,
    pub end_ms: Option<u64>,
    pub score: f64,
    pub evidence: MarkerEvidence,
    pub explanation: String,
    pub alignment: PhraseAlignment,
    pub source_section_id: Option<i64>,
    pub source_phrase_proposal_id: Option<i64>,
    pub source_section_kind: Option<PhraseSectionKind>,
}

#[derive(Clone, Copy, Debug, Default)]
struct Changes {
    energy: f64,
    spectral: f64,
    transient: f64,
    flux: f64,
}

impl Changes {
    fn score(self) -> f64 {
        (self.energy * ENERGY_WEIGHT
            + self.spectral * SPECTRAL_WEIGHT
            + self.transient * TRANSIENT_WEIGHT
            + self.flux * FLUX_WEIGHT)
            .clamp(0.0, 1.0)
    }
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

fn average(sums: &[[f64; 6]], start: usize, end: usize) -> [f64; 6] {
    let length = end.saturating_sub(start).max(1) as f64;
    std::array::from_fn(|index| (sums[end][index] - sums[start][index]) / length)
}

fn changes(before: [f64; 6], after: [f64; 6]) -> Changes {
    Changes {
        energy: ((before[0] + FEATURE_EPSILON) / (after[0] + FEATURE_EPSILON))
            .ln()
            .abs()
            .min(1.5)
            / 1.5,
        spectral: ((before[1] - after[1]).abs()
            + (before[2] - after[2]).abs()
            + (before[3] - after[3]).abs())
            * 0.5,
        transient: (before[4] - after[4]).abs().min(0.35) / 0.35,
        flux: (before[5] - after[5]).abs().min(0.35) / 0.35,
    }
}

fn transition_scores(frames: &[PhraseFrame], flag: &AtomicBool) -> Option<Vec<f64>> {
    let sums = prefix(frames);
    let mut scores = vec![0.0; frames.len()];
    for (boundary, score) in scores
        .iter_mut()
        .enumerate()
        .take(frames.len().saturating_sub(8))
        .skip(8)
    {
        if boundary % 128 == 0 && cancelled(flag) {
            return None;
        }
        let mut total = Changes::default();
        let mut contexts = 0.0;
        for width in [8, 32] {
            if boundary >= width && boundary + width <= frames.len() {
                let sample = changes(
                    average(&sums, boundary - width, boundary),
                    average(&sums, boundary, boundary + width),
                );
                total.energy += sample.energy;
                total.spectral += sample.spectral;
                total.transient += sample.transient;
                total.flux += sample.flux;
                contexts += 1.0;
            }
        }
        if contexts > 0.0 {
            total.energy /= contexts;
            total.spectral /= contexts;
            total.transient /= contexts;
            total.flux /= contexts;
            *score = total.score();
        }
    }
    Some(scores)
}

fn smooth(scores: &[f64], index: usize) -> f64 {
    let start = index.saturating_sub(1);
    let end = (index + 2).min(scores.len());
    scores[start..end].iter().sum::<f64>() / (end - start) as f64
}

fn snap_position(position_ms: u64, timing: BeatAlignment) -> (u64, PhraseAlignment) {
    let attempt = |origin: f64, interval: f64, beats_per_bar: f64, alignment| {
        if !origin.is_finite() || !interval.is_finite() || interval <= 0.0 {
            return None;
        }
        let spacing = interval * beats_per_bar;
        let snapped = origin + ((position_ms as f64 - origin) / spacing).round() * spacing;
        let tolerance = (interval * 0.20).min(MAX_ALIGNMENT_DRIFT_MS);
        ((snapped - position_ms as f64).abs() <= tolerance && snapped >= 0.0)
            .then_some((snapped.round() as u64, alignment))
    };
    if let Some(interval) = timing.interval_ms {
        if let Some(anchor) = timing.manual_anchor_ms {
            if let Some(aligned) = attempt(
                anchor as f64,
                interval,
                4.0,
                PhraseAlignment::ManualBarAnchor,
            ) {
                return aligned;
            }
        }
        if let Some(downbeat) = timing.estimated_downbeat_ms {
            if let Some(aligned) =
                attempt(downbeat, interval, 4.0, PhraseAlignment::EstimatedDownbeat)
            {
                return aligned;
            }
        }
        if let Some(phase) = timing.phase_ms {
            if let Some(aligned) =
                attempt(phase, interval, 1.0, PhraseAlignment::EstimatedBeatPhase)
            {
                return aligned;
            }
        }
    }
    (position_ms, PhraseAlignment::ElapsedTime)
}

fn section_boundary(section: &ReviewedSection) -> u64 {
    if section.kind == PhraseSectionKind::Intro {
        section.end_ms
    } else {
        section.start_ms
    }
}

fn section_name(kind: PhraseSectionKind) -> &'static str {
    match kind {
        PhraseSectionKind::Intro => "Intro exit",
        PhraseSectionKind::Groove => "Groove entry",
        PhraseSectionKind::Build => "Build entry",
        PhraseSectionKind::Drop => "Drop entry",
        PhraseSectionKind::Break => "Break entry",
        PhraseSectionKind::Climax => "Climax entry",
        PhraseSectionKind::Extension => "Extension entry",
        PhraseSectionKind::Outro => "Outro entry",
    }
}

fn cue_candidates(
    frames: &[PhraseFrame],
    coverage_ms: u64,
    timing: BeatAlignment,
    reviewed_sections: &[ReviewedSection],
    existing_cues: &[u64],
    flag: &AtomicBool,
) -> Option<Vec<DetectedSuggestion>> {
    let raw = transition_scores(frames, flag)?;
    let mut ranked: Vec<(usize, f64)> = (8..frames.len().saturating_sub(8))
        .map(|index| (index, smooth(&raw, index)))
        .filter(|(index, score)| {
            *score >= MIN_TRANSITION_SCORE
                && *score >= smooth(&raw, index.saturating_sub(1))
                && *score > smooth(&raw, (*index + 1).min(raw.len() - 1))
        })
        .collect();
    ranked.sort_by(|left, right| {
        right
            .1
            .total_cmp(&left.1)
            .then_with(|| left.0.cmp(&right.0))
    });

    let mut candidates = Vec::new();
    for (index, score) in ranked {
        if cancelled(flag) {
            return None;
        }
        let elapsed_ms = (index as u64).saturating_mul(FRAME_MS);
        let (position_ms, alignment) = snap_position(elapsed_ms, timing);
        if position_ms >= coverage_ms
            || existing_cues
                .iter()
                .any(|saved| saved.abs_diff(position_ms) <= FRAME_MS)
            || candidates.iter().any(|candidate: &DetectedSuggestion| {
                candidate
                    .position_ms
                    .is_some_and(|saved| saved.abs_diff(position_ms) < MIN_CUE_SPACING_MS)
            })
        {
            continue;
        }
        let reviewed = reviewed_sections
            .iter()
            .filter_map(|section| {
                let distance = section_boundary(section).abs_diff(position_ms);
                (distance <= SECTION_MATCH_RADIUS_MS).then_some((section, distance))
            })
            .min_by_key(|(_, distance)| *distance)
            .map(|(section, _)| section);
        let (name, explanation, source_section_id, source_phrase_proposal_id, source_section_kind) =
            match reviewed {
                Some(section) => (
                    section_name(section.kind).to_string(),
                    format!(
                        "A reviewed {} section boundary coincides with a measured multiscale PCM change. Verify the transition by listening before use.",
                        section.kind.as_str()
                    ),
                    Some(section.id),
                    section.accepted_phrase_proposal_id,
                    Some(section.kind),
                ),
                None => (
                    "Audio transition".to_string(),
                    "A multiscale change in energy, spectral balance, transients, and flux marks a possible transition. Verify it by listening before use.".to_string(),
                    None,
                    None,
                    None,
                ),
            };
        candidates.push(DetectedSuggestion {
            suggestion_type: MarkerSuggestionType::Cue,
            name,
            position_ms: Some(position_ms),
            start_ms: None,
            end_ms: None,
            score,
            evidence: MarkerEvidence {
                transition_score: Some(score),
                repetition_score: None,
                transient_similarity: None,
                spectral_similarity: None,
                energy_similarity: None,
            },
            explanation,
            alignment,
            source_section_id,
            source_phrase_proposal_id,
            source_section_kind,
        });
        if candidates.len() == MAX_SUGGESTIONS_PER_TYPE {
            break;
        }
    }
    Some(candidates)
}

fn correlation(left: &[f64], right: &[f64]) -> f64 {
    if left.len() != right.len() || left.is_empty() {
        return 0.0;
    }
    let left_mean = left.iter().sum::<f64>() / left.len() as f64;
    let right_mean = right.iter().sum::<f64>() / right.len() as f64;
    let mut product = 0.0;
    let mut left_energy = 0.0;
    let mut right_energy = 0.0;
    for (left, right) in left.iter().zip(right) {
        let left = *left - left_mean;
        let right = *right - right_mean;
        product += left * right;
        left_energy += left * left;
        right_energy += right * right;
    }
    let denominator = (left_energy * right_energy).sqrt();
    if denominator > f64::EPSILON {
        (product / denominator).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn repeated_region(
    frames: &[PhraseFrame],
    start: usize,
    period: usize,
) -> Option<(f64, f64, f64, f64)> {
    let second_start = start.checked_add(period)?;
    let second_end = second_start.checked_add(period)?;
    let first = frames.get(start..second_start)?;
    let second = frames.get(second_start..second_end)?;
    let accents: Vec<f64> = first
        .iter()
        .map(|frame| f64::from(frame.attack) * 0.65 + f64::from(frame.flux) * 0.35)
        .collect();
    let repeated_accents: Vec<f64> = second
        .iter()
        .map(|frame| f64::from(frame.attack) * 0.65 + f64::from(frame.flux) * 0.35)
        .collect();
    let transient_similarity = correlation(&accents, &repeated_accents);
    let mut spectral_difference = 0.0;
    let mut energy_difference = 0.0;
    let mut transient_difference = 0.0;
    for (left, right) in first.iter().zip(second) {
        spectral_difference += (f64::from(left.low) - f64::from(right.low)).abs()
            + (f64::from(left.mid) - f64::from(right.mid)).abs()
            + (f64::from(left.high) - f64::from(right.high)).abs();
        energy_difference += ((f64::from(left.rms) + FEATURE_EPSILON)
            / (f64::from(right.rms) + FEATURE_EPSILON))
            .ln()
            .abs()
            .min(1.5)
            / 1.5;
        transient_difference += (f64::from(left.attack) - f64::from(right.attack)).abs()
            + (f64::from(left.flux) - f64::from(right.flux)).abs();
    }
    let count = period as f64;
    let spectral_similarity = (1.0 - spectral_difference / (count * 2.0)).clamp(0.0, 1.0);
    let energy_similarity = (1.0 - energy_difference / count).clamp(0.0, 1.0);
    let transient_similarity = (0.5 * transient_similarity
        + 0.5 * (1.0 - transient_difference / (count * 0.7)).clamp(0.0, 1.0))
    .clamp(0.0, 1.0);
    let score = (transient_similarity * 0.40
        + spectral_similarity * 0.25
        + energy_similarity * 0.20
        + correlation(&accents, &repeated_accents) * 0.15)
        .clamp(0.0, 1.0);
    let mean_rms = first.iter().map(|frame| f64::from(frame.rms)).sum::<f64>() / count;
    let mean_accent = accents.iter().sum::<f64>() / count;
    let accent_variance = accents
        .iter()
        .map(|value| (value - mean_accent).powi(2))
        .sum::<f64>()
        / count;
    let spectral_motion = first
        .windows(2)
        .map(|pair| {
            (f64::from(pair[0].low) - f64::from(pair[1].low)).abs()
                + (f64::from(pair[0].mid) - f64::from(pair[1].mid)).abs()
                + (f64::from(pair[0].high) - f64::from(pair[1].high)).abs()
        })
        .sum::<f64>()
        / count;
    let has_musical_activity = (mean_accent >= MIN_ACCENT_MEAN
        && accent_variance >= MIN_ACCENT_VARIANCE)
        || spectral_motion >= MIN_SPECTRAL_MOTION;
    (score >= MIN_LOOP_SIMILARITY
        && correlation(&accents, &repeated_accents) >= MIN_LOOP_CORRELATION
        && mean_rms >= MIN_LOOP_RMS
        && has_musical_activity)
        .then_some((
            score,
            transient_similarity,
            spectral_similarity,
            energy_similarity,
        ))
}

fn loop_candidates(
    frames: &[PhraseFrame],
    coverage_ms: u64,
    timing: BeatAlignment,
    existing_loops: &[(u64, u64)],
    flag: &AtomicBool,
) -> Option<Vec<DetectedSuggestion>> {
    let mut ranked = Vec::new();
    let mut iterations = 0usize;
    for period in (MIN_LOOP_PERIOD_FRAMES..=MAX_LOOP_PERIOD_FRAMES).step_by(LOOP_PERIOD_STEP_FRAMES)
    {
        if period.saturating_mul(2) > frames.len() {
            break;
        }
        for start in (0..=frames.len() - period * 2).step_by(LOOP_START_STEP_FRAMES) {
            iterations += 1;
            if iterations.is_multiple_of(256) && cancelled(flag) {
                return None;
            }
            if let Some((score, transient, spectral, energy)) =
                repeated_region(frames, start, period)
            {
                let raw_start = (start as u64).saturating_mul(FRAME_MS);
                let raw_end = ((start + period) as u64).saturating_mul(FRAME_MS);
                let (start_ms, start_alignment) = snap_position(raw_start, timing);
                let (end_ms, end_alignment) = snap_position(raw_end, timing);
                if start_ms >= end_ms || end_ms > coverage_ms {
                    continue;
                }
                let alignment = if start_alignment == end_alignment {
                    start_alignment
                } else {
                    PhraseAlignment::ElapsedTime
                };
                if existing_loops.iter().any(|(saved_start, saved_end)| {
                    saved_start.abs_diff(start_ms) <= FRAME_MS
                        && saved_end.abs_diff(end_ms) <= FRAME_MS
                }) {
                    continue;
                }
                ranked.push((
                    start, period, start_ms, end_ms, score, transient, spectral, energy, alignment,
                ));
            }
        }
    }
    ranked.sort_by(|left, right| {
        right
            .4
            .total_cmp(&left.4)
            .then_with(|| left.1.cmp(&right.1))
            .then_with(|| left.2.cmp(&right.2))
    });
    let mut candidates: Vec<DetectedSuggestion> = Vec::new();
    for (
        _start_frame,
        _period_frames,
        start_ms,
        end_ms,
        score,
        transient,
        spectral,
        energy,
        alignment,
    ) in ranked
    {
        if candidates.iter().any(|candidate| {
            candidate.start_ms.is_some_and(|start| {
                start < end_ms && candidate.end_ms.is_some_and(|end| end > start_ms)
            })
        }) {
            continue;
        }
        candidates.push(DetectedSuggestion {
            suggestion_type: MarkerSuggestionType::Loop,
            name: format!("Repeated region {}–{}", start_ms / 1_000, end_ms / 1_000),
            position_ms: None,
            start_ms: Some(start_ms),
            end_ms: Some(end_ms),
            score,
            evidence: MarkerEvidence {
                transition_score: None,
                repetition_score: Some(score),
                transient_similarity: Some(transient),
                spectral_similarity: Some(spectral),
                energy_similarity: Some(energy),
            },
            explanation: format!(
                "Two adjacent {:.2}-second PCM regions have matching transient, spectral, and energy patterns. This is a similarity heuristic; audition the boundary before use.",
                (end_ms - start_ms) as f64 / 1_000.0
            ),
            alignment,
            source_section_id: None,
            source_phrase_proposal_id: None,
            source_section_kind: None,
        });
        if candidates.len() == MAX_SUGGESTIONS_PER_TYPE {
            break;
        }
    }
    Some(candidates)
}

pub(crate) fn detect(
    frames: &[PhraseFrame],
    coverage_ms: u64,
    timing: BeatAlignment,
    reviewed_sections: &[ReviewedSection],
    existing_cues: &[u64],
    existing_loops: &[(u64, u64)],
    flag: &AtomicBool,
) -> Option<Vec<DetectedSuggestion>> {
    if cancelled(flag) {
        return None;
    }
    let mut cues = cue_candidates(
        frames,
        coverage_ms,
        timing,
        reviewed_sections,
        existing_cues,
        flag,
    )?;
    let loops = loop_candidates(frames, coverage_ms, timing, existing_loops, flag)?;
    cues.extend(loops);
    Some(cues)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn click_pattern(cycles: usize, period: usize) -> Vec<PhraseFrame> {
        (0..cycles * period)
            .map(|index| {
                let offset = index % period;
                let accent = if offset == 0 || offset == period / 2 {
                    0.9
                } else {
                    0.05
                };
                let band = if offset < period / 2 { 0.75 } else { 0.2 };
                PhraseFrame {
                    rms: if offset.is_multiple_of(4) { 0.65 } else { 0.25 },
                    low: band,
                    mid: 0.2,
                    high: 1.0 - band - 0.2,
                    attack: accent,
                    flux: if offset == 0 || offset == period / 2 {
                        0.8
                    } else {
                        0.04
                    },
                }
            })
            .collect()
    }

    #[test]
    fn repeated_pcm_pattern_produces_a_loop_candidate() {
        let frames = click_pattern(5, 16);
        let candidates = detect(
            &frames,
            frames.len() as u64 * FRAME_MS,
            BeatAlignment::default(),
            &[],
            &[],
            &[],
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(candidates
            .iter()
            .any(|candidate| candidate.suggestion_type == MarkerSuggestionType::Loop));
    }

    #[test]
    fn silence_and_static_similarity_do_not_produce_loop_candidates() {
        let silence = vec![PhraseFrame::default(); 128];
        let static_tone = vec![
            PhraseFrame {
                rms: 0.4,
                low: 0.2,
                mid: 0.5,
                high: 0.3,
                attack: 0.0,
                flux: 0.0
            };
            128
        ];
        for frames in [silence, static_tone] {
            let candidates = detect(
                &frames,
                frames.len() as u64 * FRAME_MS,
                BeatAlignment::default(),
                &[],
                &[],
                &[],
                &AtomicBool::new(false),
            )
            .unwrap();
            assert!(candidates
                .iter()
                .all(|candidate| candidate.suggestion_type != MarkerSuggestionType::Loop));
        }
    }

    #[test]
    fn weak_transitions_and_silence_do_not_produce_cues() {
        let silence = vec![PhraseFrame::default(); 256];
        let weak_transition = (0..256)
            .map(|index| PhraseFrame {
                rms: if index < 128 { 0.30 } else { 0.31 },
                low: 0.4,
                mid: 0.35,
                high: 0.25,
                attack: 0.05,
                flux: 0.05,
            })
            .collect::<Vec<_>>();
        for frames in [silence, weak_transition] {
            let candidates = cue_candidates(
                &frames,
                frames.len() as u64 * FRAME_MS,
                BeatAlignment::default(),
                &[],
                &[],
                &AtomicBool::new(false),
            )
            .unwrap();
            assert!(candidates.is_empty());
        }
    }

    #[test]
    fn isolated_sparse_transients_do_not_create_transition_or_loop_suggestions() {
        let frames = (0..256)
            .map(|index| {
                if [43, 147, 231].contains(&index) {
                    PhraseFrame {
                        rms: 0.12,
                        low: 0.2,
                        mid: 0.3,
                        high: 0.5,
                        attack: 0.7,
                        flux: 0.6,
                    }
                } else {
                    PhraseFrame {
                        rms: 0.04,
                        low: 0.2,
                        mid: 0.3,
                        high: 0.5,
                        attack: 0.0,
                        flux: 0.0,
                    }
                }
            })
            .collect::<Vec<_>>();
        let coverage_ms = frames.len() as u64 * FRAME_MS;
        assert!(cue_candidates(
            &frames,
            coverage_ms,
            BeatAlignment::default(),
            &[],
            &[],
            &AtomicBool::new(false),
        )
        .unwrap()
        .is_empty());
        assert!(loop_candidates(
            &frames,
            coverage_ms,
            BeatAlignment::default(),
            &[],
            &AtomicBool::new(false),
        )
        .unwrap()
        .is_empty());
    }

    #[test]
    fn cue_suggestions_suppress_existing_positions_and_label_timing_evidence() {
        let mut frames = vec![
            PhraseFrame {
                rms: 0.08,
                low: 0.7,
                mid: 0.2,
                high: 0.1,
                attack: 0.02,
                flux: 0.03,
            };
            128
        ];
        frames.extend((0..128).map(|index| PhraseFrame {
            rms: if index % 8 == 0 { 0.8 } else { 0.5 },
            low: 0.15,
            mid: 0.35,
            high: 0.5,
            attack: if index % 8 == 0 { 0.7 } else { 0.05 },
            flux: if index % 8 == 0 { 0.6 } else { 0.04 },
        }));
        let raw_cue = cue_candidates(
            &frames,
            64_000,
            BeatAlignment::default(),
            &[],
            &[],
            &AtomicBool::new(false),
        )
        .unwrap()
        .into_iter()
        .next()
        .expect("PCM transition should be measurable");
        let aligned_timing = BeatAlignment {
            interval_ms: Some(500.0),
            phase_ms: None,
            estimated_downbeat_ms: None,
            manual_anchor_ms: raw_cue.position_ms,
        };
        let detected = cue_candidates(
            &frames,
            64_000,
            aligned_timing,
            &[],
            &[],
            &AtomicBool::new(false),
        )
        .unwrap();
        let cue = detected
            .iter()
            .find(|candidate| candidate.position_ms == raw_cue.position_ms)
            .expect("aligned transition should be retained");
        assert_eq!(cue.alignment, PhraseAlignment::ManualBarAnchor);
        assert!(cue.evidence.transition_score.unwrap() >= MIN_TRANSITION_SCORE);
        let existing = cue_candidates(
            &frames,
            64_000,
            aligned_timing,
            &[],
            &[cue.position_ms.unwrap()],
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(existing.iter().all(|candidate| {
            candidate
                .position_ms
                .unwrap()
                .abs_diff(cue.position_ms.unwrap())
                > FRAME_MS
        }));

        for (timing, expected) in [
            (
                BeatAlignment {
                    interval_ms: Some(500.0),
                    phase_ms: Some(cue.position_ms.unwrap() as f64),
                    estimated_downbeat_ms: None,
                    manual_anchor_ms: None,
                },
                PhraseAlignment::EstimatedBeatPhase,
            ),
            (
                BeatAlignment {
                    interval_ms: Some(500.0),
                    phase_ms: Some(cue.position_ms.unwrap() as f64),
                    estimated_downbeat_ms: cue.position_ms.map(|position| position as f64),
                    manual_anchor_ms: None,
                },
                PhraseAlignment::EstimatedDownbeat,
            ),
            (BeatAlignment::default(), PhraseAlignment::ElapsedTime),
        ] {
            let aligned =
                cue_candidates(&frames, 64_000, timing, &[], &[], &AtomicBool::new(false)).unwrap();
            assert_eq!(aligned.first().unwrap().alignment, expected);
        }
    }

    #[test]
    fn similar_average_but_different_adjacent_patterns_do_not_recommend_a_loop() {
        let frames = (0..512)
            .map(|index| {
                let mut seed = (index as u32)
                    .wrapping_mul(1_664_525)
                    .wrapping_add(1_013_904_223);
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let value = (seed & 0xffff) as f32 / 65_535.0;
                PhraseFrame {
                    rms: 0.08 + value * 0.62,
                    low: value,
                    mid: ((seed >> 5) & 0xff) as f32 / 255.0,
                    high: ((seed >> 13) & 0xff) as f32 / 255.0,
                    attack: ((seed >> 21) & 0x7f) as f32 / 127.0,
                    flux: ((seed >> 9) & 0x7f) as f32 / 127.0,
                }
            })
            .collect::<Vec<_>>();
        let average_rms = |segment: &[PhraseFrame]| {
            segment
                .iter()
                .map(|frame| f64::from(frame.rms))
                .sum::<f64>()
                / segment.len() as f64
        };
        assert!((average_rms(&frames[..256]) - average_rms(&frames[256..])).abs() < 0.1);
        let candidates = loop_candidates(
            &frames,
            frames.len() as u64 * FRAME_MS,
            BeatAlignment::default(),
            &[],
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(candidates.is_empty());
    }

    #[test]
    fn loop_candidates_report_supported_alignment_and_derived_duration() {
        let frames = click_pattern(5, 16);
        let aligned = loop_candidates(
            &frames,
            frames.len() as u64 * FRAME_MS,
            BeatAlignment {
                interval_ms: Some(500.0),
                phase_ms: Some(0.0),
                estimated_downbeat_ms: None,
                manual_anchor_ms: Some(0),
            },
            &[],
            &AtomicBool::new(false),
        )
        .unwrap();
        let loop_candidate = aligned.first().unwrap();
        assert_eq!(loop_candidate.alignment, PhraseAlignment::ManualBarAnchor);
        assert!((2_000..=16_000)
            .contains(&(loop_candidate.end_ms.unwrap() - loop_candidate.start_ms.unwrap())));
        let phase_only = loop_candidates(
            &frames,
            frames.len() as u64 * FRAME_MS,
            BeatAlignment {
                interval_ms: Some(500.0),
                phase_ms: Some(0.0),
                estimated_downbeat_ms: None,
                manual_anchor_ms: None,
            },
            &[],
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(
            phase_only.first().unwrap().alignment,
            PhraseAlignment::EstimatedBeatPhase
        );
        let existing_range = (
            loop_candidate.start_ms.unwrap(),
            loop_candidate.end_ms.unwrap(),
        );
        let after_duplicate_filter = loop_candidates(
            &frames,
            frames.len() as u64 * FRAME_MS,
            BeatAlignment::default(),
            &[existing_range],
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(!after_duplicate_filter.iter().any(|candidate| {
            candidate.start_ms == Some(existing_range.0)
                && candidate.end_ms == Some(existing_range.1)
        }));
    }

    #[test]
    fn measured_transition_can_use_a_reviewed_section_without_trusting_its_label_alone() {
        let mut frames = vec![
            PhraseFrame {
                rms: 0.08,
                low: 0.7,
                mid: 0.2,
                high: 0.1,
                attack: 0.02,
                flux: 0.03
            };
            128
        ];
        frames.extend((0..128).map(|index| PhraseFrame {
            rms: if index % 8 == 0 { 0.8 } else { 0.5 },
            low: 0.15,
            mid: 0.35,
            high: 0.5,
            attack: if index % 8 == 0 { 0.7 } else { 0.05 },
            flux: if index % 8 == 0 { 0.6 } else { 0.04 },
        }));
        for (reviewed, expected_name) in [
            (
                ReviewedSection {
                    id: 17,
                    kind: PhraseSectionKind::Intro,
                    start_ms: 0,
                    end_ms: 32_000,
                    accepted_phrase_proposal_id: None,
                },
                "Intro exit",
            ),
            (
                ReviewedSection {
                    id: 18,
                    kind: PhraseSectionKind::Drop,
                    start_ms: 32_000,
                    end_ms: 48_000,
                    accepted_phrase_proposal_id: Some(22),
                },
                "Drop entry",
            ),
            (
                ReviewedSection {
                    id: 19,
                    kind: PhraseSectionKind::Break,
                    start_ms: 32_000,
                    end_ms: 48_000,
                    accepted_phrase_proposal_id: None,
                },
                "Break entry",
            ),
        ] {
            let candidates = cue_candidates(
                &frames,
                64_000,
                BeatAlignment::default(),
                std::slice::from_ref(&reviewed),
                &[],
                &AtomicBool::new(false),
            )
            .unwrap();
            let candidate = candidates
                .iter()
                .find(|candidate| candidate.name == expected_name)
                .unwrap();
            assert_eq!(candidate.source_section_id, Some(reviewed.id));
            assert_eq!(
                candidate.source_phrase_proposal_id,
                reviewed.accepted_phrase_proposal_id
            );
        }
    }

    #[test]
    fn cancellation_returns_no_partial_marker_suggestions() {
        let frames = click_pattern(5, 16);
        assert!(detect(
            &frames,
            frames.len() as u64 * FRAME_MS,
            BeatAlignment::default(),
            &[],
            &[],
            &[],
            &AtomicBool::new(true)
        )
        .is_none());
    }
}
