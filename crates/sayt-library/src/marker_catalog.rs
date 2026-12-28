//! Versioned persistence and explicit review for automatic preparation markers.

use std::sync::atomic::{AtomicBool, Ordering};

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

use crate::{
    bpm_analysis, hash_file_cancellable,
    marker_analysis::{
        self, DetectedSuggestion, MarkerAcceptance, MarkerAnalysisProgress, MarkerAnalysisRecord,
        MarkerConfidence, MarkerEvidence, MarkerPreparation, MarkerSuggestion,
        MarkerSuggestionStatus, MarkerSuggestionType, ReviewedSection,
    },
    phrase_analysis::BeatAlignment,
    unix_time_millis, LibraryCatalog, PhraseAlignment, PhraseSectionKind, PreparationCuePoint,
    PreparationLoopRegion,
};

const MAX_MARKER_ANALYSIS_HISTORY_PER_TRACK: i64 = 8;

#[derive(Clone)]
struct PreviousSuggestionReview {
    name: String,
    position_ms: Option<i64>,
    start_ms: Option<i64>,
    end_ms: Option<i64>,
    status: String,
    review_message: Option<String>,
    accepted_marker_id: Option<i64>,
}

struct RawSuggestion {
    id: i64,
    candidate_key: String,
    suggestion_type: String,
    suggested_name: String,
    suggested_position_ms: Option<i64>,
    suggested_start_ms: Option<i64>,
    suggested_end_ms: Option<i64>,
    name: String,
    position_ms: Option<i64>,
    start_ms: Option<i64>,
    end_ms: Option<i64>,
    heuristic_score: f64,
    confidence: String,
    evidence_json: String,
    explanation: String,
    alignment: String,
    source_section_id: Option<i64>,
    source_phrase_proposal_id: Option<i64>,
    source_section_kind: Option<String>,
    status: String,
    review_message: Option<String>,
    accepted_marker_id: Option<i64>,
}

fn to_milliseconds(value: Option<i64>) -> Result<Option<u64>, String> {
    value
        .map(|value| {
            u64::try_from(value)
                .map_err(|_| "A saved cue/loop suggestion has an invalid time.".to_string())
        })
        .transpose()
}

fn parse_confidence(value: &str) -> Result<MarkerConfidence, String> {
    match value {
        "low" => Ok(MarkerConfidence::Low),
        "moderate" => Ok(MarkerConfidence::Moderate),
        "strong" => Ok(MarkerConfidence::Strong),
        _ => Err("A saved cue/loop suggestion has an invalid confidence value.".into()),
    }
}

fn parse_alignment(value: &str) -> Result<PhraseAlignment, String> {
    serde_json::from_str(&format!("\"{value}\""))
        .map_err(|_| "A saved cue/loop suggestion has an invalid alignment.".into())
}

