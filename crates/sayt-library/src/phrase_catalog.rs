//! Versioned structural proposals and explicit review operations.
use std::sync::atomic::{AtomicBool, Ordering};

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};

use crate::{
    analysis_progress, bpm_analysis, hash_file_cancellable,
    phrase_analysis::{self, BeatAlignment},
    BpmAnalysisProgress, LibraryCatalog, PhraseBoundaryEvidence, PhraseConfidence, PhraseSection,
    PhraseSectionKind,
};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PhraseProposalStatus {
    Proposed,
    Conflict,
    Accepted,
    Rejected,
}

impl PhraseProposalStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Proposed => "proposed",
            Self::Conflict => "conflict",
            Self::Accepted => "accepted",
            Self::Rejected => "rejected",
        }
    }

    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "proposed" => Ok(Self::Proposed),
            "conflict" => Ok(Self::Conflict),
            "accepted" => Ok(Self::Accepted),
            "rejected" => Ok(Self::Rejected),
            _ => Err("A saved phrase proposal has an invalid review status.".into()),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhraseProposal {
    pub id: i64,
    pub suggested_start_ms: u64,
    pub suggested_end_ms: u64,
    pub suggested_kind: Option<PhraseSectionKind>,
    pub start_ms: u64,
    pub end_ms: u64,
    pub kind: Option<PhraseSectionKind>,
    pub heuristic_score: f64,
    pub confidence: PhraseConfidence,
    pub start_evidence: PhraseBoundaryEvidence,
    pub end_evidence: PhraseBoundaryEvidence,
    pub explanation: String,
    pub status: PhraseProposalStatus,
    pub review_message: Option<String>,
    pub accepted_section_id: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhraseAnalysisRecord {
    pub id: i64,
    pub source_sha256: String,
    pub algorithm_version: String,
    pub analyzed_at: i64,
    pub coverage_ms: u64,
    pub stale: bool,
    pub proposals: Vec<PhraseProposal>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhrasePreparation {
    pub analysis: Option<PhraseAnalysisRecord>,
}

type ProposalRow = (
    i64,
    i64,
    i64,
    Option<String>,
    i64,
    i64,
    Option<String>,
    f64,
    String,
    String,
    String,
    String,
    Option<String>,
    Option<i64>,
);

#[derive(Clone)]
struct PreviousProposalReview {
    suggested_start_ms: i64,
    suggested_end_ms: i64,
    suggested_kind: Option<String>,
    start_ms: i64,
    end_ms: i64,
    kind: Option<String>,
    status: String,
    accepted_section_id: Option<i64>,
}

fn decode_confidence(value: &str) -> Result<PhraseConfidence, String> {
    match value {
        "low" => Ok(PhraseConfidence::Low),
        "moderate" => Ok(PhraseConfidence::Moderate),
        "strong" => Ok(PhraseConfidence::Strong),
        _ => Err("A saved phrase proposal has an invalid confidence value.".into()),
    }
}

fn decode_kind(value: Option<String>) -> Result<Option<PhraseSectionKind>, String> {
    value
        .map(|value| PhraseSectionKind::parse(&value))
        .transpose()
}

fn read_proposal(connection: &Connection, proposal_id: i64) -> Result<PhraseProposal, String> {
    let row: ProposalRow = connection
        .query_row(
            "SELECT id, suggested_start_ms, suggested_end_ms, suggested_kind,
                start_ms, end_ms, kind, heuristic_score, confidence, evidence_json,
                explanation, review_status, review_message, accepted_section_id
         FROM automatic_phrase_proposals WHERE id = ?1",
            [proposal_id],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                    row.get(7)?,
                    row.get(8)?,
                    row.get(9)?,
                    row.get(10)?,
                    row.get(11)?,
                    row.get(12)?,
                    row.get(13)?,
                ))
            },
        )
        .map_err(|error| format!("Could not read the phrase proposal: {error}"))?;
    let (start_evidence, end_evidence): (PhraseBoundaryEvidence, PhraseBoundaryEvidence) =
        serde_json::from_str(&row.9).map_err(|_| {
            "The saved phrase-boundary evidence is invalid. Analyze this track again.".to_string()
        })?;
    let start_ms = u64::try_from(row.4)
        .map_err(|_| "A phrase proposal has an invalid start time.".to_string())?;
    let end_ms = u64::try_from(row.5)
        .map_err(|_| "A phrase proposal has an invalid end time.".to_string())?;
    if start_ms >= end_ms {
        return Err("A phrase proposal has an invalid time range.".into());
    }
    Ok(PhraseProposal {
        id: row.0,
        suggested_start_ms: u64::try_from(row.1)
            .map_err(|_| "A phrase proposal has an invalid suggested start.".to_string())?,
        suggested_end_ms: u64::try_from(row.2)
            .map_err(|_| "A phrase proposal has an invalid suggested end.".to_string())?,
        suggested_kind: decode_kind(row.3)?,
        start_ms,
        end_ms,
        kind: decode_kind(row.6)?,
        heuristic_score: row.7,
        confidence: decode_confidence(&row.8)?,
        start_evidence,
        end_evidence,
        explanation: row.10,
        status: PhraseProposalStatus::parse(&row.11)?,
        review_message: row.12,
        accepted_section_id: row.13,
    })
}

