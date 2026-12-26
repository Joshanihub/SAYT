use std::collections::HashMap;

use quick_xml::{events::BytesStart, events::Event, Reader, XmlVersion};

use super::{
    identity_hash, source_playlist_content_hash, unstable_playlist_key, SourcePlaylist, SourceTrack,
};

const MAX_TRACKS: usize = 100_000;
const MAX_PLAYLISTS: usize = 5_000;
const MAX_PLAYLIST_ENTRIES: usize = 200_000;
const MAX_NODE_DEPTH: usize = 32;
const MAX_ATTRIBUTE_CHARS: usize = 4_096;

#[derive(Clone)]
struct CollectionTrack {
    id: String,
    title: String,
    artist: Option<String>,
    album: Option<String>,
    duration_ms: Option<i64>,
    location: Option<String>,
}

struct PlaylistNode {
    name: String,
    is_playlist: bool,
    location_keys: bool,
    keys: Vec<String>,
}

pub(super) fn attributes(element: &BytesStart<'_>) -> Result<HashMap<String, String>, String> {
    let mut values = HashMap::new();
    for attribute in element.attributes() {
        let attribute = attribute.map_err(|_| "The playlist XML has an invalid attribute.")?;
        let key = attribute.key.as_ref();
        let value = attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|_| "The playlist XML contains an invalid attribute value.")?;
        if value.chars().count() > MAX_ATTRIBUTE_CHARS {
            return Err("A playlist XML attribute is too long.".into());
        }
        values.insert(key.to_owned(), value.into_owned());
    }
    Ok(values)
}

fn required(values: &HashMap<String, String>, key: &str) -> Result<String, String> {
    values
        .get(key)
        .filter(|value| !value.trim().is_empty())
        .cloned()
        .ok_or_else(|| format!("The rekordbox XML is missing {key}."))
}

fn optional(values: &HashMap<String, String>, key: &str) -> Option<String> {
    values
        .get(key)
        .filter(|value| !value.trim().is_empty())
        .cloned()
}

fn duration_ms(value: Option<&String>) -> Option<i64> {
    let seconds = value?.parse::<f64>().ok()?;
    (seconds.is_finite() && seconds > 0.0 && seconds <= 86_400.0)
        .then_some((seconds * 1_000.0).round() as i64)
}

