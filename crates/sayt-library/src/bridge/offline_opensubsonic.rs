//! Persistent offline OpenSubsonic metadata, independent of playable tracks.

use std::{fs::File, io::Read, path::Path};

use rusqlite::params;
use serde::Serialize;

use super::{
    identity_hash, normalized_path, opensubsonic, LibraryCatalog, MAX_EXPORT_BYTES, MAX_PAGE_SIZE,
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

impl LibraryCatalog {
    pub fn import_offline_opensubsonic(
        &self,
        path: &Path,
        library_id: Option<&str>,
    ) -> Result<String, String> {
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
            identity_hash(&[
                "offline-opensubsonic",
                &normalized_path(&canonical.to_string_lossy()),
            ])
        };
        let name = canonical
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or("OpenSubsonic import");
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