fn read_suggestion(
    connection: &Connection,
    suggestion_id: i64,
) -> Result<MarkerSuggestion, String> {
    let raw = connection
        .query_row(
            "SELECT id, candidate_key, suggestion_type, suggested_name,
                    suggested_position_ms, suggested_start_ms, suggested_end_ms,
                    name, position_ms, start_ms, end_ms, heuristic_score,
                    confidence, evidence_json, explanation, alignment,
                    source_section_id, source_phrase_proposal_id, source_section_kind,
                    review_status, review_message, accepted_marker_id
             FROM automatic_marker_suggestions WHERE id = ?1",
            [suggestion_id],
            |row| {
                Ok(RawSuggestion {
                    id: row.get(0)?,
                    candidate_key: row.get(1)?,
                    suggestion_type: row.get(2)?,
                    suggested_name: row.get(3)?,
                    suggested_position_ms: row.get(4)?,
                    suggested_start_ms: row.get(5)?,
                    suggested_end_ms: row.get(6)?,
                    name: row.get(7)?,
                    position_ms: row.get(8)?,
                    start_ms: row.get(9)?,
                    end_ms: row.get(10)?,
                    heuristic_score: row.get(11)?,
                    confidence: row.get(12)?,
                    evidence_json: row.get(13)?,
                    explanation: row.get(14)?,
                    alignment: row.get(15)?,
                    source_section_id: row.get(16)?,
                    source_phrase_proposal_id: row.get(17)?,
                    source_section_kind: row.get(18)?,
                    status: row.get(19)?,
                    review_message: row.get(20)?,
                    accepted_marker_id: row.get(21)?,
                })
            },
        )
        .map_err(|error| format!("Could not read the cue/loop suggestion: {error}"))?;
    let suggestion_type = MarkerSuggestionType::parse(&raw.suggestion_type)?;
    let suggested_position_ms = to_milliseconds(raw.suggested_position_ms)?;
    let suggested_start_ms = to_milliseconds(raw.suggested_start_ms)?;
    let suggested_end_ms = to_milliseconds(raw.suggested_end_ms)?;
    let position_ms = to_milliseconds(raw.position_ms)?;
    let start_ms = to_milliseconds(raw.start_ms)?;
    let end_ms = to_milliseconds(raw.end_ms)?;
    let duration_ms = match suggestion_type {
        MarkerSuggestionType::Cue => None,
        MarkerSuggestionType::Loop => Some(
            end_ms
                .zip(start_ms)
                .and_then(|(end, start)| end.checked_sub(start))
                .ok_or_else(|| "A saved cue/loop suggestion has invalid duration.".to_string())?,
        ),
    };
    let valid_shape = match suggestion_type {
        MarkerSuggestionType::Cue => {
            suggested_position_ms.is_some()
                && suggested_start_ms.is_none()
                && suggested_end_ms.is_none()
                && position_ms.is_some()
                && start_ms.is_none()
                && end_ms.is_none()
        }
        MarkerSuggestionType::Loop => {
            suggested_position_ms.is_none()
                && suggested_start_ms.is_some()
                && suggested_end_ms.is_some()
                && suggested_start_ms < suggested_end_ms
                && position_ms.is_none()
                && start_ms.is_some()
                && end_ms.is_some()
                && start_ms < end_ms
        }
    };
    if !valid_shape || !(0.0..=1.0).contains(&raw.heuristic_score) {
        return Err("A saved cue/loop suggestion contains invalid marker data.".into());
    }
    let evidence: MarkerEvidence = serde_json::from_str(&raw.evidence_json)
        .map_err(|_| "Saved cue/loop evidence is invalid. Analyze the track again.".to_string())?;
    let source_section_kind = raw
        .source_section_kind
        .as_deref()
        .map(PhraseSectionKind::parse)
        .transpose()?;
    Ok(MarkerSuggestion {
        id: raw.id,
        candidate_key: raw.candidate_key,
        suggestion_type,
        suggested_name: raw.suggested_name,
        suggested_position_ms,
        suggested_start_ms,
        suggested_end_ms,
        name: raw.name,
        position_ms,
        start_ms,
        end_ms,
        duration_ms,
        heuristic_score: raw.heuristic_score,
        confidence: parse_confidence(&raw.confidence)?,
        evidence,
        explanation: raw.explanation,
        alignment: parse_alignment(&raw.alignment)?,
        source_section_id: raw.source_section_id,
        source_phrase_proposal_id: raw.source_phrase_proposal_id,
        source_section_kind,
        status: MarkerSuggestionStatus::parse(&raw.status)?,
        review_message: raw.review_message,
        accepted_marker_id: raw.accepted_marker_id,
    })
}

fn read_suggestions(
    connection: &Connection,
    analysis_id: i64,
) -> Result<Vec<MarkerSuggestion>, String> {
    let mut statement = connection
        .prepare(
            "SELECT id FROM automatic_marker_suggestions WHERE analysis_id = ?1
             ORDER BY CASE suggestion_type WHEN 'cue' THEN 0 ELSE 1 END,
                      COALESCE(position_ms, start_ms), id",
        )
        .map_err(|error| format!("Could not prepare the cue/loop suggestion list: {error}"))?;
    let ids = statement
        .query_map([analysis_id], |row| row.get::<_, i64>(0))
        .map_err(|error| format!("Could not read the cue/loop suggestion list: {error}"))?;
    let ids = ids
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not read a cue/loop suggestion ID: {error}"))?;
    ids.into_iter()
        .map(|id| read_suggestion(connection, id))
        .collect()
}

fn current_digest(track_id: &str, source_sha256: &str) -> bool {
    track_id.strip_prefix("sha256:") == Some(source_sha256)
}

fn candidate_key(candidate: &DetectedSuggestion) -> String {
    format!(
        "{}:{}:{}:{}:{}",
        candidate.suggestion_type.as_str(),
        candidate
            .position_ms
            .map_or_else(|| "-".into(), |value| value.to_string()),
        candidate
            .start_ms
            .map_or_else(|| "-".into(), |value| value.to_string()),
        candidate
            .end_ms
            .map_or_else(|| "-".into(), |value| value.to_string()),
        candidate
            .source_section_id
            .map_or_else(|| "-".into(), |value| value.to_string()),
    )
}