fn proposals_for_analysis(
    connection: &Connection,
    analysis_id: i64,
) -> Result<Vec<PhraseProposal>, String> {
    let mut statement = connection.prepare(
        "SELECT id FROM automatic_phrase_proposals WHERE analysis_id = ?1 ORDER BY start_ms, id",
    ).map_err(|error| format!("Could not prepare the phrase-proposal query: {error}"))?;
    let rows = statement
        .query_map([analysis_id], |row| row.get::<_, i64>(0))
        .map_err(|error| format!("Could not query phrase proposals: {error}"))?;
    let mut proposals = Vec::new();
    for row in rows {
        let proposal_id =
            row.map_err(|error| format!("Could not read a phrase-proposal ID: {error}"))?;
        proposals.push(read_proposal(connection, proposal_id)?);
    }
    Ok(proposals)
}

fn current_analysis_id(catalog: &LibraryCatalog, track_id: &str) -> Result<i64, String> {
    let analysis = catalog
        .phrase_preparation(track_id)?
        .analysis
        .ok_or("Analyze this track before reviewing phrase proposals.")?;
    if analysis.stale {
        return Err(
            "Phrase proposals are stale. Analyze this track again before reviewing them.".into(),
        );
    }
    Ok(analysis.id)
}

fn ensure_known_duration(
    connection: &Connection,
    track_id: &str,
    start_ms: u64,
    end_ms: u64,
) -> Result<(), String> {
    if start_ms >= end_ms {
        return Err("Phrase section end time must be after its start time.".into());
    }
    let duration = connection
        .query_row(
            "SELECT duration_seconds FROM tracks WHERE id = ?1",
            [track_id],
            |row| row.get::<_, Option<f64>>(0),
        )
        .optional()
        .map_err(|error| format!("Could not read the track duration: {error}"))?
        .ok_or("That track is no longer in the library. Refresh and retry.")?
        .filter(|duration| duration.is_finite() && *duration > 0.0)
        .ok_or(
            "This track has no known duration. Rescan its folder before adding a phrase section.",
        )?;
    if end_ms as f64 / 1_000.0 > duration {
        return Err("Phrase sections must end at or before the end of the track.".into());
    }
    Ok(())
}

fn overlaps_manual_section(
    connection: &Connection,
    track_id: &str,
    start_ms: u64,
    end_ms: u64,
) -> Result<bool, String> {
    connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM track_phrase_sections
         WHERE track_id = ?1 AND start_ms < ?3 AND end_ms > ?2)",
            params![
                track_id,
                i64::try_from(start_ms).map_err(|_| "Phrase section start time is too large.")?,
                i64::try_from(end_ms).map_err(|_| "Phrase section end time is too large.")?
            ],
            |row| row.get(0),
        )
        .map_err(|error| format!("Could not check manual phrase overlap: {error}"))
}

