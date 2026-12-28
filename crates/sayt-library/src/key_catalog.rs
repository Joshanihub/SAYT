//! Versioned tonal estimates and separate user-authored key corrections.
use std::sync::atomic::{AtomicBool, Ordering};

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::{
    analysis_progress, bpm_analysis, hash_file_cancellable, key_analysis, unix_time_millis,
    BpmAnalysisProgress, KeyEstimate, KeyMode, LibraryCatalog, MusicalKey,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyAnalysisRecord {
    pub algorithm_version: String,
    pub analyzed_at: i64,
    pub stale: bool,
    pub estimate: Option<KeyEstimate>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyPreparation {
    pub analysis: Option<KeyAnalysisRecord>,
    pub correction: Option<MusicalKey>,
}

impl LibraryCatalog {
    pub fn key_preparation(&self, track_id: &str) -> Result<KeyPreparation, String> {
        let connection = self.connection()?;
        let saved = connection.query_row(
            "SELECT source_sha256, algorithm_version, estimate_json, analyzed_at FROM track_key_analyses
             WHERE track_id = ?1 ORDER BY (algorithm_version = ?2) DESC, analyzed_at DESC LIMIT 1",
            params![track_id, key_analysis::VERSION],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?,
                row.get::<_, String>(2)?, row.get::<_, i64>(3)?)),
        ).optional().map_err(|error| format!("Could not read the key analysis: {error}"))?;
        let correction = connection
            .query_row(
                "SELECT tonic, mode FROM track_key_corrections WHERE track_id = ?1",
                [track_id],
                |row| Ok((row.get::<_, u8>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(|error| format!("Could not read the key correction: {error}"))?
            .map(|(tonic, mode)| decode_key(tonic, &mode))
            .transpose()?;
        let analysis = if let Some((digest, version, json, analyzed_at)) = saved {
            let current = version == key_analysis::VERSION
                && track_id.strip_prefix("sha256:") == Some(digest.as_str())
                && self.resolve_track_path(track_id).ok().and_then(|path| {
                    hash_file_cancellable(&path, &AtomicBool::new(false))
                        .ok()
                        .flatten()
                }) == Some(digest);
            let estimate =
                if current {
                    Some(serde_json::from_str(&json).map_err(|_| {
                        "The saved key estimate is invalid. Analyze again.".to_string()
                    })?)
                } else {
                    None
                };
            Some(KeyAnalysisRecord {
                algorithm_version: version,
                analyzed_at,
                stale: !current,
                estimate,
            })
        } else {
            None
        };
        Ok(KeyPreparation {
            analysis,
            correction,
        })
    }

    pub fn analyze_key(
        &self,
        track_id: &str,
        cancellation: &AtomicBool,
        mut report: impl FnMut(BpmAnalysisProgress),
    ) -> Result<Option<KeyEstimate>, String> {
        let path = self.resolve_track_path(track_id)?;
        let expected = track_id
            .strip_prefix("sha256:")
            .ok_or("Re-scan this track before analysis.")?;
        report(analysis_progress(
            track_id,
            "preparing",
            0,
            None,
            None,
            None,
            "Checking the selected file",
        ));
        let Some(before) = hash_file_cancellable(&path, cancellation)? else {
            return Ok(None);
        };
        if before != expected {
            return Err("The file changed. Re-scan its folder before analyzing.".into());
        }
        let attempt = bpm_analysis::analyze_wav_with_features(
            &path,
            cancellation,
            |frames, total| {
                report(analysis_progress(
                    track_id,
                    "analyzing",
                    frames,
                    total,
                    None,
                    None,
                    "Analyzing tonal evidence",
                ));
            },
            false,
            true,
            false,
        )?;
        let bpm_analysis::AnalysisAttempt::Complete(analysis) = attempt else {
            return Ok(None);
        };
        let Some(after) = hash_file_cancellable(&path, cancellation)? else {
            return Ok(None);
        };
        if after != expected {
            return Err("The file changed during analysis. Re-scan its folder.".into());
        }
        let estimate = analysis.key.ok_or("No key analysis was produced.")?;
        let json = serde_json::to_string(&estimate)
            .map_err(|error| format!("Could not encode the key estimate: {error}"))?;
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction()
            .map_err(|error| format!("Could not begin saving the key estimate: {error}"))?;
        if cancellation.load(Ordering::Acquire) {
            return Ok(None);
        }
        transaction.execute(
            "INSERT INTO track_key_analyses(track_id, source_sha256, algorithm_version, estimate_json, analyzed_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(track_id, source_sha256, algorithm_version) DO UPDATE SET
               estimate_json = excluded.estimate_json, analyzed_at = excluded.analyzed_at",
            params![track_id, expected, key_analysis::VERSION, json, unix_time_millis()],
        ).map_err(|error| format!("Could not save the key estimate: {error}"))?;
        if cancellation.load(Ordering::Acquire) {
            return Ok(None);
        }
        transaction
            .commit()
            .map_err(|error| format!("Could not commit the key estimate: {error}"))?;
        Ok(Some(estimate))
    }

    pub fn set_key_correction(
        &self,
        track_id: &str,
        key: Option<MusicalKey>,
    ) -> Result<(), String> {
        let connection = self.connection()?;
        let exists: bool = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM tracks WHERE id = ?1)",
                [track_id],
                |row| row.get(0),
            )
            .map_err(|error| format!("Could not find the track: {error}"))?;
        if !exists {
            return Err("This track is no longer in the library.".into());
        }
        if let Some(key) = key {
            if !key.valid() {
                return Err("Choose a valid musical key.".into());
            }
            let mode = match key.mode {
                KeyMode::Major => "major",
                KeyMode::Minor => "minor",
            };
            connection.execute(
                "INSERT INTO track_key_corrections(track_id, tonic, mode, modified_at) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(track_id) DO UPDATE SET tonic = excluded.tonic, mode = excluded.mode, modified_at = excluded.modified_at",
                params![track_id, key.tonic, mode, unix_time_millis()],
            ).map_err(|error| format!("Could not save the key correction: {error}"))?;
        } else {
            connection
                .execute(
                    "DELETE FROM track_key_corrections WHERE track_id = ?1",
                    [track_id],
                )
                .map_err(|error| format!("Could not clear the key correction: {error}"))?;
        }
        Ok(())
    }
}

fn decode_key(tonic: u8, mode: &str) -> Result<MusicalKey, String> {
    let mode = match mode {
        "major" => KeyMode::Major,
        "minor" => KeyMode::Minor,
        _ => return Err("The saved key correction is invalid.".into()),
    };
    let key = MusicalKey { tonic, mode };
    if !key.valid() {
        return Err("The saved key correction is invalid.".into());
    }
    Ok(key)
}
