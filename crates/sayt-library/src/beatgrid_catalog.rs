//! Persistence and identity checks for automatic beat-grid candidates.
use std::sync::atomic::{AtomicBool, Ordering};

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::{
    analysis_progress, beatgrid_analysis, bpm_analysis, hash_file_cancellable, unix_time_millis,
    BpmAnalysisProgress, GridConfidence, GridEstimate, GridStatus, LibraryCatalog,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BeatgridAnalysisRecord {
    pub track_id: String,
    pub source_sha256: String,
    pub algorithm_version: String,
    pub analyzed_at: i64,
    pub estimate: GridEstimate,
}

impl LibraryCatalog {
    /// Read a candidate only after checking the current file's content identity.
    pub fn beatgrid_analysis(
        &self,
        track_id: &str,
    ) -> Result<Option<BeatgridAnalysisRecord>, String> {
        let connection = self.connection()?;
        let saved = connection
            .query_row(
                "SELECT source_sha256, algorithm_version, estimate_json, analyzed_at
             FROM automatic_beatgrids WHERE track_id = ?1
             ORDER BY (algorithm_version = ?2) DESC, analyzed_at DESC LIMIT 1",
                params![track_id, beatgrid_analysis::VERSION],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, i64>(3)?,
                    ))
                },
            )
            .optional()
            .map_err(|error| format!("Could not read the beatgrid candidate: {error}"))?;
        let Some((source_sha256, algorithm_version, json, analyzed_at)) = saved else {
            return Ok(None);
        };
        let expected = track_id.strip_prefix("sha256:");
        let current = if algorithm_version == beatgrid_analysis::VERSION
            && expected == Some(source_sha256.as_str())
        {
            match self.resolve_track_path(track_id) {
                Ok(path) => {
                    hash_file_cancellable(&path, &AtomicBool::new(false))
                        .ok()
                        .flatten()
                        == Some(source_sha256.clone())
                }
                Err(_) => false,
            }
        } else {
            false
        };
        let estimate = if current {
            serde_json::from_str(&json).map_err(|_| {
                "The saved beatgrid is invalid. Analyze the track again.".to_string()
            })?
        } else {
            GridEstimate {
                candidate_bpm: None,
                interval_ms: None,
                phase_ms: None,
                downbeat_ms: None,
                downbeat_evidence: None,
                confidence: 0.0,
                classification: GridConfidence::Low,
                alternatives: Vec::new(),
                status: GridStatus::Stale,
                reason: "The file or analyzer version changed. Analyze the track again.".into(),
            }
        };
        Ok(Some(BeatgridAnalysisRecord {
            track_id: track_id.into(),
            source_sha256,
            algorithm_version,
            analyzed_at,
            estimate,
        }))
    }

    /// Decode through the shared analysis pipeline, checking identity on both sides.
    pub fn analyze_beatgrid(
        &self,
        track_id: &str,
        cancellation: &AtomicBool,
        mut report: impl FnMut(BpmAnalysisProgress),
    ) -> Result<Option<BeatgridAnalysisRecord>, String> {
        let path = self.resolve_track_path(track_id)?;
        let expected = track_id
            .strip_prefix("sha256:")
            .ok_or("This track has no content identity. Re-scan its folder.")?;
        report(analysis_progress(
            track_id,
            "preparing",
            0,
            None,
            None,
            None,
            "Checking the library file",
        ));
        let Some(before) = hash_file_cancellable(&path, cancellation)? else {
            report(analysis_progress(
                track_id,
                "cancelled",
                0,
                None,
                None,
                None,
                "Beatgrid analysis cancelled",
            ));
            return Ok(None);
        };
        if before != expected {
            return Err("The file changed since import. Re-scan its folder.".into());
        }
        let analysis = bpm_analysis::analyze_wav_with_grid(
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
                    "Analyzing rhythmic timing",
                ));
            },
            true,
        )?;
        let bpm_analysis::AnalysisAttempt::Complete(analysis) = analysis else {
            report(analysis_progress(
                track_id,
                "cancelled",
                0,
                None,
                None,
                None,
                "Beatgrid analysis cancelled",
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
                "Beatgrid analysis cancelled",
            ));
            return Ok(None);
        };
        if after != expected {
            return Err("The file changed during analysis. Re-scan its folder.".into());
        }
        let estimate = analysis
            .beatgrid
            .ok_or("The beatgrid analysis returned no result.")?;
        let analyzed_at = unix_time_millis();
        let json = serde_json::to_string(&estimate)
            .map_err(|error| format!("Could not encode the beatgrid: {error}"))?;
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction()
            .map_err(|error| format!("Could not begin saving the beatgrid: {error}"))?;
        if !cancellation.load(Ordering::Acquire) {
            transaction.execute(
                "INSERT INTO automatic_beatgrids(track_id, source_sha256, algorithm_version, estimate_json, analyzed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(track_id, source_sha256, algorithm_version) DO UPDATE SET
                   estimate_json = excluded.estimate_json, analyzed_at = excluded.analyzed_at",
                params![track_id, expected, beatgrid_analysis::VERSION, json, analyzed_at],
            ).map_err(|error| format!("Could not save the beatgrid candidate: {error}"))?;
            if analysis.waveform_peaks.len() != bpm_analysis::WAVEFORM_PEAK_COUNT {
                return Err("The waveform has an invalid length.".into());
            }
            let peaks: Vec<u8> = analysis
                .waveform_peaks
                .iter()
                .map(|peak| (peak.clamp(0.0, 1.0) * u8::MAX as f32).round() as u8)
                .collect();
            transaction.execute(
                "INSERT INTO track_waveforms(track_id, encoding_version, source_sha256, peaks, analyzed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(track_id) DO UPDATE SET encoding_version = excluded.encoding_version,
                   source_sha256 = excluded.source_sha256, peaks = excluded.peaks, analyzed_at = excluded.analyzed_at",
                params![track_id, crate::WAVEFORM_ENCODING_VERSION, expected, peaks, analyzed_at],
            ).map_err(|error| format!("Could not save the track waveform: {error}"))?;
        }
        if cancellation.load(Ordering::Acquire) {
            drop(transaction);
            report(analysis_progress(
                track_id,
                "cancelled",
                0,
                None,
                None,
                None,
                "Beatgrid analysis cancelled",
            ));
            return Ok(None);
        }
        transaction
            .commit()
            .map_err(|error| format!("Could not commit the beatgrid candidate: {error}"))?;
        report(analysis_progress(
            track_id,
            estimate.status.as_str(),
            0,
            None,
            estimate.candidate_bpm,
            Some(estimate.confidence),
            &estimate.reason,
        ));
        Ok(Some(BeatgridAnalysisRecord {
            track_id: track_id.into(),
            source_sha256: expected.into(),
            algorithm_version: beatgrid_analysis::VERSION.into(),
            analyzed_at,
            estimate,
        }))
    }

    pub fn clear_beatgrid_analysis(&self, track_id: &str) -> Result<(), String> {
        self.connection()?
            .execute(
                "DELETE FROM automatic_beatgrids WHERE track_id = ?1",
                [track_id],
            )
            .map_err(|error| format!("Could not clear the beatgrid candidate: {error}"))?;
        Ok(())
    }

    pub fn apply_beatgrid_downbeat(&self, track_id: &str, position_ms: u64) -> Result<(), String> {
        let record = self
            .beatgrid_analysis(track_id)?
            .ok_or("Analyze this track first.")?;
        if record.estimate.status == GridStatus::Stale || record.estimate.phase_ms.is_none() {
            return Err("The beatgrid is no longer current. Analyze this track again.".into());
        }
        self.set_beatgrid_anchor_ms(track_id, Some(position_ms))
    }

    pub fn apply_beatgrid_tempo(&self, track_id: &str) -> Result<(), String> {
        let record = self
            .beatgrid_analysis(track_id)?
            .ok_or("Analyze this track first.")?;
        if record.estimate.status != GridStatus::Candidate {
            return Err("Only a current, confident tempo candidate can be applied.".into());
        }
        let bpm = record
            .estimate
            .candidate_bpm
            .ok_or("No tempo candidate is available.")?;
        self.set_bpm_correction(track_id, Some(bpm))
    }
}