fn previous_reviews(
    connection: &Connection,
    track_id: &str,
    source_sha256: &str,
) -> Result<std::collections::HashMap<String, PreviousSuggestionReview>, String> {
    let previous_analysis = connection
        .query_row(
            "SELECT id FROM track_marker_analyses
             WHERE track_id = ?1 AND source_sha256 = ?2 AND algorithm_version = ?3
             ORDER BY id DESC LIMIT 1",
            params![track_id, source_sha256, marker_analysis::VERSION],
            |row| row.get::<_, i64>(0),
        )
        .optional()
        .map_err(|error| format!("Could not find prior cue/loop review state: {error}"))?;
    let Some(previous_analysis) = previous_analysis else {
        return Ok(std::collections::HashMap::new());
    };
    let mut statement = connection
        .prepare(
            "SELECT candidate_key, name, position_ms, start_ms, end_ms,
                    review_status, review_message, accepted_marker_id
             FROM automatic_marker_suggestions WHERE analysis_id = ?1",
        )
        .map_err(|error| format!("Could not prepare prior cue/loop reviews: {error}"))?;
    let rows = statement
        .query_map([previous_analysis], |row| {
            Ok((
                row.get::<_, String>(0)?,
                PreviousSuggestionReview {
                    name: row.get(1)?,
                    position_ms: row.get(2)?,
                    start_ms: row.get(3)?,
                    end_ms: row.get(4)?,
                    status: row.get(5)?,
                    review_message: row.get(6)?,
                    accepted_marker_id: row.get(7)?,
                },
            ))
        })
        .map_err(|error| format!("Could not read prior cue/loop reviews: {error}"))?;
    let mut reviews = std::collections::HashMap::new();
    for row in rows {
        let (key, review) =
            row.map_err(|error| format!("Could not read a prior cue/loop review: {error}"))?;
        reviews.insert(key, review);
    }
    Ok(reviews)
}

fn reviewed_sections(
    catalog: &LibraryCatalog,
    track_id: &str,
) -> Result<Vec<ReviewedSection>, String> {
    let sections = catalog.phrase_sections(track_id)?;
    let connection = catalog.connection()?;
    let mut accepted = std::collections::HashMap::new();
    let mut statement = connection
        .prepare(
            "SELECT proposal.accepted_section_id, proposal.id
             FROM automatic_phrase_proposals proposal
             JOIN track_phrase_analyses analysis ON analysis.id = proposal.analysis_id
             WHERE analysis.track_id = ?1 AND proposal.review_status = 'accepted'
               AND proposal.accepted_section_id IS NOT NULL",
        )
        .map_err(|error| format!("Could not prepare reviewed phrase references: {error}"))?;
    let rows = statement
        .query_map([track_id], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?))
        })
        .map_err(|error| format!("Could not read reviewed phrase references: {error}"))?;
    for row in rows {
        let (section_id, proposal_id) =
            row.map_err(|error| format!("Could not read a reviewed phrase reference: {error}"))?;
        accepted.insert(section_id, proposal_id);
    }
    Ok(sections
        .into_iter()
        .map(|section| ReviewedSection {
            id: section.id,
            kind: section.kind,
            start_ms: section.start_ms,
            end_ms: section.end_ms,
            accepted_phrase_proposal_id: accepted.get(&section.id).copied(),
        })
        .collect())
}

fn timing_for_analysis(
    catalog: &LibraryCatalog,
    track_id: &str,
    analysis: &bpm_analysis::AudioAnalysisResult,
) -> Result<BeatAlignment, String> {
    let manual_anchor_ms = catalog.beatgrid_anchor_ms(track_id)?;
    let manual_interval_ms = catalog
        .playback_bpm(track_id)?
        .filter(|bpm| bpm.is_finite() && *bpm > 0.0)
        .map(|bpm| 60_000.0 / bpm);
    if manual_anchor_ms.is_some() && manual_interval_ms.is_some() {
        return Ok(BeatAlignment {
            interval_ms: manual_interval_ms,
            phase_ms: None,
            estimated_downbeat_ms: None,
            manual_anchor_ms,
        });
    }
    Ok(analysis
        .beatgrid
        .as_ref()
        .filter(|grid| grid.status == crate::GridStatus::Candidate)
        .map(|grid| BeatAlignment {
            interval_ms: grid.interval_ms,
            phase_ms: grid.phase_ms,
            estimated_downbeat_ms: grid.downbeat_ms,
            manual_anchor_ms: None,
        })
        .unwrap_or_default())
}

