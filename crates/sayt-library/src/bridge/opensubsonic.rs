//! Import user-selected OpenSubsonic JSON responses as metadata only.

use std::collections::HashMap;

use serde_json::Value;

use super::{identity_hash, SourcePlaylist, SourceTrack};

const MAX_SONGS: usize = 200_000;

fn text(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)?
        .as_str()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

pub(super) fn server_type(json: &str) -> Option<String> {
    let root: Value = serde_json::from_str(json).ok()?;
    text(root.get("subsonic-response")?, "type")
}

pub(super) fn parse(json: &str) -> Result<Vec<SourcePlaylist>, String> {
    let root: Value = serde_json::from_str(json)
        .map_err(|_| "Choose an OpenSubsonic JSON response.".to_string())?;
    let response = root
        .get("subsonic-response")
        .ok_or("The JSON has no subsonic-response object.")?;
    if response.get("status").and_then(Value::as_str) != Some("ok") {
        return Err("The OpenSubsonic response did not report success.".into());
    }

    let (key, name, songs): (String, String, Vec<&Value>) =
        if let Some(playlist) = response.get("playlist") {
            let id = text(playlist, "id").ok_or("The playlist has no ID.")?;
            let name = text(playlist, "name").ok_or("The playlist has no name.")?;
            let entries = match playlist.get("entry") {
                Some(value) => value
                    .as_array()
                    .ok_or("The playlist entries are invalid.")?,
                None if playlist.get("songCount").and_then(Value::as_u64) == Some(0) => {
                    return Ok(vec![SourcePlaylist {
                        smart: None,
                        key: format!("playlist:{id}"),
                        legacy_key: None,
                        name,
                        items: Vec::new(),
                    }]);
                }
                None => return Err("The playlist has no entries.".into()),
            };
            (format!("playlist:{id}"), name, entries.iter().collect())
        } else if let Some(song) = response.get("song") {
            let id = text(song, "id").ok_or("The song has no ID.")?;
            (format!("song:{id}"), "OpenSubsonic song".into(), vec![song])
        } else if let Some(search) = response.get("searchResult3") {
            let songs = search
                .get("song")
                .and_then(Value::as_array)
                .ok_or("The search response contains no songs.")?;
            (
                "search-result".into(),
                "OpenSubsonic search results".into(),
                songs.iter().collect(),
            )
        } else {
            return Err("Choose a getPlaylist, getSong or search3 JSON response.".into());
        };
    if songs.len() > MAX_SONGS {
        return Err("The OpenSubsonic response contains too many songs.".into());
    }
    let mut occurrences = HashMap::<String, usize>::new();
    let mut items = Vec::with_capacity(songs.len());
    for (position, song) in songs.into_iter().enumerate() {
        let unsupported = song.get("isDir").and_then(Value::as_bool) == Some(true)
            || song.get("isVideo").and_then(Value::as_bool) == Some(true);
        let id = text(song, "id");
        let title = text(song, "title");
        if unsupported || id.is_none() || title.is_none() {
            let issue = if unsupported {
                "Unsupported OpenSubsonic media"
            } else {
                "Invalid OpenSubsonic entry"
            };
            let key = identity_hash(&["invalid", &position.to_string()]);
            items.push(SourceTrack {
                key: key.clone(),
                source_id: format!("invalid:{key}"),
                title: issue.into(),
                artist: None,
                album: None,
                duration_ms: None,
                isrc: None,
                location: None,
                artwork_url: None,
                source_url: None,
            });
            continue;
        }
        let id = id.expect("checked song ID");
        let title = title.expect("checked song title");
        let occurrence = occurrences.entry(id.clone()).or_default();
        let key = identity_hash(&[&id, &occurrence.to_string()]);
        *occurrence += 1;
        items.push(SourceTrack {
            artwork_url: None,
            source_url: None,
            key,
            source_id: format!("opensubsonic:{id}"),
            title,
            artist: text(song, "displayArtist").or_else(|| text(song, "artist")),
            album: text(song, "album"),
            duration_ms: song
                .get("duration")
                .and_then(Value::as_u64)
                .and_then(|seconds| seconds.checked_mul(1_000))
                .filter(|ms| *ms > 0 && *ms <= 86_400_000)
                .map(|ms| ms as i64),
            isrc: text(song, "isrc"),
            location: None,
        });
    }
    Ok(vec![SourcePlaylist {
        smart: None,
        key,
        legacy_key: None,
        name,
        items,
    }])
}

// Offline browsing keeps source references separate from playable local tracks.
pub(super) struct OfflineImport {
    pub server_type: Option<String>,
    pub tracks: Vec<OfflineSong>,
    pub playlists: Vec<OfflinePlaylist>,
}

pub(super) struct OfflineSong {
    pub id: String,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_ms: Option<i64>,
    pub cover_art_id: Option<String>,
}

pub(super) struct OfflinePlaylist {
    pub id: String,
    pub name: String,
    pub declared_count: Option<i64>,
    pub entries: Option<Vec<Option<String>>>,
    pub issues: Option<Vec<Option<String>>>,
}

