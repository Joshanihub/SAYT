use std::{collections::HashMap, io::Cursor};

use plist::{Dictionary, Value};

use super::{identity_hash, SourcePlaylist, SourceTrack};

const MAX_TRACKS: usize = 100_000;
const MAX_PLAYLISTS: usize = 5_000;
const MAX_ENTRIES: usize = 200_000;

fn text(dict: &Dictionary, key: &str) -> Option<String> {
    dict.get(key)
        .and_then(Value::as_string)
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned)
}

fn number(value: &Value) -> Option<u64> {
    value
        .as_unsigned_integer()
        .or_else(|| value.as_string()?.parse().ok())
}

struct AppleTrack {
    id: String,
    title: String,
    artist: Option<String>,
    album: Option<String>,
    duration_ms: Option<i64>,
    location: Option<String>,
}

fn items(references: &[String], tracks: &HashMap<String, AppleTrack>) -> Vec<SourceTrack> {
    let mut occurrences = HashMap::<String, usize>::new();
    references
        .iter()
        .map(|reference| {
            let track = tracks.get(reference);
            let source_id = track.map(|track| track.id.as_str()).unwrap_or(reference);
            let occurrence = occurrences.entry(source_id.to_owned()).or_default();
            let key = identity_hash(&[source_id, &occurrence.to_string()]);
            *occurrence += 1;
            SourceTrack {
                artwork_url: None,
                source_url: None,
                key,
                source_id: source_id.to_owned(),
                title: track
                    .map(|track| track.title.clone())
                    .unwrap_or_else(|| "Unlisted track".into()),
                artist: track.and_then(|track| track.artist.clone()),
                album: track.and_then(|track| track.album.clone()),
                duration_ms: track.and_then(|track| track.duration_ms),
                isrc: None,
                location: track.and_then(|track| track.location.clone()),
            }
        })
        .collect()
}

/// Read the XML property list exported by Music or iTunes.
pub(super) fn parse(xml: &str) -> Result<Vec<SourcePlaylist>, String> {
    let root = Value::from_reader_xml(Cursor::new(xml.as_bytes()))
        .map_err(|_| "Choose an Apple Music library or playlist XML export.")?;
    let root = root
        .as_dictionary()
        .ok_or("The Apple Music export has no library dictionary.")?;
    let collection = root
        .get("Tracks")
        .and_then(Value::as_dictionary)
        .ok_or("The Apple Music export has no Tracks dictionary.")?;
    if collection.len() > MAX_TRACKS {
        return Err("The Apple Music export contains too many tracks.".into());
    }
    let mut tracks = HashMap::new();
    for (reference, value) in collection {
        let Some(dict) = value.as_dictionary() else {
            continue;
        };
        let id = text(dict, "Persistent ID").unwrap_or_else(|| reference.clone());
        tracks.insert(
            reference.clone(),
            AppleTrack {
                id,
                title: text(dict, "Name").unwrap_or_else(|| "Unlisted track".into()),
                artist: text(dict, "Artist"),
                album: text(dict, "Album"),
                duration_ms: dict
                    .get("Total Time")
                    .and_then(number)
                    .filter(|ms| *ms > 0 && *ms <= 86_400_000)
                    .map(|ms| ms as i64),
                location: text(dict, "Location"),
            },
        );
    }
    let mut playlists = Vec::new();
    let mut entry_count = 0usize;
    let mut identities = std::collections::HashSet::new();
    if let Some(list) = root.get("Playlists").and_then(Value::as_array) {
        if list.len() > MAX_PLAYLISTS {
            return Err("The Apple Music export contains too many playlists.".into());
        }
        for value in list {
            let Some(dict) = value.as_dictionary() else {
                continue;
            };
            if dict.get("Folder").and_then(Value::as_boolean) == Some(true) {
                continue;
            }
            let Some(entries) = dict.get("Playlist Items").and_then(Value::as_array) else {
                continue;
            };
            entry_count += entries.len();
            if entry_count > MAX_ENTRIES {
                return Err("The Apple Music export contains too many playlist entries.".into());
            }
            let name = text(dict, "Name").unwrap_or_else(|| "Untitled playlist".into());
            let key = text(dict, "Playlist Persistent ID")
                .or_else(|| {
                    dict.get("Playlist ID")
                        .and_then(number)
                        .map(|id| format!("id:{id}"))
                })
                .unwrap_or_else(|| identity_hash(&[&name]));
            if !identities.insert(key.clone()) {
                return Err("The Apple Music export repeats a playlist identity.".into());
            }
            let references = entries
                .iter()
                .filter_map(|entry| {
                    entry
                        .as_dictionary()?
                        .get("Track ID")
                        .and_then(number)
                        .map(|id| id.to_string())
                })
                .collect::<Vec<_>>();
            playlists.push(SourcePlaylist {
                smart: None,
                key,
                legacy_key: None,
                name,
                items: items(&references, &tracks),
            });
        }
    }
    if playlists.is_empty() {
        return Err("No Apple Music playlists were found in the export.".into());
    }
    Ok(playlists)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_playlist_and_library_with_persistent_ids_and_missing_tracks() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
        <plist version="1.0"><dict><key>Tracks</key><dict>
        <key>1</key><dict><key>Name</key><string>One &amp; Two</string>
        <key>Persistent ID</key><string>ABC</string><key>Artist</key><string>Artist</string>
        <key>Total Time</key><integer>123000</integer></dict></dict>
        <key>Playlists</key><array><dict><key>Name</key><string>Set</string>
        <key>Playlist Persistent ID</key><string>SET</string><key>Playlist Items</key><array>
        <dict><key>Track ID</key><integer>1</integer></dict>
        <dict><key>Track ID</key><integer>2</integer></dict>
        </array></dict></array></dict></plist>"#;
        let playlists = parse(xml).unwrap();
        assert_eq!(playlists.len(), 1);
        assert_eq!(playlists[0].key, "SET");
        assert_eq!(playlists[0].items[0].source_id, "ABC");
        assert_eq!(playlists[0].items[0].title, "One & Two");
        assert_eq!(playlists[0].items[0].duration_ms, Some(123_000));
        assert_eq!(playlists[0].items[1].title, "Unlisted track");
        assert!(parse("<plist><dict/></plist>").is_err());
    }
}