pub(crate) fn insert_manual_phrase(
    connection: &Connection,
    track_id: &str,
    kind: PhraseSectionKind,
    start_ms: u64,
    end_ms: u64,
) -> Result<PhraseSection, String> {
    ensure_known_duration(connection, track_id, start_ms, end_ms)?;
    let section_count = connection
        .query_row(
            "SELECT COUNT(*) FROM track_phrase_sections WHERE track_id = ?1",
            [track_id],
            |row| row.get::<_, u32>(0),
        )
        .map_err(|error| format!("Could not check the manual phrase-section limit: {error}"))?;
    if section_count >= crate::MAX_PHRASE_SECTIONS_PER_TRACK {
        return Err(format!("A track can contain at most {} manual phrase sections. Remove one before adding another.", crate::MAX_PHRASE_SECTIONS_PER_TRACK));
    }
    if overlaps_manual_section(connection, track_id, start_ms, end_ms)? {
        return Err(
            "Phrase sections cannot overlap. Adjust the start or end time and retry.".into(),
        );
    }
    connection.execute(
        "INSERT INTO track_phrase_sections(track_id, kind, start_ms, end_ms) VALUES (?1, ?2, ?3, ?4)",
        params![track_id, kind.as_str(), i64::try_from(start_ms).map_err(|_| "Phrase section start time is too large.")?,
            i64::try_from(end_ms).map_err(|_| "Phrase section end time is too large.")?],
    ).map_err(|error| format!("Could not save the manual phrase section: {error}"))?;
    Ok(PhraseSection {
        id: connection.last_insert_rowid(),
        kind,
        start_ms,
        end_ms,
    })
}

