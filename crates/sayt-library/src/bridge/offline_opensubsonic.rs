//! Persistent offline OpenSubsonic metadata, independent of playable tracks.

use std::{fs::File, io::Read, path::Path};

use rusqlite::params;
use serde::Serialize;

use super::{
    identity_hash, normalized_path, opensubsonic, selected_file_digest, source_bytes_digest,
    LibraryCatalog, MAX_EXPORT_BYTES, MAX_PAGE_SIZE,
};
use crate::unix_time_millis;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineLibrary {
    pub id: String,
    pub name: String,
    pub imported_at: i64,
    pub track_count: u32,
    pub playlist_count: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflinePlaylist {
    pub id: String,
    pub name: String,
    pub declared_count: Option<i64>,
    pub entry_count: u32,
    pub entries_loaded: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineTrack {
    pub library_id: String,
    pub library_name: String,
    pub song_id: Option<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_ms: Option<i64>,
    pub cover_art_id: Option<String>,
    pub position: Option<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflinePage<T> {
    pub items: Vec<T>,
    pub total: u32,
}

fn catalog_error(error: rusqlite::Error) -> String {
    format!("Could not update or read the offline OpenSubsonic catalog: {error}")
}

pub struct PreparedOfflineImport {
    identity: String,
    name: String,
    imported: opensubsonic::OfflineImport,
    source_path: std::path::PathBuf,
    source_digest: [u8; 32],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineImportPreview {
    pub name: String,
    pub server_type: Option<String>,
    pub tracks: u32,
    pub playlists: Vec<String>,
    pub rows: Vec<OfflineReviewRow>,
    pub total: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineReviewRow {
    pub playlist: String,
    pub playlist_id: Option<String>,
    pub position: usize,
    pub id: Option<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duplicate: bool,
    pub issue: Option<String>,
}

impl PreparedOfflineImport {
    pub fn preview(&self, offset: usize, limit: usize) -> OfflineImportPreview {
        let songs: std::collections::HashMap<_, _> = self
            .imported
            .tracks
            .iter()
            .map(|t| (t.id.as_str(), t))
            .collect();
        let mut rows = Vec::new();
        let mut total = 0;
        for playlist in &self.imported.playlists {
            let mut seen = std::collections::HashSet::new();
            if let Some(entries) = &playlist.entries {
                for (position, id) in entries.iter().enumerate() {
                    let duplicate = id.as_ref().is_some_and(|id| !seen.insert(id.as_str()));
                    if total >= offset && rows.len() < limit.clamp(1, MAX_PAGE_SIZE as usize) {
                        let song = id.as_deref().and_then(|id| songs.get(id));
                        rows.push(OfflineReviewRow {
                            playlist: playlist.name.clone(),
                            playlist_id: Some(playlist.id.clone()),
                            position,
                            id: id.clone(),
                            title: song.and_then(|t| t.title.clone()),
                            artist: song.and_then(|t| t.artist.clone()),
                            album: song.and_then(|t| t.album.clone()),
                            duplicate,
                            issue: playlist
                                .issues
                                .as_ref()
                                .and_then(|issues| issues.get(position))
                                .cloned()
                                .flatten(),
                        });
                    }
                    total += 1;
                }
            }
        }
        if self.imported.playlists.is_empty() {
            total = self.imported.tracks.len();
            rows = self
                .imported
                .tracks
                .iter()
                .enumerate()
                .skip(offset)
                .take(limit.clamp(1, MAX_PAGE_SIZE as usize))
                .map(|(position, t)| OfflineReviewRow {
                    playlist: "Tracks".into(),
                    playlist_id: None,
                    position,
                    id: Some(t.id.clone()),
                    title: t.title.clone(),
                    artist: t.artist.clone(),
                    album: t.album.clone(),
                    duplicate: false,
                    issue: None,
                })
                .collect();
        }
        OfflineImportPreview {
            name: self.name.clone(),
            server_type: self.imported.server_type.clone(),
            tracks: self.imported.tracks.len() as u32,
            playlists: self
                .imported
                .playlists
                .iter()
                .map(|p| p.name.clone())
                .collect(),
            rows,
            total,
        }
    }
}

pub fn prepare_offline_opensubsonic(path: &Path) -> Result<PreparedOfflineImport, String> {
    let canonical = path
        .canonicalize()
        .map_err(|_| "The selected JSON file is unavailable.")?;
    let mut bytes = Vec::new();
    File::open(&canonical)
        .map_err(|_| "Could not open the selected JSON file.")?
        .take(MAX_EXPORT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Could not read the selected JSON file.")?;
    if bytes.len() as u64 > MAX_EXPORT_BYTES {
        return Err("The JSON file exceeds the 32 MiB import limit.".into());
    }
    let json = std::str::from_utf8(&bytes).map_err(|_| "Export the JSON as UTF-8.")?;
    let imported = opensubsonic::parse_offline(json.trim_start_matches('\u{feff}'))?;
    let identity = identity_hash(&[
        "offline-opensubsonic",
        &normalized_path(&canonical.to_string_lossy()),
    ]);
    let name = canonical
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("OpenSubsonic import")
        .to_owned();
    Ok(PreparedOfflineImport {
        identity,
        name,
        imported,
        source_path: canonical,
        source_digest: source_bytes_digest(&bytes),
    })
}

impl LibraryCatalog {
    pub fn import_offline_opensubsonic(
        &self,
        path: &Path,
        library_id: Option<&str>,
    ) -> Result<String, String> {
        self.commit_offline_opensubsonic(prepare_offline_opensubsonic(path)?, library_id)
    }

    pub fn commit_offline_opensubsonic(
        &self,
        prepared: PreparedOfflineImport,
        library_id: Option<&str>,
    ) -> Result<String, String> {
        let PreparedOfflineImport {
            identity,
            name,
            imported,
            source_path,
            source_digest,
        } = prepared;
        if selected_file_digest(&source_path, "OpenSubsonic")? != source_digest {
            return Err("The OpenSubsonic snapshot changed after review. Select it again before confirming.".into());
        }
        let mut connection = self.connection()?;
        let transaction = connection.transaction().map_err(catalog_error)?;
        let id = if let Some(id) = library_id {
            let exists: bool = transaction
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM offline_subsonic_libraries WHERE id = ?1)",
                    [id],
                    |row| row.get(0),
                )
                .map_err(catalog_error)?;
            if !exists {
                return Err("The selected offline library no longer exists.".into());
            }
            id.to_owned()
        } else {
            identity
        };
        transaction
            .execute(
                "INSERT INTO offline_subsonic_libraries(id, name, imported_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET imported_at = excluded.imported_at",
                params![id, name, unix_time_millis()],
            )
            .map_err(catalog_error)?;
        for song in imported.tracks {
            transaction.execute(
                "INSERT INTO offline_subsonic_tracks(library_id, song_id, title, artist, album, duration_ms, cover_art_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(library_id, song_id) DO UPDATE SET
                   title = coalesce(excluded.title, title), artist = coalesce(excluded.artist, artist),
                   album = coalesce(excluded.album, album), duration_ms = coalesce(excluded.duration_ms, duration_ms),
                   cover_art_id = coalesce(excluded.cover_art_id, cover_art_id)",
                params![id, song.id, song.title, song.artist, song.album, song.duration_ms, song.cover_art_id],
            ).map_err(catalog_error)?;
        }
        for playlist in imported.playlists {
            transaction.execute(
                "INSERT INTO offline_subsonic_playlists(library_id, playlist_id, name, declared_count, entries_loaded)
                 VALUES (?1, ?2, ?3, ?4, 0)
                 ON CONFLICT(library_id, playlist_id) DO UPDATE SET name = excluded.name,
                   declared_count = coalesce(excluded.declared_count, declared_count)",
                params![id, playlist.id, playlist.name, playlist.declared_count],
            ).map_err(catalog_error)?;
            if let Some(entries) = playlist.entries {
                transaction.execute(
                    "DELETE FROM offline_subsonic_entries WHERE library_id = ?1 AND playlist_id = ?2",
                    params![id, playlist.id],
                ).map_err(catalog_error)?;
                for (position, song_id) in entries.into_iter().enumerate() {
                    transaction.execute(
                        "INSERT INTO offline_subsonic_entries(library_id, playlist_id, position, song_id)
                         VALUES (?1, ?2, ?3, ?4)",
                        params![id, playlist.id, position as i64, song_id],
                    ).map_err(catalog_error)?;
                }
                transaction.execute(
                    "UPDATE offline_subsonic_playlists SET entries_loaded = 1 WHERE library_id = ?1 AND playlist_id = ?2",
                    params![id, playlist.id],
                ).map_err(catalog_error)?;
            }
        }
        transaction.commit().map_err(catalog_error)?;
        Ok(id)
    }

    pub fn offline_opensubsonic_libraries(&self) -> Result<Vec<OfflineLibrary>, String> {
        let connection = self.connection()?;
        let mut statement = connection
            .prepare(
                "SELECT l.id, l.name, l.imported_at,
              (SELECT count(*) FROM offline_subsonic_tracks t WHERE t.library_id = l.id),
              (SELECT count(*) FROM offline_subsonic_playlists p WHERE p.library_id = l.id)
             FROM offline_subsonic_libraries l ORDER BY l.name COLLATE NOCASE, l.id",
            )
            .map_err(catalog_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok(OfflineLibrary {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    imported_at: row.get(2)?,
                    track_count: row.get(3)?,
                    playlist_count: row.get(4)?,
                })
            })
            .map_err(catalog_error)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(catalog_error)
    }

    pub fn offline_opensubsonic_playlists(
        &self,
        library_id: &str,
        offset: u32,
        limit: u32,
    ) -> Result<OfflinePage<OfflinePlaylist>, String> {
        let connection = self.connection()?;
        let total = connection
            .query_row(
                "SELECT count(*) FROM offline_subsonic_playlists WHERE library_id = ?1",
                [library_id],
                |row| row.get(0),
            )
            .map_err(catalog_error)?;
        let mut statement = connection
            .prepare(
                "SELECT p.playlist_id, p.name, p.declared_count, p.entries_loaded,
              (SELECT count(*) FROM offline_subsonic_entries e
               WHERE e.library_id = p.library_id AND e.playlist_id = p.playlist_id)
             FROM offline_subsonic_playlists p WHERE p.library_id = ?1
             ORDER BY p.name COLLATE NOCASE, p.playlist_id LIMIT ?2 OFFSET ?3",
            )
            .map_err(catalog_error)?;
        let rows = statement
            .query_map(
                params![library_id, limit.clamp(1, MAX_PAGE_SIZE), offset],
                |row| {
                    Ok(OfflinePlaylist {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        declared_count: row.get(2)?,
                        entries_loaded: row.get(3)?,
                        entry_count: row.get(4)?,
                    })
                },
            )
            .map_err(catalog_error)?;
        Ok(OfflinePage {
            items: rows.collect::<Result<Vec<_>, _>>().map_err(catalog_error)?,
            total,
        })
    }

    pub fn offline_opensubsonic_tracks(
        &self,
        library_id: Option<&str>,
        playlist_id: Option<&str>,
        search: &str,
        offset: u32,
        limit: u32,
    ) -> Result<OfflinePage<OfflineTrack>, String> {
        if search.chars().count() > 256 {
            return Err("Search must be 256 characters or fewer.".into());
        }
        if playlist_id.is_some() && library_id.is_none() {
            return Err("Choose a library before opening a playlist.".into());
        }
        let connection = self.connection()?;
        let (from, filter, order, columns, song_identity) = if playlist_id.is_some() {
            ("FROM offline_subsonic_entries e JOIN offline_subsonic_libraries l ON l.id = e.library_id
              LEFT JOIN offline_subsonic_tracks t ON t.library_id = e.library_id AND t.song_id = e.song_id",
             "e.library_id = ?1 AND e.playlist_id = ?2", "e.position",
             "l.id, l.name, e.song_id, t.title, t.artist, t.album, t.duration_ms, t.cover_art_id, e.position", "e.song_id")
        } else {
            ("FROM offline_subsonic_tracks t JOIN offline_subsonic_libraries l ON l.id = t.library_id",
             "(?1 IS NULL OR t.library_id = ?1) AND ?2 IS NULL", "coalesce(t.title, ''), l.name, t.song_id",
             "l.id, l.name, t.song_id, t.title, t.artist, t.album, t.duration_ms, t.cover_art_id, NULL", "t.song_id")
        };
        let predicate = format!("AND (?3 = '' OR instr(lower(coalesce(t.title, '') || ' ' || coalesce(t.artist, '') || ' ' ||
            coalesce(t.album, '') || ' ' || coalesce({song_identity}, '')), lower(?3)) > 0)");
        let total = connection
            .query_row(
                &format!("SELECT count(*) {from} WHERE {filter} {predicate}"),
                params![library_id, playlist_id, search.trim()],
                |row| row.get(0),
            )
            .map_err(catalog_error)?;
        let mut statement = connection.prepare(
            &format!("SELECT {columns} {from} WHERE {filter} {predicate} ORDER BY {order} LIMIT ?4 OFFSET ?5"),
        ).map_err(catalog_error)?;
        let rows = statement
            .query_map(
                params![
                    library_id,
                    playlist_id,
                    search.trim(),
                    limit.clamp(1, MAX_PAGE_SIZE),
                    offset
                ],
                |row| {
                    Ok(OfflineTrack {
                        library_id: row.get(0)?,
                        library_name: row.get(1)?,
                        song_id: row.get(2)?,
                        title: row.get(3)?,
                        artist: row.get(4)?,
                        album: row.get(5)?,
                        duration_ms: row.get(6)?,
                        cover_art_id: row.get(7)?,
                        position: row.get(8)?,
                    })
                },
            )
            .map_err(catalog_error)?;
        Ok(OfflinePage {
            items: rows.collect::<Result<Vec<_>, _>>().map_err(catalog_error)?,
            total,
        })
    }

    pub fn remove_offline_opensubsonic_library(&self, id: &str) -> Result<(), String> {
        let changed = self
            .connection()?
            .execute("DELETE FROM offline_subsonic_libraries WHERE id = ?1", [id])
            .map_err(catalog_error)?;
        if changed == 0 {
            return Err("This offline library no longer exists.".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod staged_review_tests {
    use super::*;

    #[test]
    fn preview_keeps_playlist_order_duplicates_and_missing_references() {
        let json = r#"{"subsonic-response":{"status":"ok","type":"Demo server","playlist":{"id":"p1","name":"Road set","songCount":4,"entry":[{"id":"s1","title":"First","artist":"A"},{"id":"s1","title":"First","artist":"A"},{},{"id":"v1","title":"Video","isVideo":true}]}}}"#;
        let imported = opensubsonic::parse_offline(json).unwrap();
        let prepared = PreparedOfflineImport {
            identity: "fixture".into(),
            name: "snapshot".into(),
            imported,
            source_path: std::path::PathBuf::new(),
            source_digest: [0; 32],
        };
        let preview = prepared.preview(0, 50);
        assert_eq!(preview.server_type.as_deref(), Some("Demo server"));
        assert_eq!(preview.rows.len(), 4);
        assert_eq!(preview.rows[0].position, 0);
        assert_eq!(preview.rows[1].position, 1);
        assert!(preview.rows[1].duplicate);
        assert_eq!(preview.rows[2].id, None);
        assert!(preview.rows[2]
            .issue
            .as_deref()
            .unwrap()
            .contains("no song ID"));
        assert!(preview.rows[3].issue.as_deref().unwrap().contains("video"));
    }

    #[test]
    fn preview_paginates_without_changing_source_positions() {
        let json = r#"{"subsonic-response":{"status":"ok","playlist":{"id":"p1","name":"Set","songCount":2,"entry":[{"id":"s1","title":"One"},{"id":"s2","title":"Two"}]}}}"#;
        let prepared = PreparedOfflineImport {
            identity: "fixture".into(),
            name: "snapshot".into(),
            imported: opensubsonic::parse_offline(json).unwrap(),
            source_path: std::path::PathBuf::new(),
            source_digest: [0; 32],
        };
        let page = prepared.preview(1, 1);
        assert_eq!(page.total, 2);
        assert_eq!(page.rows[0].position, 1);
        assert_eq!(page.rows[0].title.as_deref(), Some("Two"));
    }
}