fn source_id(value: &Value) -> Option<String> {
    value
        .get("id")?
        .as_str()
        .filter(|id| !id.trim().is_empty())
        .map(str::to_owned)
}

fn offline_song(value: &Value) -> Result<Option<OfflineSong>, String> {
    if value.get("isDir").and_then(Value::as_bool) == Some(true)
        || value.get("isVideo").and_then(Value::as_bool) == Some(true)
    {
        return Err("The response contains a directory or video instead of a song.".into());
    }
    let Some(id) = source_id(value) else {
        return Ok(None);
    };
    Ok(Some(OfflineSong {
        id,
        title: text(value, "title"),
        artist: text(value, "displayArtist").or_else(|| text(value, "artist")),
        album: text(value, "album"),
        duration_ms: value
            .get("duration")
            .and_then(Value::as_u64)
            .and_then(|seconds| seconds.checked_mul(1_000))
            .filter(|ms| *ms <= 86_400_000)
            .map(|ms| ms as i64),
        cover_art_id: text(value, "coverArt"),
    }))
}

pub(super) fn parse_offline(json: &str) -> Result<OfflineImport, String> {
    let root: Value = serde_json::from_str(json)
        .map_err(|_| "Choose a valid OpenSubsonic JSON response.".to_string())?;
    let response = root
        .get("subsonic-response")
        .and_then(Value::as_object)
        .ok_or("The JSON has no subsonic-response object.")?;
    if response.get("status").and_then(Value::as_str) != Some("ok") {
        return Err("The OpenSubsonic response did not report success.".into());
    }
    let mut imported = OfflineImport {
        server_type: response
            .get("type")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned),
        tracks: Vec::new(),
        playlists: Vec::new(),
    };
    if let Some(playlists) = response.get("playlists") {
        let object = playlists
            .as_object()
            .ok_or("The playlists object is invalid.")?;
        let rows = match object.get("playlist") {
            Some(value) => value
                .as_array()
                .ok_or("The playlist list is invalid.")?
                .as_slice(),
            None => &[],
        };
        if rows.len() > MAX_SONGS {
            return Err("The response contains too many playlists.".into());
        }
        for row in rows {
            imported.playlists.push(OfflinePlaylist {
                id: source_id(row).ok_or("A playlist has no string ID.")?,
                name: text(row, "name").ok_or("A playlist has no name.")?,
                declared_count: row
                    .get("songCount")
                    .and_then(Value::as_u64)
                    .and_then(|count| i64::try_from(count).ok()),
                entries: None,
                issues: None,
            });
        }
    } else if let Some(playlist) = response.get("playlist") {
        let id = source_id(playlist).ok_or("The playlist has no string ID.")?;
        let name = text(playlist, "name").ok_or("The playlist has no name.")?;
        let count = playlist
            .get("songCount")
            .and_then(Value::as_u64)
            .and_then(|count| i64::try_from(count).ok());
        let entries = match playlist.get("entry") {
            Some(value) => Some(
                value
                    .as_array()
                    .ok_or("The playlist entries are invalid.")?
                    .as_slice(),
            ),
            None if count == Some(0) => Some(&[][..]),
            None if count.is_none() => None,
            None => return Err("The playlist declares tracks but has no entries.".into()),
        };
        let references = if let Some(entries) = entries {
            if entries.len() > MAX_SONGS {
                return Err("The playlist contains too many entries.".into());
            }
            let mut references = Vec::with_capacity(entries.len());
            let mut issues = Vec::with_capacity(entries.len());
            for entry in entries {
                match offline_song(entry) {
                    Ok(Some(song)) => {
                        references.push(Some(song.id.clone()));
                        issues.push(None);
                        imported.tracks.push(song);
                    }
                    Ok(None) => {
                        references.push(None);
                        issues.push(Some("Entry has no song ID.".into()));
                    }
                    Err(issue) => {
                        references.push(None);
                        issues.push(Some(issue));
                    }
                }
            }
            Some((references, issues))
        } else {
            None
        };
        let (entries, issues) = references
            .map(|(references, issues)| (Some(references), Some(issues)))
            .unwrap_or((None, None));
        imported.playlists.push(OfflinePlaylist {
            id,
            name,
            declared_count: count,
            entries,
            issues,
        });
    } else if let Some(song) = response.get("song") {
        imported
            .tracks
            .push(offline_song(song)?.ok_or("The song has no string ID.")?);
    } else if let Some(search) = response.get("searchResult3") {
        let object = search
            .as_object()
            .ok_or("The search results are invalid.")?;
        let songs = match object.get("song") {
            Some(value) => value
                .as_array()
                .ok_or("The search songs are invalid.")?
                .as_slice(),
            None => &[],
        };
        if songs.len() > MAX_SONGS {
            return Err("The search contains too many songs.".into());
        }
        for song in songs {
            imported
                .tracks
                .push(offline_song(song)?.ok_or("A search result has no string ID.")?);
        }
    } else {
        return Err("Choose a getPlaylist, getPlaylists, getSong or search3 JSON response.".into());
    }
    Ok(imported)
}
