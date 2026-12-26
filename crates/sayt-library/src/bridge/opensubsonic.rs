//! Import user-selected OpenSubsonic JSON responses as metadata only.

use std::collections::HashMap;

use serde_json::Value;

use super::{identity_hash, SourcePlaylist, SourceTrack};

const MAX_SONGS: usize = 200_000;

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key)?.as_str().map(str::trim)
        .filter(|text| !text.is_empty()).map(str::to_owned)
}

pub(super) fn parse(json: &str) -> Result<Vec<SourcePlaylist>, String> {
    let root: Value = serde_json::from_str(json)
        .map_err(|_| "Choose an OpenSubsonic JSON response.".to_string())?;
    let response = root.get("subsonic-response")
        .ok_or("The JSON has no subsonic-response object.")?;
    if response.get("status").and_then(Value::as_str) != Some("ok") {
        return Err("The OpenSubsonic response did not report success.".into());
    }

    let (key, name, songs): (String, String, Vec<&Value>) =
        if let Some(playlist) = response.get("playlist") {
            let id = text(playlist, "id").ok_or("The playlist has no ID.")?;
            let name = text(playlist, "name").ok_or("The playlist has no name.")?;
            let entries = match playlist.get("entry") {
                Some(value) => value.as_array().ok_or("The playlist entries are invalid.")?,
                None if playlist.get("songCount").and_then(Value::as_u64) == Some(0) => {
                    return Ok(vec![SourcePlaylist {
                        key: format!("playlist:{id}"), legacy_key: None, name, items: Vec::new(),
                    }]);
                }
                None => return Err("The playlist has no entries.".into()),
            };
            (format!("playlist:{id}"), name, entries.iter().collect())
        } else if let Some(song) = response.get("song") {
            let id = text(song, "id").ok_or("The song has no ID.")?;
            (format!("song:{id}"), "OpenSubsonic song".into(), vec![song])
        } else if let Some(search) = response.get("searchResult3") {
            let songs = search.get("song").and_then(Value::as_array)
                .ok_or("The search response contains no songs.")?;
            ("search-result".into(), "OpenSubsonic search results".into(), songs.iter().collect())
        } else {
            return Err("Choose a getPlaylist, getSong or search3 JSON response.".into());
        };
    if songs.len() > MAX_SONGS {
        return Err("The OpenSubsonic response contains too many songs.".into());
    }
    let mut occurrences = HashMap::<String, usize>::new();
    let mut items = Vec::with_capacity(songs.len());
    for song in songs {
        if song.get("isDir").and_then(Value::as_bool) == Some(true)
            || song.get("isVideo").and_then(Value::as_bool) == Some(true)
        {
            return Err("The response contains a directory or video instead of a song.".into());
        }
        let id = text(song, "id").ok_or("An OpenSubsonic song has no ID.")?;
        let title = text(song, "title").ok_or("An OpenSubsonic song has no title.")?;
        let occurrence = occurrences.entry(id.clone()).or_default();
        let key = identity_hash(&[&id, &occurrence.to_string()]);
        *occurrence += 1;
        items.push(SourceTrack {
            key,
            source_id: format!("opensubsonic:{id}"),
            title,
            artist: text(song, "displayArtist").or_else(|| text(song, "artist")),
            album: text(song, "album"),
            duration_ms: song.get("duration").and_then(Value::as_u64)
                .and_then(|seconds| seconds.checked_mul(1_000))
                .filter(|ms| *ms > 0 && *ms <= 86_400_000).map(|ms| ms as i64),
            isrc: None,
            location: None,
        });
    }
    Ok(vec![SourcePlaylist { key, legacy_key: None, name, items }])
}