impl LibraryCatalog {
    pub fn phrase_preparation(&self, track_id: &str) -> Result<PhrasePreparation, String> {
        let connection = self.connection()?;
        let saved = connection
            .query_row(
                "SELECT id, source_sha256, algorithm_version, coverage_ms, analyzed_at
             FROM track_phrase_analyses WHERE track_id = ?1
             ORDER BY (algorithm_version = ?2) DESC, analyzed_at DESC, id DESC LIMIT 1",
                params![track_id, phrase_analysis::VERSION],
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
            .map_err(|error| format!("Could not read phrase analysis: {error}"))?;
        let Some((id, source_sha256, algorithm_version, coverage_ms, analyzed_at)) = saved else {
            return Ok(PhrasePreparation { analysis: None });
        };
        let current = algorithm_version == phrase_analysis::VERSION
            && track_id.strip_prefix("sha256:") == Some(source_sha256.as_str())
            && self.resolve_track_path(track_id).ok().and_then(|path| {
                hash_file_cancellable(&path, &AtomicBool::new(false))
                    .ok()
                    .flatten()
            }) == Some(source_sha256.clone());
        let coverage_ms = u64::try_from(coverage_ms)
            .map_err(|_| "Saved phrase coverage is invalid.".to_string())?;
        let proposals = proposals_for_analysis(&connection, id)?;
        Ok(PhrasePreparation {
            analysis: Some(PhraseAnalysisRecord {
                id,
                source_sha256,
                algorithm_version,
                analyzed_at,
                coverage_ms,
                stale: !current,
                proposals,
            }),
        })
    }

    pub fn analyze_phrases(
        &self,
        track_id: &str,
        cancellation: &AtomicBool,
        mut report: impl FnMut(BpmAnalysisProgress),
    ) -> Result<Option<PhraseAnalysisRecord>, String> {
        let path = self.resolve_track_path(track_id)?;
        let expected = track_id
            .strip_prefix("sha256:")
            .ok_or("Re-scan this track before analyzing its phrases.")?;
        report(analysis_progress(
            track_id,
            "preparing",
            0,
            None,
            None,
            None,
            "Checking the selected library file",
        ));
        let Some(before) = hash_file_cancellable(&path, cancellation)? else {
            report(analysis_progress(
                track_id,
                "cancelled",
                0,
                None,
                None,
                None,
                "Phrase analysis cancelled",
            ));
            return Ok(None);
        };
        if before != expected {
            return Err(
                "The file changed since import. Re-scan its folder before analyzing phrases."
                    .into(),
            );
        }
        let attempt = bpm_analysis::analyze_wav_with_features(
            &path,
            cancellation,
            |processed, total| {
                report(analysis_progress(
                    track_id,
                    "analyzing",
                    processed,
                    total,
                    None,
                    None,
                    "Analyzing structure across the track",
                ));
            },
            true,
            false,
            true,
        )?;
        let bpm_analysis::AnalysisAttempt::Complete(analysis) = attempt else {
            report(analysis_progress(
                track_id,
                "cancelled",
                0,
                None,
                None,
                None,
                "Phrase analysis cancelled",
            ));
            return Ok(None);
        };
        let Some(after) = hash_file_cancellable(&path, cancellation)? else {
            report(analysis_progress(
                track_id,
                "cancelled",
                0,
                None,
                None,
                None,
                "Phrase analysis cancelled",
            ));
            return Ok(None);
        };
        if after != expected {
            return Err("The file changed during phrase analysis. Re-scan its folder.".into());
        }

        let manual_anchor_ms = self.beatgrid_anchor_ms(track_id)?;
        let manual_interval_ms = self
            .playback_bpm(track_id)?
            .filter(|bpm| bpm.is_finite() && *bpm > 0.0)
            .map(|bpm| 60_000.0 / bpm);
        let grid = analysis.beatgrid.as_ref();
        let timing = if manual_anchor_ms.is_some() && manual_interval_ms.is_some() {
            BeatAlignment {
                interval_ms: manual_interval_ms,
                phase_ms: None,
                estimated_downbeat_ms: None,
                manual_anchor_ms,
            }
        } else if let Some(grid) = grid.filter(|grid| grid.status == crate::GridStatus::Candidate) {
            BeatAlignment {
                interval_ms: grid.interval_ms,
                phase_ms: grid.phase_ms,
                estimated_downbeat_ms: grid.downbeat_ms,
                manual_anchor_ms: None,
            }
        } else {
            BeatAlignment::default()
        };
        let frames = analysis
            .phrase_frames
            .ok_or("The shared decoder did not return phrase features.")?;
        let Some(detected) =
            phrase_analysis::detect(&frames, analysis.coverage_ms, timing, cancellation)
        else {
            report(analysis_progress(
                track_id,
                "cancelled",
                0,
                None,
                None,
                None,
                "Phrase analysis cancelled",
            ));
            return Ok(None);
        };
        if detected.len() > crate::MAX_AUTOMATIC_PHRASE_PROPOSALS {
            return Err("Phrase analysis exceeded its proposal limit.".into());
        }
        let analyzed_at = crate::unix_time_millis();
        let coverage_i64 = i64::try_from(analysis.coverage_ms)
            .map_err(|_| "Analyzed track coverage is too large.")?;
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| format!("Could not begin saving phrase proposals: {error}"))?;
        let previous_analysis_id: Option<i64> = transaction
            .query_row(
                "SELECT id FROM track_phrase_analyses
             WHERE track_id = ?1 AND source_sha256 = ?2 AND algorithm_version = ?3
             ORDER BY id DESC LIMIT 1",
                params![track_id, expected, phrase_analysis::VERSION],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| format!("Could not locate the previous phrase review: {error}"))?;
        let mut previous_reviews = Vec::new();
        if let Some(previous_id) = previous_analysis_id {
            let mut statement = transaction
                .prepare(
                    "SELECT suggested_start_ms, suggested_end_ms, suggested_kind,
                        start_ms, end_ms, kind, review_status, accepted_section_id
                 FROM automatic_phrase_proposals WHERE analysis_id = ?1",
                )
                .map_err(|error| format!("Could not prepare preserved phrase reviews: {error}"))?;
            let rows = statement
                .query_map([previous_id], |row| {
                    Ok(PreviousProposalReview {
                        suggested_start_ms: row.get(0)?,
                        suggested_end_ms: row.get(1)?,
                        suggested_kind: row.get(2)?,
                        start_ms: row.get(3)?,
                        end_ms: row.get(4)?,
                        kind: row.get(5)?,
                        status: row.get(6)?,
                        accepted_section_id: row.get(7)?,
                    })
                })
                .map_err(|error| format!("Could not query preserved phrase reviews: {error}"))?;
            for row in rows {
                previous_reviews.push(row.map_err(|error| {
                    format!("Could not read a preserved phrase review: {error}")
                })?);
            }
        }
        let transaction_id = transaction
            .query_row("SELECT 1 FROM tracks WHERE id = ?1", [track_id], |_| Ok(()))
            .optional()
            .map_err(|error| format!("Could not confirm the phrase-analysis track: {error}"))?;
        if transaction_id.is_none() {
            return Err("That track is no longer in the library. Refresh and retry.".into());
        }
        if cancellation.load(Ordering::Acquire) {
            return Ok(None);
        }
        transaction.execute(
            "INSERT INTO track_phrase_analyses(track_id, source_sha256, algorithm_version, coverage_ms, analyzed_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![track_id, expected, phrase_analysis::VERSION, coverage_i64, analyzed_at],
        ).map_err(|error| format!("Could not save phrase analysis: {error}"))?;
        let analysis_id = transaction.last_insert_rowid();
        for proposal in &detected {
            if cancellation.load(Ordering::Acquire) {
                return Ok(None);
            }
            let evidence = serde_json::to_string(&(proposal.start_evidence, proposal.end_evidence))
                .map_err(|error| format!("Could not encode phrase evidence: {error}"))?;
            let suggested_start_ms =
                i64::try_from(proposal.start_ms).map_err(|_| "Phrase start time is too large.")?;
            let suggested_end_ms =
                i64::try_from(proposal.end_ms).map_err(|_| "Phrase end time is too large.")?;
            let suggested_kind = proposal.kind.map(PhraseSectionKind::as_str);
            let previous = previous_reviews.iter().find(|previous| {
                previous.suggested_start_ms == suggested_start_ms
                    && previous.suggested_end_ms == suggested_end_ms
                    && previous.suggested_kind.as_deref() == suggested_kind
            });
            let mut start_ms = suggested_start_ms;
            let mut end_ms = suggested_end_ms;
            let mut kind = suggested_kind.map(|value| value.to_string());
            let mut status = "proposed";
            let mut review_message = None;
            let mut accepted_section_id = None;
            if let Some(previous) = previous {
                start_ms = previous.start_ms;
                end_ms = previous.end_ms;
                kind = previous.kind.clone();
                if previous.status == "rejected" {
                    status = "rejected";
                } else if previous.status == "accepted" {
                    let linked_section_exists = if let Some(section_id) =
                        previous.accepted_section_id
                    {
                        transaction.query_row(
                            "SELECT EXISTS(SELECT 1 FROM track_phrase_sections WHERE id = ?1 AND track_id = ?2)",
                            params![section_id, track_id], |row| row.get::<_, bool>(0),
                        ).map_err(|error| format!("Could not verify an accepted phrase section: {error}"))?
                    } else {
                        false
                    };
                    if linked_section_exists {
                        status = "accepted";
                        accepted_section_id = previous.accepted_section_id;
                    }
                }
            }
            if status == "proposed"
                && overlaps_manual_section(
                    &transaction,
                    track_id,
                    u64::try_from(start_ms).map_err(|_| "Phrase proposal start is invalid.")?,
                    u64::try_from(end_ms).map_err(|_| "Phrase proposal end is invalid.")?,
                )?
            {
                status = "conflict";
                review_message = Some("This range overlaps a manually saved phrase section. Adjust the proposal before accepting it.".to_string());
            }
            transaction
                .execute(
                    "INSERT INTO automatic_phrase_proposals(
                   analysis_id, suggested_start_ms, suggested_end_ms, suggested_kind,
                   start_ms, end_ms, kind, heuristic_score, confidence, evidence_json,
                   explanation, review_status, review_message, accepted_section_id, modified_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
                    params![
                        analysis_id,
                        suggested_start_ms,
                        suggested_end_ms,
                        suggested_kind,
                        start_ms,
                        end_ms,
                        kind,
                        proposal.heuristic_score,
                        match proposal.confidence {
                            PhraseConfidence::Low => "low",
                            PhraseConfidence::Moderate => "moderate",
                            PhraseConfidence::Strong => "strong",
                        },
                        evidence,
                        proposal.explanation,
                        status,
                        review_message,
                        accepted_section_id,
                        analyzed_at
                    ],
                )
                .map_err(|error| format!("Could not save a phrase proposal: {error}"))?;
        }
        transaction
            .execute(
                "DELETE FROM track_phrase_analyses WHERE track_id = ?1 AND id NOT IN (
               SELECT id FROM track_phrase_analyses WHERE track_id = ?1 ORDER BY id DESC LIMIT ?2
             )",
                params![track_id, crate::MAX_PHRASE_ANALYSIS_HISTORY_PER_TRACK],
            )
            .map_err(|error| format!("Could not bound phrase-analysis history: {error}"))?;
        if cancellation.load(Ordering::Acquire) {
            return Ok(None);
        }
        transaction
            .commit()
            .map_err(|error| format!("Could not commit phrase proposals: {error}"))?;
        report(analysis_progress(
            track_id,
            "complete",
            0,
            None,
            None,
            None,
            &format!(
                "{} phrase proposal{} ready for review",
                detected.len(),
                if detected.len() == 1 { "" } else { "s" }
            ),
        ));
        let saved = self
            .phrase_preparation(track_id)?
            .analysis
            .ok_or("Phrase proposals were saved but could not be reloaded.")?;
        Ok(Some(saved))
    }

    pub fn edit_phrase_proposal(
        &self,
        track_id: &str,
        proposal_id: i64,
        start_ms: u64,
        end_ms: u64,
        kind: Option<PhraseSectionKind>,
    ) -> Result<PhraseProposal, String> {
        let analysis_id = current_analysis_id(self, track_id)?;
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| format!("Could not begin editing the phrase proposal: {error}"))?;
        let active: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM automatic_phrase_proposals WHERE id = ?1 AND analysis_id = ?2
               AND review_status IN ('proposed', 'conflict'))",
            params![proposal_id, analysis_id], |row| row.get(0),
        ).map_err(|error| format!("Could not check the phrase proposal: {error}"))?;
        if !active {
            return Err(
                "This phrase proposal is no longer editable. Refresh its review state.".into(),
            );
        }
        let coverage_ms = transaction
            .query_row(
                "SELECT a.coverage_ms FROM track_phrase_analyses a
             JOIN automatic_phrase_proposals p ON p.analysis_id = a.id
             WHERE p.id = ?1 AND a.id = ?2",
                params![proposal_id, analysis_id],
                |row| row.get::<_, i64>(0),
            )
            .map_err(|error| format!("Could not verify phrase-analysis coverage: {error}"))?;
        if end_ms
            > u64::try_from(coverage_ms)
                .map_err(|_| "Saved phrase-analysis coverage is invalid.")?
        {
            return Err("Edited phrase boundaries cannot extend beyond the analyzed audio coverage. Re-analyze the complete track first.".into());
        }
        ensure_known_duration(&transaction, track_id, start_ms, end_ms)?;
        let conflict = overlaps_manual_section(&transaction, track_id, start_ms, end_ms)?;
        let status = if conflict {
            PhraseProposalStatus::Conflict
        } else {
            PhraseProposalStatus::Proposed
        };
        let message = conflict.then(|| "This range overlaps a manually saved phrase section. Adjust the proposal before accepting it.".to_string());
        transaction
            .execute(
                "UPDATE automatic_phrase_proposals SET start_ms = ?1, end_ms = ?2, kind = ?3,
               review_status = ?4, review_message = ?5, modified_at = ?6
             WHERE id = ?7 AND analysis_id = ?8",
                params![
                    i64::try_from(start_ms).map_err(|_| "Phrase start time is too large.")?,
                    i64::try_from(end_ms).map_err(|_| "Phrase end time is too large.")?,
                    kind.map(PhraseSectionKind::as_str),
                    status.as_str(),
                    message,
                    crate::unix_time_millis(),
                    proposal_id,
                    analysis_id
                ],
            )
            .map_err(|error| format!("Could not update the phrase proposal: {error}"))?;
        let proposal = read_proposal(&transaction, proposal_id)?;
        transaction
            .commit()
            .map_err(|error| format!("Could not finish editing the phrase proposal: {error}"))?;
        Ok(proposal)
    }

    pub fn reject_phrase_proposal(
        &self,
        track_id: &str,
        proposal_id: i64,
    ) -> Result<PhraseProposal, String> {
        let analysis_id = current_analysis_id(self, track_id)?;
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| format!("Could not begin rejecting the phrase proposal: {error}"))?;
        let changed = transaction.execute(
            "UPDATE automatic_phrase_proposals SET review_status = 'rejected', review_message = NULL,
               modified_at = ?1 WHERE id = ?2 AND analysis_id = ?3 AND review_status IN ('proposed', 'conflict')",
            params![crate::unix_time_millis(), proposal_id, analysis_id],
        ).map_err(|error| format!("Could not reject the phrase proposal: {error}"))?;
        if changed == 0 {
            return Err("This phrase proposal is no longer available to reject.".into());
        }
        let proposal = read_proposal(&transaction, proposal_id)?;
        transaction
            .commit()
            .map_err(|error| format!("Could not finish rejecting the phrase proposal: {error}"))?;
        Ok(proposal)
    }

    pub fn accept_phrase_proposal(
        &self,
        track_id: &str,
        proposal_id: i64,
    ) -> Result<PhraseSection, String> {
        let analysis_id = current_analysis_id(self, track_id)?;
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| format!("Could not begin accepting the phrase proposal: {error}"))?;
        let belongs: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM automatic_phrase_proposals WHERE id = ?1 AND analysis_id = ?2)",
            params![proposal_id, analysis_id], |row| row.get(0),
        ).map_err(|error| format!("Could not verify the phrase proposal: {error}"))?;
        if !belongs {
            return Err("This proposal belongs to a different or stale analysis.".into());
        }
        let proposal = read_proposal(&transaction, proposal_id)?;
        if proposal.status == PhraseProposalStatus::Accepted {
            let section_id = proposal
                .accepted_section_id
                .ok_or("The accepted proposal has no linked manual section.")?;
            return transaction.query_row(
                "SELECT id, kind, start_ms, end_ms FROM track_phrase_sections WHERE id = ?1 AND track_id = ?2",
                params![section_id, track_id],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, i64>(2)?, row.get::<_, i64>(3)?)),
            ).map_err(|error| format!("The accepted manual phrase section is unavailable: {error}"))
                .and_then(|(id, kind, start, end)| Ok(PhraseSection {
                    id, kind: PhraseSectionKind::parse(&kind)?,
                    start_ms: u64::try_from(start).map_err(|_| "Accepted phrase start is invalid.")?,
                    end_ms: u64::try_from(end).map_err(|_| "Accepted phrase end is invalid.")?,
                }));
        }
        if matches!(proposal.status, PhraseProposalStatus::Rejected) {
            return Err(
                "A rejected phrase proposal cannot be accepted. Re-analyze to create a new review."
                    .into(),
            );
        }
        let kind = proposal
            .kind
            .ok_or("Choose a phrase label before accepting this proposal.")?;
        if overlaps_manual_section(&transaction, track_id, proposal.start_ms, proposal.end_ms)? {
            transaction.execute(
                "UPDATE automatic_phrase_proposals SET review_status = 'conflict',
                   review_message = 'This range overlaps a manually saved phrase section.', modified_at = ?1
                 WHERE id = ?2 AND analysis_id = ?3",
                params![crate::unix_time_millis(), proposal_id, analysis_id],
            ).map_err(|error| format!("Could not record the phrase overlap: {error}"))?;
            transaction
                .commit()
                .map_err(|error| format!("Could not save the overlap state: {error}"))?;
            return Err("This proposal overlaps a manual phrase section. Adjust its range before accepting it.".into());
        }
        let section = insert_manual_phrase(
            &transaction,
            track_id,
            kind,
            proposal.start_ms,
            proposal.end_ms,
        )?;
        transaction.execute(
            "UPDATE automatic_phrase_proposals SET review_status = 'accepted', review_message = NULL,
               accepted_section_id = ?1, modified_at = ?2 WHERE id = ?3 AND analysis_id = ?4",
            params![section.id, crate::unix_time_millis(), proposal_id, analysis_id],
        ).map_err(|error| format!("Could not record phrase acceptance: {error}"))?;
        transaction
            .commit()
            .map_err(|error| format!("Could not finish accepting the phrase proposal: {error}"))?;
        Ok(section)
    }
}