impl LibraryCatalog {
    pub fn marker_preparation(&self, track_id: &str) -> Result<MarkerPreparation, String> {
        let connection = self.connection()?;
        let saved = connection
            .query_row(
                "SELECT id, source_sha256, algorithm_version, coverage_ms, analyzed_at
                 FROM track_marker_analyses WHERE track_id = ?1 ORDER BY id DESC LIMIT 1",
                [track_id],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, i64>(3)?,
                        row.get::<_, i64>(4)?,
                    ))
                },
            )
            .optional()
            .map_err(|error| format!("Could not read cue/loop analysis: {error}"))?;
        let Some((id, source_sha256, algorithm_version, coverage_ms, analyzed_at)) = saved else {
            return Ok(MarkerPreparation { analysis: None });
        };
        let current = algorithm_version == marker_analysis::VERSION
            && current_digest(track_id, &source_sha256)
            && self
                .resolve_track_path(track_id)
                .ok()
                .and_then(|path| {
                    hash_file_cancellable(&path, &AtomicBool::new(false))
                        .ok()
                        .flatten()
                })
                .as_deref()
                == Some(source_sha256.as_str());
        let coverage_ms = u64::try_from(coverage_ms)
            .map_err(|_| "Saved cue/loop analysis has invalid coverage.".to_string())?;
        Ok(MarkerPreparation {
            analysis: Some(MarkerAnalysisRecord {
                id,
                source_sha256,
                algorithm_version,
                analyzed_at,
                coverage_ms,
                stale: !current,
                suggestions: read_suggestions(&connection, id)?,
            }),
        })
    }

    pub fn analyze_markers(
        &self,
        track_id: &str,
        cancellation: &AtomicBool,
        mut report: impl FnMut(MarkerAnalysisProgress),
    ) -> Result<Option<MarkerAnalysisRecord>, String> {
        let path = self.resolve_track_path(track_id)?;
        let expected = track_id
            .strip_prefix("sha256:")
            .ok_or("Re-scan this track before suggesting cue and loop markers.")?;
        let mut report_state = |state: &str, processed_frames, total_frames, message: &str| {
            report(MarkerAnalysisProgress {
                track_id: track_id.to_string(),
                state: state.into(),
                processed_frames,
                total_frames,
                message: message.into(),
            });
        };
        report_state("preparing", 0, None, "Checking the selected library file");
        let Some(before) = hash_file_cancellable(&path, cancellation)? else {
            report_state(
                "cancelled",
                0,
                None,
                "Cue and loop analysis cancelled; no partial suggestions were saved.",
            );
            return Ok(None);
        };
        if before != expected {
            return Err("The file changed since import. Re-scan its folder before suggesting cue and loop markers.".into());
        }
        let attempt = bpm_analysis::analyze_wav_with_features(
            &path,
            cancellation,
            |processed, total| {
                report_state(
                    "analyzing",
                    processed,
                    total,
                    "Analyzing PCM transitions and repetition",
                );
            },
            true,
            false,
            true,
        )?;
        let bpm_analysis::AnalysisAttempt::Complete(analysis) = attempt else {
            report_state(
                "cancelled",
                0,
                None,
                "Cue and loop analysis cancelled; no partial suggestions were saved.",
            );
            return Ok(None);
        };
        let Some(after) = hash_file_cancellable(&path, cancellation)? else {
            report_state(
                "cancelled",
                0,
                None,
                "Cue and loop analysis cancelled; no partial suggestions were saved.",
            );
            return Ok(None);
        };
        if after != expected {
            return Err(
                "The file changed during cue and loop analysis. Re-scan its folder.".into(),
            );
        }
        let timing = timing_for_analysis(self, track_id, &analysis)?;
        let sections = reviewed_sections(self, track_id)?;
        let existing_cues = self
            .preparation_cue_points(track_id)?
            .into_iter()
            .map(|cue| cue.position_ms)
            .collect::<Vec<_>>();
        let existing_loops = self
            .preparation_loop_regions(track_id)?
            .into_iter()
            .map(|region| (region.start_ms, region.end_ms))
            .collect::<Vec<_>>();
        let frames = analysis
            .phrase_frames
            .ok_or("The shared PCM pass did not return structural features.")?;
        let Some(detected) = marker_analysis::detect(
            &frames,
            analysis.coverage_ms,
            timing,
            &sections,
            &existing_cues,
            &existing_loops,
            cancellation,
        ) else {
            report_state(
                "cancelled",
                0,
                None,
                "Cue and loop analysis cancelled; no partial suggestions were saved.",
            );
            return Ok(None);
        };
        if cancellation.load(Ordering::Acquire) {
            report_state(
                "cancelled",
                0,
                None,
                "Cue and loop analysis cancelled; no partial suggestions were saved.",
            );
            return Ok(None);
        }

        let coverage_ms = i64::try_from(analysis.coverage_ms)
            .map_err(|_| "Cue/loop analysis coverage is too large to save.".to_string())?;
        let analyzed_at = unix_time_millis();
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| format!("Could not begin saving cue/loop suggestions: {error}"))?;
        let previous = previous_reviews(&transaction, track_id, expected)?;
        transaction
            .execute(
                "INSERT INTO track_marker_analyses(
                    track_id, source_sha256, algorithm_version, coverage_ms, analyzed_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    track_id,
                    expected,
                    marker_analysis::VERSION,
                    coverage_ms,
                    analyzed_at
                ],
            )
            .map_err(|error| format!("Could not save cue/loop analysis identity: {error}"))?;
        let analysis_id = transaction.last_insert_rowid();
        let mut suggestion_ids = Vec::with_capacity(detected.len());
        for candidate in detected {
            if cancellation.load(Ordering::Acquire) {
                report_state(
                    "cancelled",
                    0,
                    None,
                    "Cue and loop analysis cancelled; no partial suggestions were saved.",
                );
                return Ok(None);
            }
            let key = candidate_key(&candidate);
            let prior = previous.get(&key);
            let name = prior.map_or_else(|| candidate.name.clone(), |review| review.name.clone());
            let position_ms = prior
                .and_then(|review| review.position_ms)
                .or_else(|| candidate.position_ms.map(|value| value as i64));
            let start_ms = prior
                .and_then(|review| review.start_ms)
                .or_else(|| candidate.start_ms.map(|value| value as i64));
            let end_ms = prior
                .and_then(|review| review.end_ms)
                .or_else(|| candidate.end_ms.map(|value| value as i64));
            let status = prior.map_or("proposed", |review| review.status.as_str());
            let review_message = prior.and_then(|review| review.review_message.as_deref());
            let accepted_marker_id = prior.and_then(|review| review.accepted_marker_id);
            let evidence_json = serde_json::to_string(&candidate.evidence)
                .map_err(|error| format!("Could not encode cue/loop evidence: {error}"))?;
            let confidence = MarkerConfidence::from_score(candidate.score).as_str();
            let alignment = match candidate.alignment {
                PhraseAlignment::ManualBarAnchor => "manual_bar_anchor",
                PhraseAlignment::EstimatedDownbeat => "estimated_downbeat",
                PhraseAlignment::EstimatedBeatPhase => "estimated_beat_phase",
                PhraseAlignment::ElapsedTime => "elapsed_time",
                PhraseAlignment::TrackEdge => "track_edge",
            };
            let source_kind = candidate.source_section_kind.map(PhraseSectionKind::as_str);
            transaction
                .execute(
                    "INSERT INTO automatic_marker_suggestions(
                        analysis_id, candidate_key, suggestion_type,
                        suggested_name, suggested_position_ms, suggested_start_ms,
                        suggested_end_ms, name, position_ms, start_ms, end_ms,
                        heuristic_score, confidence, evidence_json, explanation,
                        alignment, source_section_id, source_phrase_proposal_id,
                        source_section_kind, review_status, review_message,
                        accepted_marker_id, modified_at
                     ) VALUES (
                        ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
                        ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23
                     )",
                    params![
                        analysis_id,
                        key,
                        candidate.suggestion_type.as_str(),
                        candidate.name,
                        candidate.position_ms.map(|value| value as i64),
                        candidate.start_ms.map(|value| value as i64),
                        candidate.end_ms.map(|value| value as i64),
                        name,
                        position_ms,
                        start_ms,
                        end_ms,
                        candidate.score,
                        confidence,
                        evidence_json,
                        candidate.explanation,
                        alignment,
                        candidate.source_section_id,
                        candidate.source_phrase_proposal_id,
                        source_kind,
                        status,
                        review_message,
                        accepted_marker_id,
                        analyzed_at,
                    ],
                )
                .map_err(|error| format!("Could not save a cue/loop suggestion: {error}"))?;
            suggestion_ids.push(transaction.last_insert_rowid());
        }
        if cancellation.load(Ordering::Acquire) {
            report_state(
                "cancelled",
                0,
                None,
                "Cue and loop analysis cancelled; no partial suggestions were saved.",
            );
            return Ok(None);
        }
        let Some(final_source_sha256) = hash_file_cancellable(&path, cancellation)? else {
            report_state(
                "cancelled",
                0,
                None,
                "Cue and loop analysis cancelled; no partial suggestions were saved.",
            );
            return Ok(None);
        };
        if final_source_sha256 != expected {
            return Err("The source file changed before cue and loop suggestions could be saved. Re-scan and analyze again.".into());
        }
        transaction
            .execute(
                "DELETE FROM track_marker_analyses WHERE track_id = ?1
                   AND id NOT IN (
                     SELECT id FROM track_marker_analyses WHERE track_id = ?1
                     ORDER BY id DESC LIMIT ?2
                   )",
                params![track_id, MAX_MARKER_ANALYSIS_HISTORY_PER_TRACK],
            )
            .map_err(|error| format!("Could not bound cue/loop analysis history: {error}"))?;
        transaction
            .commit()
            .map_err(|error| format!("Could not finish saving cue/loop suggestions: {error}"))?;
        let connection = self.connection()?;
        let suggestions = suggestion_ids
            .into_iter()
            .map(|id| read_suggestion(&connection, id))
            .collect::<Result<Vec<_>, _>>()?;
        let record = MarkerAnalysisRecord {
            id: analysis_id,
            source_sha256: expected.to_string(),
            algorithm_version: marker_analysis::VERSION.into(),
            analyzed_at,
            coverage_ms: analysis.coverage_ms,
            stale: false,
            suggestions,
        };
        report_state(
            "complete",
            analysis.coverage_ms,
            Some(analysis.coverage_ms),
            "Cue and loop suggestions are ready for review",
        );
        Ok(Some(record))
    }

    pub fn edit_marker_suggestion(
        &self,
        track_id: &str,
        suggestion_id: i64,
        name: &str,
        position_ms: Option<u64>,
        start_ms: Option<u64>,
        end_ms: Option<u64>,
    ) -> Result<MarkerSuggestion, String> {
        let path = self.resolve_track_path(track_id)?;
        let Some(source_sha256) = hash_file_cancellable(&path, &AtomicBool::new(false))? else {
            return Err(
                "The source file could not be checked. Retry editing this suggestion.".into(),
            );
        };
        if !current_digest(track_id, &source_sha256) {
            return Err("The source file changed. Re-scan and analyze this track before editing suggestions.".into());
        }
        let name = crate::normalize_preparation_marker_name(name, "cue/loop suggestion")?;
        let connection = self.connection()?;
        let mut connection = connection;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| format!("Could not begin editing the cue/loop suggestion: {error}"))?;
        let analysis = current_analysis_for_action(&transaction, track_id, suggestion_id)?;
        let duration_seconds = crate::require_preparation_track_duration(
            &transaction,
            track_id,
            "cue/loop suggestion",
        )?;
        let suggestion = read_suggestion(&transaction, suggestion_id)?;
        validate_edited_times(
            &suggestion.suggestion_type,
            position_ms,
            start_ms,
            end_ms,
            duration_seconds,
        )?;
        if suggestion.status == MarkerSuggestionStatus::Accepted
            || suggestion.status == MarkerSuggestionStatus::Rejected
        {
            return Err("Accepted or rejected suggestions cannot be edited. Reanalyze to create a new review.".into());
        }
        let updated = transaction
            .execute(
                "UPDATE automatic_marker_suggestions SET name = ?1, position_ms = ?2,
                 start_ms = ?3, end_ms = ?4, review_status = 'proposed',
                 review_message = NULL, modified_at = ?5
             WHERE id = ?6 AND analysis_id = ?7",
                params![
                    name,
                    position_ms.map(|value| value as i64),
                    start_ms.map(|value| value as i64),
                    end_ms.map(|value| value as i64),
                    unix_time_millis(),
                    suggestion_id,
                    analysis
                ],
            )
            .map_err(|error| format!("Could not edit the cue/loop suggestion: {error}"))?;
        if updated != 1 {
            return Err("That cue/loop suggestion is no longer current. Refresh and retry.".into());
        }
        let Some(after) = hash_file_cancellable(&path, &AtomicBool::new(false))? else {
            return Err(
                "The source file could not be checked. Retry editing this suggestion.".into(),
            );
        };
        if after != source_sha256 {
            return Err(
                "The source file changed while editing this suggestion. Re-scan and analyze again."
                    .into(),
            );
        }
        transaction.commit().map_err(|error| {
            format!("Could not finish editing the cue/loop suggestion: {error}")
        })?;
        self.marker_suggestion(track_id, suggestion_id)
    }

    pub fn reject_marker_suggestion(
        &self,
        track_id: &str,
        suggestion_id: i64,
    ) -> Result<MarkerSuggestion, String> {
        let path = self.resolve_track_path(track_id)?;
        let Some(source_sha256) = hash_file_cancellable(&path, &AtomicBool::new(false))? else {
            return Err(
                "The source file could not be checked. Retry rejecting this suggestion.".into(),
            );
        };
        if !current_digest(track_id, &source_sha256) {
            return Err("The source file changed. Re-scan and analyze this track before reviewing suggestions.".into());
        }
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| {
                format!("Could not begin rejecting the cue/loop suggestion: {error}")
            })?;
        let analysis_id = current_analysis_for_action(&transaction, track_id, suggestion_id)?;
        let updated = transaction
            .execute(
                "UPDATE automatic_marker_suggestions SET review_status = 'rejected',
                 review_message = NULL, accepted_marker_id = NULL, modified_at = ?1
             WHERE id = ?2 AND analysis_id = ?3 AND review_status IN ('proposed', 'conflict')",
                params![unix_time_millis(), suggestion_id, analysis_id],
            )
            .map_err(|error| format!("Could not reject the cue/loop suggestion: {error}"))?;
        if updated != 1 {
            return Err(
                "Only a proposed or conflicted cue/loop suggestion can be rejected.".into(),
            );
        }
        let suggestion = read_suggestion(&transaction, suggestion_id)?;
        let Some(after) = hash_file_cancellable(&path, &AtomicBool::new(false))? else {
            return Err(
                "The source file could not be checked. Retry rejecting this suggestion.".into(),
            );
        };
        if after != source_sha256 {
            return Err("The source file changed while rejecting this suggestion. Re-scan and analyze again.".into());
        }
        transaction.commit().map_err(|error| {
            format!("Could not finish rejecting the cue/loop suggestion: {error}")
        })?;
        Ok(suggestion)
    }

    pub fn accept_marker_suggestion(
        &self,
        track_id: &str,
        suggestion_id: i64,
    ) -> Result<MarkerAcceptance, String> {
        let path = self.resolve_track_path(track_id)?;
        let Some(before) = hash_file_cancellable(&path, &AtomicBool::new(false))? else {
            return Err(
                "The source file could not be checked. Retry accepting this suggestion.".into(),
            );
        };
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| {
                format!("Could not begin accepting the cue/loop suggestion: {error}")
            })?;
        current_analysis_for_action(&transaction, track_id, suggestion_id)?;
        let suggestion = read_suggestion(&transaction, suggestion_id)?;
        if suggestion.status == MarkerSuggestionStatus::Accepted {
            let result = accepted_marker(&transaction, track_id, &suggestion)?;
            return Ok(MarkerAcceptance {
                suggestion,
                cue_point: result.0,
                loop_region: result.1,
            });
        }
        if !matches!(
            suggestion.status,
            MarkerSuggestionStatus::Proposed | MarkerSuggestionStatus::Conflict
        ) {
            return Err("Only a proposed cue/loop suggestion can be accepted.".into());
        }
        let (cue, loop_region) = match suggestion.suggestion_type {
            MarkerSuggestionType::Cue => {
                let cue = crate::insert_preparation_cue_point(
                    &transaction,
                    track_id,
                    &suggestion.name,
                    suggestion
                        .position_ms
                        .ok_or("Cue suggestion has no position.")?,
                );
                match cue {
                    Ok(cue) => (Some(cue), None),
                    Err(error) => {
                        return persist_acceptance_conflict(transaction, suggestion_id, error)
                    }
                }
            }
            MarkerSuggestionType::Loop => {
                let region = crate::insert_preparation_loop_region(
                    &transaction,
                    track_id,
                    &suggestion.name,
                    suggestion.start_ms.ok_or("Loop suggestion has no start.")?,
                    suggestion.end_ms.ok_or("Loop suggestion has no end.")?,
                );
                match region {
                    Ok(region) => (None, Some(region)),
                    Err(error) => {
                        return persist_acceptance_conflict(transaction, suggestion_id, error)
                    }
                }
            }
        };
        let marker_id = cue
            .as_ref()
            .map(|marker| marker.id)
            .or_else(|| loop_region.as_ref().map(|marker| marker.id));
        let after = hash_file_cancellable(&path, &AtomicBool::new(false))?
            .ok_or("The source file could not be checked. Retry accepting this suggestion.")?;
        if before != after || !current_digest(track_id, &after) {
            return Err("The source file changed while accepting this suggestion. Re-scan and analyze again.".into());
        }
        transaction
            .execute(
                "UPDATE automatic_marker_suggestions SET review_status = 'accepted',
                 review_message = NULL, accepted_marker_id = ?1, modified_at = ?2
             WHERE id = ?3",
                params![marker_id, unix_time_millis(), suggestion_id],
            )
            .map_err(|error| format!("Could not record cue/loop suggestion acceptance: {error}"))?;
        transaction.commit().map_err(|error| {
            format!("Could not finish accepting the cue/loop suggestion: {error}")
        })?;
        let updated = self.marker_suggestion(track_id, suggestion_id)?;
        Ok(MarkerAcceptance {
            suggestion: updated,
            cue_point: cue,
            loop_region,
        })
    }

    fn marker_suggestion(
        &self,
        track_id: &str,
        suggestion_id: i64,
    ) -> Result<MarkerSuggestion, String> {
        let connection = self.connection()?;
        let owned: bool = connection
            .query_row(
                "SELECT EXISTS(
                SELECT 1 FROM track_marker_analyses analysis
                JOIN automatic_marker_suggestions suggestion ON suggestion.analysis_id = analysis.id
                WHERE analysis.track_id = ?1 AND suggestion.id = ?2
             )",
                params![track_id, suggestion_id],
                |row| row.get(0),
            )
            .map_err(|error| format!("Could not verify the cue/loop suggestion track: {error}"))?;
        if !owned {
            return Err("That cue/loop suggestion is no longer current. Refresh and retry.".into());
        }
        read_suggestion(&connection, suggestion_id)
    }
}

