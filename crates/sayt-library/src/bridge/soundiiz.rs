//! Import Soundiiz's documented TIDAL metadata exports without accessing TIDAL.
use std::{fs::File, io::Read, path::Path};

use rusqlite::params;
use serde::Serialize;
use serde_json::{Map, Value};

use super::{
    identity_hash, normalized_path, selected_file_digest, source_bytes_digest, youtube::csv_rows,
    LibraryCatalog, SourcePlaylist, SourceTrack, MAX_EXPORT_BYTES, MAX_PAGE_SIZE,
};
use crate::unix_time_millis;

const MAX_ENTITIES: usize = 200_000;

struct Entity {
    id: String,
    name: Option<String>,
    artist: Option<String>,
    album: Option<String>,
    isrc: Option<String>,
    duration_ms: Option<i64>,
    url: Option<String>,
    artwork: Option<String>,
    extra: String,
    related: Vec<(String, String, Option<String>)>,
}

pub struct PreparedSoundiizCollection {
    identity: String,
    file_name: String,
    name: String,
    kind: String,
    entities: Vec<Entity>,
    source_path: std::path::PathBuf,
    source_digest: [u8; 32],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundiizCollectionPreview {
    pub name: String,
    pub kind: String,
    pub total: usize,
    pub rows: Vec<SoundiizReviewRow>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundiizReviewRow {
    pub name: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub isrc: Option<String>,
    pub duplicate: bool,
}
impl PreparedSoundiizCollection {
    pub fn preview(&self, offset: usize, limit: usize) -> SoundiizCollectionPreview {
        let mut seen = std::collections::HashSet::new();
        let rows = self
            .entities
            .iter()
            .enumerate()
            .filter_map(|(index, entity)| {
                let duplicate = !seen.insert(entity.id.as_str());
                (index >= offset
                    && index < offset.saturating_add(limit.clamp(1, MAX_PAGE_SIZE as usize)))
                .then(|| SoundiizReviewRow {
                    name: entity.name.clone(),
                    artist: entity.artist.clone(),
                    album: entity.album.clone(),
                    isrc: entity.isrc.clone(),
                    duplicate,
                })
            })
            .collect();
        SoundiizCollectionPreview {
            name: self.name.clone(),
            kind: self.kind.clone(),
            total: self.entities.len(),
            rows,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceCollection {
    pub id: String,
    pub provider: String,
    pub kind: String,
    pub name: String,
    pub file_name: String,
    pub imported_at: i64,
    pub member_count: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelatedEntity {
    pub kind: String,
    pub source_id: String,
    pub name: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionMember {
    pub source_id: String,
    pub name: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub isrc: Option<String>,
    pub duration_ms: Option<i64>,
    pub source_url: Option<String>,
    pub artwork_url: Option<String>,
    pub extra_json: Option<String>,
    pub related: Vec<RelatedEntity>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionPage {
    pub items: Vec<CollectionMember>,
    pub total: u32,
}

fn field(value: &Value, key: &str) -> Option<String> {
    match value.get(key)? {
        Value::String(text) if !text.trim().is_empty() => Some(text.clone()),
        Value::Number(number) if number.is_u64() || number.is_i64() => Some(number.to_string()),
        _ => None,
    }
}

fn parse(text: &str, kind: &str) -> Result<Vec<Entity>, String> {
    let singular = match kind {
        "playlist" | "tracks" => "track",
        "albums" => "album",
        "artists" => "artist",
        _ => return Err("Choose a Soundiiz playlist, tracks, albums or artists export.".into()),
    };
    let rows: Vec<Value> = if text.trim_start().starts_with('[') {
        serde_json::from_str(text).map_err(|_| "Choose a valid Soundiiz JSON array.")?
    } else {
        let rows = csv_rows(text)?;
        let (header, rows) = rows.split_first().ok_or("The Soundiiz CSV is empty.")?;
        let id_column = match singular {
            "track" => "trackid",
            "album" => "albumid",
            _ => "artistid",
        };
        let headers: Vec<String> = header
            .iter()
            .map(|name| name.trim().to_ascii_lowercase())
            .collect();
        if !headers.iter().any(|name| name == "platform")
            || !headers.iter().any(|name| name == id_column)
        {
            return Err(format!(
                "This Soundiiz CSV needs platform and {id_column} columns for the selected export."
            ));
        }
        rows.iter()
            .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
            .map(|row| {
                let mut object = Map::new();
                for (key, value) in headers.iter().zip(row) {
                    if !value.trim().is_empty() {
                        object.insert(key.clone(), Value::String(value.trim().to_owned()));
                    }
                }
                object.insert(
                    "id".into(),
                    object.get(id_column).cloned().unwrap_or(Value::Null),
                );
                Value::Object(object)
            })
            .collect()
    };
    if rows.is_empty() || rows.len() > MAX_ENTITIES {
        return Err("The Soundiiz export is empty or exceeds 200,000 entries.".into());
    }
    let mut entities = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        if !field(row, "platform").is_some_and(|platform| platform.eq_ignore_ascii_case("tidal")) {
            return Err(format!(
                "Soundiiz entry {} is not marked as TIDAL.",
                index + 1
            ));
        }
        if field(row, "type").is_some_and(|value| !value.eq_ignore_ascii_case(singular)) {
            return Err(format!("Soundiiz entry {} is not a {singular}.", index + 1));
        }
        let id = field(row, "id")
            .or_else(|| {
                field(
                    row,
                    match singular {
                        "track" => "trackId",
                        "album" => "albumId",
                        _ => "artistId",
                    },
                )
            })
            .or_else(|| {
                field(
                    row,
                    match singular {
                        "track" => "trackid",
                        "album" => "albumid",
                        _ => "artistid",
                    },
                )
            })
            .ok_or_else(|| format!("Soundiiz entry {} has no source ID.", index + 1))?;
        let name = field(
            row,
            if singular == "artist" {
                "name"
            } else {
                "title"
            },
        );
        let duration_ms = field(row, "duration")
            .and_then(|seconds| seconds.parse::<u64>().ok())
            .and_then(|seconds| seconds.checked_mul(1000))
            .filter(|ms| *ms <= 86_400_000)
            .map(|ms| ms as i64);
        let mut extra = Map::new();
        for key in [
            "upc",
            "nbTracks",
            "nbtracks",
            "releaseDate",
            "releasedDate",
            "releaseddate",
            "fans",
            "nbFans",
            "nbfans",
            "genres",
            "addedDate",
            "addeddate",
            "addedBy",
            "addedby",
            "artistLink",
            "artistlink",
            "albumLink",
            "albumlink",
        ] {
            if let Some(value) = row.get(key) {
                extra.insert(key.into(), value.clone());
            }
        }
        let mut related = Vec::new();
        for (related_kind, keys, related_name) in [
            ("album", ["albumId", "albumid"], field(row, "album")),
            ("artist", ["artistId", "artistid"], field(row, "artist")),
        ] {
            if related_kind == singular {
                continue;
            }
            if let Some(related_id) = field(row, keys[0]).or_else(|| field(row, keys[1])) {
                related.push((related_kind.to_owned(), related_id, related_name));
            }
        }
        entities.push(Entity {
            id,
            name,
            artist: field(row, "artist"),
            album: field(row, "album"),
            isrc: field(row, "isrc"),
            duration_ms,
            url: field(row, "url")
                .or_else(|| field(row, "trackLink"))
                .or_else(|| field(row, "albumLink"))
                .or_else(|| field(row, "artistLink")),
            artwork: field(row, "picture"),
            extra: Value::Object(extra).to_string(),
            related,
        });
    }
    Ok(entities)
}

fn db_error(error: rusqlite::Error) -> String {
    format!("Could not update the Bridge source catalog: {error}")
}

pub(super) fn parse_playlist(text: &str) -> Result<Vec<SourcePlaylist>, String> {
    let entities = parse(text, "playlist")?;
    let mut occurrences = std::collections::HashMap::<String, usize>::new();
    let mut tracks = Vec::with_capacity(entities.len());
    for entity in entities {
        let source_id = format!("tidal:track:{}", entity.id);
        let occurrence = occurrences.entry(source_id.clone()).or_default();
        let key = identity_hash(&[&source_id, &occurrence.to_string()]);
        *occurrence += 1;
        tracks.push(SourceTrack {
            key,
            source_id,
            title: entity
                .name
                .unwrap_or_else(|| "Unavailable TIDAL track".into()),
            artist: entity.artist,
            album: entity.album,
            duration_ms: entity.duration_ms,
            isrc: entity.isrc,
            location: None,
            artwork_url: entity.artwork,
            source_url: entity.url,
        });
    }
    Ok(vec![SourcePlaylist {
        key: "playlist".into(),
        legacy_key: None,
        name: "Soundiiz playlist".into(),
        items: tracks,
        smart: None,
    }])
}

impl LibraryCatalog {
    pub fn import_soundiiz_tidal(&self, path: &Path, kind: &str) -> Result<(u32, u32), String> {
        if kind == "playlist" {
            let summary =
                self.commit_bridge_import(self.prepare_bridge_import(path, "soundiiz tidal")?)?;
            return Ok((summary.playlists, summary.entries));
        }
        self.commit_soundiiz_collection(self.prepare_soundiiz_collection(path, kind)?)
    }

    pub fn prepare_soundiiz_collection(
        &self,
        path: &Path,
        kind: &str,
    ) -> Result<PreparedSoundiizCollection, String> {
        if !matches!(kind, "tracks" | "albums" | "artists") {
            return Err("Choose a Soundiiz collection type.".into());
        }
        let canonical = path
            .canonicalize()
            .map_err(|_| "The selected Soundiiz file is unavailable.")?;
        let mut bytes = Vec::new();
        File::open(&canonical)
            .map_err(|_| "Could not open the Soundiiz file.")?
            .take(MAX_EXPORT_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "Could not read the Soundiiz file.")?;
        if bytes.len() as u64 > MAX_EXPORT_BYTES {
            return Err("The Soundiiz export exceeds 32 MiB.".into());
        }
        let text = std::str::from_utf8(&bytes).map_err(|_| "Export Soundiiz data as UTF-8.")?;
        let entities = parse(text.trim_start_matches('\u{feff}'), kind)?;
        let identity = normalized_path(&canonical.to_string_lossy());
        let file_name = canonical
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Soundiiz export");
        let name = canonical
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or("Soundiiz export");
        Ok(PreparedSoundiizCollection {
            identity,
            file_name: file_name.into(),
            name: name.into(),
            kind: kind.into(),
            entities,
            source_path: canonical,
            source_digest: source_bytes_digest(&bytes),
        })
    }

    pub fn commit_soundiiz_collection(
        &self,
        prepared: PreparedSoundiizCollection,
    ) -> Result<(u32, u32), String> {
        let PreparedSoundiizCollection {
            identity,
            file_name,
            name,
            kind,
            entities,
            source_path,
            source_digest,
        } = prepared;
        if selected_file_digest(&source_path, "Soundiiz")? != source_digest {
            return Err(
                "The Soundiiz export changed after review. Select it again before confirming."
                    .into(),
            );
        }
        let count = entities.len() as u32;
        let kind = kind.as_str();
        let entity_kind = match kind {
            "tracks" => "track",
            "albums" => "album",
            "artists" => "artist",
            _ => unreachable!(),
        };
        let collection_id = identity_hash(&["soundiiz tidal", &identity, kind]);
        let mut connection = self.connection()?;
        let transaction = connection.transaction().map_err(db_error)?;
        transaction.execute(
            "INSERT INTO bridge_source_collections(id, provider, file_identity, file_name, kind, source_name, imported_at)
             VALUES (?1, 'tidal', ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET imported_at = excluded.imported_at, file_name = excluded.file_name",
            params![collection_id, identity, file_name, kind, name, unix_time_millis()],
        ).map_err(db_error)?;
        transaction
            .execute(
                "DELETE FROM bridge_source_members WHERE collection_id = ?1",
                [&collection_id],
            )
            .map_err(db_error)?;
        for (position, entity) in entities.into_iter().enumerate() {
            transaction.execute(
                "INSERT INTO bridge_source_entities(provider, kind, source_id, name, artist, album, isrc, duration_ms, source_url, artwork_url, extra_json)
                 VALUES ('tidal', ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT(provider, kind, source_id) DO UPDATE SET name = coalesce(excluded.name, name),
                   artist = coalesce(excluded.artist, artist), album = coalesce(excluded.album, album),
                   isrc = coalesce(excluded.isrc, isrc), duration_ms = coalesce(excluded.duration_ms, duration_ms),
                   source_url = coalesce(excluded.source_url, source_url), artwork_url = coalesce(excluded.artwork_url, artwork_url),
                   extra_json = excluded.extra_json",
                params![entity_kind, entity.id, entity.name, entity.artist, entity.album, entity.isrc,
                    entity.duration_ms, entity.url, entity.artwork, entity.extra],
            ).map_err(db_error)?;
            transaction.execute(
                "INSERT INTO bridge_source_members(collection_id, position, provider, kind, source_id)
                 VALUES (?1, ?2, 'tidal', ?3, ?4)",
                params![collection_id, position as i64, entity_kind, entity.id],
            ).map_err(db_error)?;
            transaction.execute(
                "DELETE FROM bridge_source_relations WHERE provider = 'tidal' AND from_kind = ?1 AND from_id = ?2",
                params![entity_kind, entity.id],
            ).map_err(db_error)?;
            for (related_kind, related_id, related_name) in entity.related {
                transaction.execute(
                    "INSERT INTO bridge_source_entities(provider, kind, source_id, name) VALUES ('tidal', ?1, ?2, ?3)
                     ON CONFLICT(provider, kind, source_id) DO UPDATE SET name = coalesce(excluded.name, name)",
                    params![related_kind, related_id, related_name],
                ).map_err(db_error)?;
                transaction.execute(
                    "INSERT OR IGNORE INTO bridge_source_relations(provider, from_kind, from_id, to_kind, to_id)
                     VALUES ('tidal', ?1, ?2, ?3, ?4)",
                    params![entity_kind, entity.id, related_kind, related_id],
                ).map_err(db_error)?;
            }
        }
        transaction.commit().map_err(db_error)?;
        Ok((0, count))
    }

    pub fn bridge_source_collections(&self) -> Result<Vec<SourceCollection>, String> {
        let connection = self.connection()?;
        let mut statement = connection.prepare(
            "SELECT c.id, c.provider, c.kind, coalesce(c.local_name, c.source_name), c.file_name, c.imported_at,
              (SELECT count(*) FROM bridge_source_members m WHERE m.collection_id = c.id)
             FROM bridge_source_collections c ORDER BY c.kind, coalesce(c.local_name, c.source_name), c.id"
        ).map_err(db_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok(SourceCollection {
                    id: row.get(0)?,
                    provider: row.get(1)?,
                    kind: row.get(2)?,
                    name: row.get(3)?,
                    file_name: row.get(4)?,
                    imported_at: row.get(5)?,
                    member_count: row.get(6)?,
                })
            })
            .map_err(db_error)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(db_error)
    }

    pub fn bridge_source_members(
        &self,
        id: &str,
        search: &str,
        offset: u32,
        limit: u32,
    ) -> Result<CollectionPage, String> {
        if search.chars().count() > 256 {
            return Err("Search must be 256 characters or fewer.".into());
        }
        let connection = self.connection()?;
        let from = "FROM bridge_source_members m JOIN bridge_source_entities e
            ON e.provider = m.provider AND e.kind = m.kind AND e.source_id = m.source_id
            WHERE m.collection_id = ?1 AND (?2 = '' OR instr(lower(coalesce(e.name, '') || ' ' ||
              coalesce(e.artist, '') || ' ' || coalesce(e.album, '') || ' ' || e.source_id), lower(?2)) > 0)";
        let total = connection
            .query_row(
                &format!("SELECT count(*) {from}"),
                params![id, search.trim()],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let mut statement = connection.prepare(&format!(
            "SELECT e.source_id, e.name, e.artist, e.album, e.isrc, e.duration_ms, e.source_url, e.artwork_url, e.extra_json,
             e.provider, e.kind {from} ORDER BY m.position LIMIT ?3 OFFSET ?4"
        )).map_err(db_error)?;
        let rows = statement
            .query_map(
                params![id, search.trim(), limit.clamp(1, MAX_PAGE_SIZE), offset],
                |row| {
                    Ok((
                        CollectionMember {
                            source_id: row.get(0)?,
                            name: row.get(1)?,
                            artist: row.get(2)?,
                            album: row.get(3)?,
                            isrc: row.get(4)?,
                            duration_ms: row.get(5)?,
                            source_url: row.get(6)?,
                            artwork_url: row.get(7)?,
                            extra_json: row.get(8)?,
                            related: Vec::new(),
                        },
                        row.get::<_, String>(9)?,
                        row.get::<_, String>(10)?,
                    ))
                },
            )
            .map_err(db_error)?;
        let mut items = Vec::new();
        for row in rows {
            let (mut member, provider, kind) = row.map_err(db_error)?;
            let mut related = connection.prepare(
                "SELECT r.to_kind, r.to_id, e.name FROM bridge_source_relations r
                 LEFT JOIN bridge_source_entities e ON e.provider = r.provider AND e.kind = r.to_kind AND e.source_id = r.to_id
                 WHERE r.provider = ?1 AND r.from_kind = ?2 AND r.from_id = ?3 ORDER BY r.to_kind, r.to_id"
            ).map_err(db_error)?;
            let relations = related
                .query_map(params![provider, kind, member.source_id], |row| {
                    Ok(RelatedEntity {
                        kind: row.get(0)?,
                        source_id: row.get(1)?,
                        name: row.get(2)?,
                    })
                })
                .map_err(db_error)?;
            member.related = relations.collect::<Result<Vec<_>, _>>().map_err(db_error)?;
            items.push(member);
        }
        Ok(CollectionPage { items, total })
    }

    pub fn rename_bridge_source_collection(&self, id: &str, name: &str) -> Result<(), String> {
        let name = crate::validate_collection_name(name)?;
        let changed = self
            .connection()?
            .execute(
                "UPDATE bridge_source_collections SET local_name = ?2 WHERE id = ?1",
                params![id, name],
            )
            .map_err(db_error)?;
        if changed == 0 {
            return Err("This source collection no longer exists.".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_soundiiz_tracks_and_distinguishes_collection_kinds() {
        let csv = "title,artist,album,isrc,platform,trackId,duration\nExample,Artist,Album,TEST,tidal,123,42\n";
        let rows = parse(csv, "tracks").unwrap();
        assert_eq!(rows[0].id, "123");
        assert_eq!(rows[0].duration_ms, Some(42_000));
        assert!(parse(csv, "albums").is_err());
        let artists = r#"[{"platform":"tidal","type":"artist","id":"a1","name":"Example"}]"#;
        assert_eq!(
            parse(artists, "artists").unwrap()[0].name.as_deref(),
            Some("Example")
        );
        assert!(parse(artists, "tracks").is_err());
        assert!(parse(
            r#"[{"platform":"spotify","type":"artist","id":"a1"}]"#,
            "artists"
        )
        .is_err());
    }

    #[test]
    fn soundiiz_playlist_preview_keeps_duplicates_and_source_order() {
        let json = r#"[{"platform":"tidal","type":"track","id":"a","title":"First","artist":"Singer","album":"Album","isrc":"ID1"},{"platform":"tidal","type":"track","id":"a","title":"First","artist":"Singer","album":"Album","isrc":"ID1"},{"platform":"tidal","type":"track","id":"b","title":"Second"}]"#;
        let playlists = parse_playlist(json).unwrap();
        assert_eq!(playlists[0].items[0].title, "First");
        assert_eq!(playlists[0].items[2].title, "Second");
        assert_ne!(playlists[0].items[0].key, playlists[0].items[1].key);
        assert_eq!(playlists[0].items[0].isrc.as_deref(), Some("ID1"));
    }

    #[test]
    fn soundiiz_collection_review_reports_duplicate_ids_and_unknown_fields() {
        let json = r#"[{"platform":"tidal","type":"track","id":"a","title":"First"},{"platform":"tidal","type":"track","id":"a","title":"First"}]"#;
        let entities = parse(json, "tracks").unwrap();
        let prepared = PreparedSoundiizCollection {
            identity: "test".into(),
            file_name: "test.json".into(),
            name: "Test".into(),
            kind: "tracks".into(),
            entities,
            source_path: std::path::PathBuf::new(),
            source_digest: [0; 32],
        };
        let preview = prepared.preview(0, 50);
        assert_eq!(preview.total, 2);
        assert!(!preview.rows[0].duplicate);
        assert!(preview.rows[1].duplicate);
        assert_eq!(preview.rows[0].name.as_deref(), Some("First"));
        assert_eq!(preview.rows[0].artist, None);
    }
}
