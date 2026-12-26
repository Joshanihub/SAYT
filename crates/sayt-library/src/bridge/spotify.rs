use std::collections::HashMap;

use serde_json::Value;

use super::{
    identity_hash, source_playlist_content_hash, unstable_playlist_key, SourcePlaylist, SourceTrack,
};

const MAX_PLAYLISTS: usize = 5_000;
const MAX_ENTRIES: usize = 200_000;

fn text(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
        .map(str::to_owned)
}

fn track_items(values: &[Value], library: bool) -> Vec<SourceTrack> {
    let mut occurrences = HashMap::<String, usize>::new();
    values
        .iter()
        .map(|entry| {
            let local = !library
                && entry.get("track").is_none_or(Value::is_null)
                && entry.get("localTrack").is_some_and(Value::is_object);
            let track = if library {
                entry
            } else {
                entry
                    .get("track")
                    .filter(|value| value.is_object())
                    .or_else(|| entry.get("localTrack").filter(|value| value.is_object()))
                    .unwrap_or(entry)
            };
            let title_key = if library {
                "track"
            } else if local {
                "name"
            } else {
                "trackName"
            };
            let artist_key = if library || local {
                "artist"
            } else {
                "artistName"
            };
            let album_key = if library || local {
                "album"
            } else {
                "albumName"
            };
            let title = text(track, title_key).unwrap_or_else(|| "Unavailable Spotify item".into());
            let artist = text(track, artist_key);
            let album = text(track, album_key);
            let source_id =
                text(track, if library { "uri" } else { "trackUri" }).unwrap_or_else(|| {
                    format!(
                        "metadata:{}",
                        identity_hash(&[
                            &title,
                            artist.as_deref().unwrap_or(""),
                            album.as_deref().unwrap_or(""),
                        ])
                    )
                });
            let occurrence = occurrences.entry(source_id.clone()).or_default();
            let key = identity_hash(&[&source_id, &occurrence.to_string()]);
            *occurrence += 1;
            SourceTrack {
                artwork_url: None,
                source_url: None,
                key,
                source_id,
                title,
                artist,
                album,
                duration_ms: track
                    .get("durationMs")
                    .and_then(Value::as_i64)
                    .filter(|ms| *ms > 0 && *ms <= 86_400_000),
                isrc: text(track, "isrc")
                    .or_else(|| track.get("external_ids").and_then(|ids| text(ids, "isrc"))),
                location: None,
            }
        })
        .collect()
}

/// Read Spotify account data's playlist and saved-track JSON exports.
pub(super) fn parse(json: &str) -> Result<Vec<SourcePlaylist>, String> {
    let root: Value = serde_json::from_str(json)
        .map_err(|_| "Choose a Spotify playlist or YourLibrary JSON export.")?;
    let mut playlists = Vec::new();
    let mut count = 0usize;
    if let Some(list) = root.get("playlists").and_then(Value::as_array) {
        if list.len() > MAX_PLAYLISTS {
            return Err("The Spotify export contains too many playlists.".into());
        }
        let mut names = HashMap::<String, usize>::new();
        let mut identical_occurrences = HashMap::<(String, String), usize>::new();
        for playlist in list {
            let name = text(playlist, "name").unwrap_or_else(|| "Untitled playlist".into());
            let entries = playlist
                .get("items")
                .and_then(Value::as_array)
                .ok_or("A Spotify playlist has no items list.")?;
            count += entries.len();
            if count > MAX_ENTRIES {
                return Err("The Spotify export contains too many entries.".into());
            }
            let occurrence = names.entry(name.clone()).or_default();
            let stable_key = text(playlist, "id");
            let has_stable_key = stable_key.is_some();
            let legacy_key = identity_hash(&[&name, &occurrence.to_string()]);
            *occurrence += 1;
            let items = track_items(entries, false);
            let key = if let Some(stable_key) = stable_key {
                stable_key
            } else {
                let scope = identity_hash(&[&name]);
                let content_hash = source_playlist_content_hash(&items);
                let identical_occurrence = identical_occurrences
                    .entry((scope.clone(), content_hash.clone()))
                    .or_default();
                let key = unstable_playlist_key(&scope, &content_hash, *identical_occurrence);
                *identical_occurrence += 1;
                key
            };
            playlists.push(SourcePlaylist {
                smart: None,
                key,
                legacy_key: (!has_stable_key).then_some(legacy_key),
                name,
                items,
            });
        }
    } else if let Some(tracks) = root.get("tracks").and_then(Value::as_array) {
        if tracks.len() > MAX_ENTRIES {
            return Err("The Spotify export contains too many saved tracks.".into());
        }
        playlists.push(SourcePlaylist {
            smart: None,
            key: "saved-tracks".into(),
            legacy_key: None,
            name: "Spotify saved tracks".into(),
            items: track_items(tracks, true),
        });
    } else {
        return Err("This Spotify JSON has no playlists or saved tracks.".into());
    }
    if playlists.is_empty() {
        return Err("No playlists were found in the Spotify export.".into());
    }
    Ok(playlists)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_playlist_and_saved_tracks_without_claiming_playback() {
        let json = r#"{"playlists":[{"name":"Set","items":[
          {"track":{"trackName":"One","artistName":"Artist","albumName":"Album","trackUri":"spotify:track:1"}},
          {"track":{"trackName":"One","artistName":"Artist","trackUri":"spotify:track:1"}},
          {"track":null}]}]}"#;
        let playlists = parse(json).unwrap();
        assert_eq!(playlists[0].name, "Set");
        let items = &playlists[0].items;
        assert_eq!(items[0].source_id, "spotify:track:1");
        assert_ne!(items[0].key, items[1].key);
        assert_eq!(items[2].title, "Unavailable Spotify item");
        assert!(items[0].location.is_none());
        let saved =
            parse(r#"{"tracks":[{"track":"One","artist":"Artist","uri":"spotify:track:1"}]}"#)
                .unwrap();
        assert_eq!(saved[0].items[0].title, "One");
        assert!(parse(r#"{"albums":[]}"#).is_err());
        assert!(parse("{").is_err());
    }

    #[test]
    fn retains_metadata_from_spotify_local_track_entries() {
        let playlists = parse(r#"{"playlists":[{"name":"Local","items":[
            {"track":null,"localTrack":{"name":"A local track","artist":"Local artist","album":"Local album"}}
        ]}]}"#).unwrap();
        let item = &playlists[0].items[0];
        assert_eq!(item.title, "A local track");
        assert_eq!(item.artist.as_deref(), Some("Local artist"));
        assert_eq!(item.album.as_deref(), Some("Local album"));
    }

    #[test]
    fn same_name_playlists_without_provider_ids_follow_contents_when_reordered() {
        let parse_order = |first: &str, second: &str| {
            parse(&format!(
                r#"{{"playlists":[
                  {{"name":"Set","items":[{{"track":{{"trackUri":"spotify:track:{first}"}}}}]}},
                  {{"name":"Set","items":[{{"track":{{"trackUri":"spotify:track:{second}"}}}}]}}
                ]}}"#
            ))
            .unwrap()
        };
        let initial = parse_order("one", "two");
        let reordered = parse_order("two", "one");
        let initial_by_track: HashMap<_, _> = initial
            .iter()
            .map(|playlist| (playlist.items[0].source_id.as_str(), playlist.key.as_str()))
            .collect();
        for playlist in reordered {
            assert_eq!(
                initial_by_track.get(playlist.items[0].source_id.as_str()),
                Some(&playlist.key.as_str())
            );
        }
    }
}