fn accepted_marker(
    transaction: &Connection,
    track_id: &str,
    suggestion: &MarkerSuggestion,
) -> Result<(Option<PreparationCuePoint>, Option<PreparationLoopRegion>), String> {
    let Some(id) = suggestion.accepted_marker_id else {
        return Err(
            "The accepted preparation marker was removed. Review the suggestion again.".into(),
        );
    };
    match suggestion.suggestion_type {
        MarkerSuggestionType::Cue => {
            let marker = transaction
                .query_row(
                    "SELECT id, name, position_ms FROM track_preparation_cue_points
                 WHERE track_id = ?1 AND id = ?2",
                    params![track_id, id],
                    |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, i64>(2)?,
                        ))
                    },
                )
                .optional()
                .map_err(|error| format!("Could not read the accepted cue point: {error}"))?
                .map(|(id, name, position_ms)| {
                    Ok::<PreparationCuePoint, String>(PreparationCuePoint {
                        id,
                        name,
                        position_ms: u64::try_from(position_ms).map_err(|_| {
                            "The accepted cue point has an invalid time.".to_string()
                        })?,
                    })
                })
                .transpose()?
                .ok_or("The accepted preparation cue was removed. Review the suggestion again.")?;
            Ok((Some(marker), None))
        }
        MarkerSuggestionType::Loop => {
            let marker = transaction
                .query_row(
                    "SELECT id, name, start_ms, end_ms FROM track_preparation_loop_regions
                 WHERE track_id = ?1 AND id = ?2",
                    params![track_id, id],
                    |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, i64>(2)?,
                            row.get::<_, i64>(3)?,
                        ))
                    },
                )
                .optional()
                .map_err(|error| format!("Could not read the accepted loop region: {error}"))?
                .map(|(id, name, start_ms, end_ms)| {
                    Ok::<PreparationLoopRegion, String>(PreparationLoopRegion {
                        id,
                        name,
                        start_ms: u64::try_from(start_ms).map_err(|_| {
                            "The accepted loop start has an invalid time.".to_string()
                        })?,
                        end_ms: u64::try_from(end_ms).map_err(|_| {
                            "The accepted loop end has an invalid time.".to_string()
                        })?,
                    })
                })
                .transpose()?
                .ok_or("The accepted preparation loop was removed. Review the suggestion again.")?;
            Ok((None, Some(marker)))
        }
    }
}