/// Reads playlist metadata from the documented DJ_PLAYLISTS XML format.
pub(super) fn parse(xml: &str) -> Result<Vec<SourcePlaylist>, String> {
    let mut reader = Reader::from_str(xml);
    let mut elements: Vec<String> = Vec::new();
    let mut nodes: Vec<PlaylistNode> = Vec::new();
    let mut tracks = HashMap::<String, CollectionTrack>::new();
    let mut locations = HashMap::<String, String>::new();
    let mut playlists: Vec<(String, String, String, bool, Vec<String>)> = Vec::new();
    let mut playlist_keys = HashMap::<String, u32>::new();
    let mut entry_count = 0usize;
    let mut saw_root = false;

    loop {
        let event = reader
            .read_event()
            .map_err(|_| "Could not read the rekordbox XML. Check that the export is complete.")?;
        let (element, empty) = match event {
            Event::Start(element) => (Some(element), false),
            Event::Empty(element) => (Some(element), true),
            Event::End(_) => (None, false),
            Event::DocType(_) => {
                return Err("Use a rekordbox playlist export without a document type.".into())
            }
            Event::Eof => break,
            _ => continue,
        };
        if let Some(element) = element {
            let name = element.name().as_ref().to_owned();
            if elements.is_empty() {
                if saw_root || name != "DJ_PLAYLISTS" {
                    return Err("Choose a rekordbox DJ_PLAYLISTS XML export.".into());
                }
                saw_root = true;
            }
            let parent = elements.last().map(String::as_str);
            let in_playlists = elements.iter().any(|part| part == "PLAYLISTS");
            if name == "TRACK" && parent == Some("COLLECTION") {
                let values = attributes(&element)?;
                let id = required(&values, "TrackID")?;
                let location = optional(&values, "Location");
                if let Some(location) = &location {
                    locations.insert(location.clone(), id.clone());
                }
                let track = CollectionTrack {
                    id: id.clone(),
                    title: optional(&values, "Name").unwrap_or_else(|| format!("Track {id}")),
                    artist: optional(&values, "Artist"),
                    album: optional(&values, "Album"),
                    duration_ms: duration_ms(values.get("TotalTime")),
                    location,
                };
                if tracks.insert(id, track).is_some() {
                    return Err("The rekordbox export repeats a collection track ID.".into());
                }
                if tracks.len() > MAX_TRACKS {
                    return Err("The rekordbox export contains too many tracks.".into());
                }
            } else if name == "NODE" && in_playlists && matches!(parent, Some("PLAYLISTS" | "NODE"))
            {
                if nodes.len() >= MAX_NODE_DEPTH
                    || nodes.last().is_some_and(|node| node.is_playlist)
                {
                    return Err("The rekordbox playlist hierarchy is invalid or too deep.".into());
                }
                let values = attributes(&element)?;
                let kind = required(&values, "Type")?;
                if kind != "0" && kind != "1" {
                    return Err("The rekordbox export contains an unknown node type.".into());
                }
                nodes.push(PlaylistNode {
                    name: required(&values, "Name")?,
                    is_playlist: kind == "1",
                    location_keys: values.get("KeyType").is_some_and(|value| value == "1"),
                    keys: Vec::new(),
                });
            } else if name == "TRACK" && parent == Some("NODE") && in_playlists {
                let node = nodes
                    .last_mut()
                    .ok_or("The rekordbox playlist is incomplete.")?;
                if !node.is_playlist {
                    return Err("A rekordbox folder contains a track outside a playlist.".into());
                }
                node.keys.push(required(&attributes(&element)?, "Key")?);
                entry_count += 1;
                if entry_count > MAX_PLAYLIST_ENTRIES {
                    return Err("The rekordbox export contains too many playlist entries.".into());
                }
            }
            elements.push(name);
            if !empty {
                continue;
            }
        }
        let Some(name) = elements.pop() else {
            return Err("The rekordbox XML has an unexpected closing element.".into());
        };
        if name == "NODE" && elements.iter().any(|part| part == "PLAYLISTS") {
            let node = nodes
                .pop()
                .ok_or("The rekordbox playlist hierarchy is incomplete.")?;
            if node.is_playlist {
                let mut path_parts: Vec<&str> =
                    nodes.iter().map(|parent| parent.name.as_str()).collect();
                path_parts.push(&node.name);
                let path_identity = identity_hash(&path_parts);
                let occurrence = playlist_keys.entry(path_identity.clone()).or_default();
                let legacy_key = identity_hash(&[&path_identity, &occurrence.to_string()]);
                *occurrence += 1;
                playlists.push((
                    path_identity,
                    legacy_key,
                    node.name,
                    node.location_keys,
                    node.keys,
                ));
                if playlists.len() > MAX_PLAYLISTS {
                    return Err("The rekordbox export contains too many playlists.".into());
                }
            }
        }
    }
    if !saw_root || !elements.is_empty() || !nodes.is_empty() {
        return Err("The rekordbox XML is incomplete.".into());
    }
    if playlists.is_empty() {
        return Err("No playlists were found in this rekordbox export.".into());
    }

    let mut identical_occurrences = HashMap::<(String, String), usize>::new();
    playlists
        .into_iter()
        .map(|(scope, legacy_key, name, location_keys, keys)| {
            let mut occurrences = HashMap::<String, usize>::new();
            let mut items = Vec::with_capacity(keys.len());
            for reference in keys {
                let id = if location_keys {
                    locations
                        .get(&reference)
                        .cloned()
                        .unwrap_or_else(|| reference.clone())
                } else {
                    reference.clone()
                };
                let occurrence = occurrences.entry(id.clone()).or_default();
                let item_key = identity_hash(&[&id, &occurrence.to_string()]);
                *occurrence += 1;
                let track = tracks.get(&id);
                items.push(SourceTrack {
                    artwork_url: None,
                    source_url: None,
                    key: item_key,
                    source_id: track
                        .map(|track| track.id.clone())
                        .unwrap_or_else(|| id.clone()),
                    title: track
                        .map(|track| track.title.clone())
                        .unwrap_or_else(|| format!("Unlisted track {id}")),
                    artist: track.and_then(|track| track.artist.clone()),
                    album: track.and_then(|track| track.album.clone()),
                    duration_ms: track.and_then(|track| track.duration_ms),
                    isrc: None,
                    location: track
                        .and_then(|track| track.location.clone())
                        .or_else(|| location_keys.then_some(reference)),
                });
            }
            let content_hash = source_playlist_content_hash(&items);
            let occurrence = identical_occurrences
                .entry((scope.clone(), content_hash.clone()))
                .or_default();
            let key = unstable_playlist_key(&scope, &content_hash, *occurrence);
            *occurrence += 1;
            Ok(SourcePlaylist {
                smart: None,
                key,
                legacy_key: Some(legacy_key),
                name,
                items,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_ordered_references_and_keeps_unlisted_and_repeated_tracks() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
          <DJ_PLAYLISTS Version="1.0.0">
            <COLLECTION Entries="1">
              <TRACK TrackID="12" Name="A &amp; B" Artist="Artist" Album="Album"
                TotalTime="123" Location="file://localhost/C:/Music/A%20B.wav"/>
            </COLLECTION>
            <PLAYLISTS><NODE Type="0" Name="ROOT"><NODE Type="0" Name="Sets">
              <NODE Type="1" Name="Warmup" KeyType="0">
                <TRACK Key="12"/><TRACK Key="99"/><TRACK Key="12"/>
              </NODE>
            </NODE></NODE></PLAYLISTS>
          </DJ_PLAYLISTS>"#;
        let playlists = parse(xml).unwrap();
        assert_eq!(playlists.len(), 1);
        assert_eq!(playlists[0].name, "Warmup");
        let items = &playlists[0].items;
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].title, "A & B");
        assert_eq!(items[0].duration_ms, Some(123_000));
        assert_eq!(items[1].source_id, "99");
        assert_eq!(items[2].source_id, "12");
        assert_ne!(items[0].key, items[2].key);
        assert_eq!(parse(xml).unwrap()[0].key, playlists[0].key);
    }

    #[test]
    fn reads_location_keys_and_rejects_incomplete_exports() {
        let xml = r#"<DJ_PLAYLISTS><COLLECTION>
          <TRACK TrackID="1" Name="One" Location="file://localhost/C:/One.wav"/>
          </COLLECTION><PLAYLISTS><NODE Type="0" Name="ROOT">
          <NODE Type="1" Name="Set" KeyType="1"><TRACK Key="file://localhost/C:/One.wav"/></NODE>
          </NODE></PLAYLISTS></DJ_PLAYLISTS>"#;
        assert_eq!(parse(xml).unwrap()[0].items[0].source_id, "1");
        assert!(parse(&xml[..xml.len() - 5]).is_err());
        assert!(parse("<other/>").is_err());
        assert!(parse("<!DOCTYPE DJ_PLAYLISTS><DJ_PLAYLISTS/>").is_err());
        let duplicate = r#"<DJ_PLAYLISTS><PLAYLISTS><NODE Type="0" Name="ROOT">
          <NODE Type="1" Name="Set"/><NODE Type="1" Name="Set"/>
          </NODE></PLAYLISTS></DJ_PLAYLISTS>"#;
        let duplicates = parse(duplicate).unwrap();
        assert_eq!(duplicates.len(), 2);
        assert_ne!(duplicates[0].key, duplicates[1].key);
    }

    #[test]
    fn same_name_playlist_identity_follows_contents_when_source_order_changes() {
        let export = |first: &str, second: &str| {
            format!(
                r#"<DJ_PLAYLISTS><COLLECTION>
                  <TRACK TrackID="1" Name="One"/><TRACK TrackID="2" Name="Two"/>
                </COLLECTION><PLAYLISTS><NODE Type="0" Name="ROOT">
                  <NODE Type="1" Name="Set"><TRACK Key="{first}"/></NODE>
                  <NODE Type="1" Name="Set"><TRACK Key="{second}"/></NODE>
                </NODE></PLAYLISTS></DJ_PLAYLISTS>"#
            )
        };
        let initial = parse(&export("1", "2")).unwrap();
        let reordered = parse(&export("2", "1")).unwrap();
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

    #[test]
    fn same_name_playlist_fingerprints_preserve_repeated_track_counts() {
        let xml = |first: &str, second: &str| {
            format!(
                r#"<DJ_PLAYLISTS><COLLECTION>
                  <TRACK TrackID="1" Name="One"/><TRACK TrackID="2" Name="Two"/>
                </COLLECTION><PLAYLISTS><NODE Type="0" Name="ROOT">
                  <NODE Type="1" Name="Set">{first}</NODE>
                  <NODE Type="1" Name="Set">{second}</NODE>
                </NODE></PLAYLISTS></DJ_PLAYLISTS>"#
            )
        };
        let playlists = parse(&xml(
            r#"<TRACK Key="1"/><TRACK Key="1"/><TRACK Key="2"/>"#,
            r#"<TRACK Key="1"/><TRACK Key="2"/><TRACK Key="2"/>"#,
        ))
        .unwrap();
        assert_ne!(playlists[0].key, playlists[1].key);
        let reordered = parse(&xml(
            r#"<TRACK Key="1"/><TRACK Key="2"/><TRACK Key="2"/>"#,
            r#"<TRACK Key="1"/><TRACK Key="1"/><TRACK Key="2"/>"#,
        ))
        .unwrap();
        assert_eq!(playlists[0].key, reordered[1].key);
        assert_eq!(playlists[1].key, reordered[0].key);
    }
}