fn persist_acceptance_conflict(
    transaction: rusqlite::Transaction<'_>,
    suggestion_id: i64,
    error: String,
) -> Result<MarkerAcceptance, String> {
    transaction
        .execute(
            "UPDATE automatic_marker_suggestions SET review_status = 'conflict',
             review_message = ?1, accepted_marker_id = NULL, modified_at = ?2
         WHERE id = ?3",
            params![error, unix_time_millis(), suggestion_id],
        )
        .map_err(|update_error| format!("{error} Could not record the conflict: {update_error}"))?;
    transaction
        .commit()
        .map_err(|commit_error| format!("{error} Could not save the conflict: {commit_error}"))?;
    Err(error)
}

fn current_analysis_for_action(
    connection: &Connection,
    track_id: &str,
    suggestion_id: i64,
) -> Result<i64, String> {
    let record = connection.query_row(
        "SELECT analysis.id, analysis.source_sha256, analysis.algorithm_version
         FROM track_marker_analyses analysis
         JOIN automatic_marker_suggestions suggestion ON suggestion.analysis_id = analysis.id
         WHERE analysis.track_id = ?1 AND suggestion.id = ?2
           AND analysis.id = (SELECT MAX(latest.id) FROM track_marker_analyses latest WHERE latest.track_id = ?1)
         ORDER BY analysis.id DESC LIMIT 1",
        params![track_id, suggestion_id], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?)),
    ).optional().map_err(|error| format!("Could not verify the cue/loop analysis identity: {error}"))?
        .ok_or_else(|| "That cue/loop suggestion is no longer current. Refresh and retry.".to_string())?;
    if record.2 != marker_analysis::VERSION || !current_digest(track_id, &record.1) {
        return Err("This cue/loop suggestion is stale because the source or analyzer version changed. Analyze the track again.".into());
    }
    Ok(record.0)
}

fn validate_edited_times(
    suggestion_type: &MarkerSuggestionType,
    position_ms: Option<u64>,
    start_ms: Option<u64>,
    end_ms: Option<u64>,
    duration_seconds: f64,
) -> Result<(), String> {
    let within_duration = |value: u64| value as f64 / 1_000.0 <= duration_seconds;
    match suggestion_type {
        MarkerSuggestionType::Cue => {
            let position = position_ms.ok_or("Enter a cue time in milliseconds.")?;
            if start_ms.is_some() || end_ms.is_some() || !within_duration(position) {
                return Err("Cue position must be within the known track duration.".into());
            }
        }
        MarkerSuggestionType::Loop => {
            let start = start_ms.ok_or("Enter a loop start time in milliseconds.")?;
            let end = end_ms.ok_or("Enter a loop end time in milliseconds.")?;
            if position_ms.is_some() || start >= end || !within_duration(end) {
                return Err(
                    "Loop start and end must be ordered and within the known track duration."
                        .into(),
                );
            }
        }
    }
    Ok(())
}
