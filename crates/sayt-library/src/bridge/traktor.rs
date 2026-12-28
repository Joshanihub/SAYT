use std::collections::{HashMap, HashSet};

use quick_xml::{events::Event, Reader};

use super::{identity_hash, rekordbox::attributes, SourcePlaylist, SourceTrack};

mod smart;

const MAX_TRACKS: usize = 100_000;
const MAX_PLAYLISTS: usize = 5_000;
const MAX_ENTRIES: usize = 200_000;
const MAX_DEPTH: usize = 64;

#[derive(Default)]
struct Track {
    key: Option<String>,
    title: Option<String>,
    artist: Option<String>,
    genre: Option<String>,
    album: Option<String>,
    duration_ms: Option<i64>,
    location: Option<String>,
}

struct Node {
    name: String,
    playlist: bool,
    smart: bool,
    query: Option<String>,
    version: Option<String>,
    uuid: Option<String>,
    keys: Vec<String>,
}

fn value(values: &HashMap<String, String>, key: &str) -> Option<String> {
    values
        .get(key)
        .filter(|text| !text.trim().is_empty())
        .cloned()
}

fn local_uri(location: &HashMap<String, String>) -> Option<String> {
    let volume = value(location, "VOLUME")?;
    let directory = value(location, "DIR")?;
    let file = value(location, "FILE")?;
    // A volume name alone does not identify a mounted path on another computer.
    if volume.len() != 2 || !volume.ends_with(':') {
        return None;
    }
    let path = format!("{volume}{}{file}", directory.replace("/:", "/"));
    Some(format!("file:///{}", path.replace('%', "%25")))
}

/// Read fixed playlists and materialize supported Smartlists from a Traktor NML export.
pub(super) fn parse(xml: &str) -> Result<Vec<SourcePlaylist>, String> {
    let mut reader = Reader::from_str(xml);
    let mut elements = Vec::<String>::new();
    let mut nodes = Vec::<Node>::new();
    let mut current_track: Option<Track> = None;
    let mut tracks = HashMap::<String, Track>::new();
    let mut track_order = Vec::new();
    let mut saw_collection = false;
    let mut unkeyed_tracks = false;
    let mut playlists = Vec::<Node>::new();
    let mut playlist_ids = HashSet::new();
    let mut entries = 0usize;
    let mut saw_root = false;

    loop {
        let event = reader
            .read_event()
            .map_err(|_| "Could not read the Traktor NML export. Check that it is complete.")?;
        let (element, empty) = match event {
            Event::Start(element) => (Some(element), false),
            Event::Empty(element) => (Some(element), true),
            Event::End(_) => (None, false),
            Event::DocType(_) => {
                return Err("Use a Traktor NML export without a document type.".into())
            }
            Event::Eof => break,
            _ => continue,
        };
        if let Some(element) = element {
            let name = element.name().as_ref().to_owned();
            if elements.is_empty() {
                if saw_root || name != "NML" {
                    return Err("Choose a Traktor NML export.".into());
                }
                saw_root = true;
            }
            if elements.len() >= MAX_DEPTH {
                return Err("The Traktor export hierarchy is too deep.".into());
            }
            let parent = elements.last().map(String::as_str);
            if name == "COLLECTION" && parent == Some("NML") {
                saw_collection = true;
            }
            if name == "ENTRY" && parent == Some("COLLECTION") {
                let values = attributes(&element)?;
                current_track = Some(Track {
                    title: value(&values, "TITLE"),
                    artist: value(&values, "ARTIST"),
                    ..Track::default()
                });
            } else if parent == Some("ENTRY") && current_track.is_some() {
                let values = attributes(&element)?;
                let track = current_track.as_mut().expect("track checked above");
                match name.as_str() {
                    "LOCATION" => {
                        if let (Some(volume), Some(dir), Some(file)) = (
                            value(&values, "VOLUME"),
                            value(&values, "DIR"),
                            value(&values, "FILE"),
                        ) {
                            track.key = Some(format!("{volume}{dir}{file}"));
                            track.location = local_uri(&values);
                        }
                    }
                    "ALBUM" => track.album = value(&values, "TITLE"),
                    "INFO" => {
                        track.genre = value(&values, "GENRE");
                        track.duration_ms = value(&values, "PLAYTIME")
                            .and_then(|seconds| seconds.parse::<f64>().ok())
                            .filter(|seconds| {
                                seconds.is_finite() && *seconds > 0.0 && *seconds <= 86_400.0
                            })
                            .map(|seconds| (seconds * 1_000.0).round() as i64);
                    }
                    _ => {}
                }
            } else if name == "NODE" && elements.iter().any(|part| part == "PLAYLISTS") {
                if nodes.last().is_some_and(|node| node.playlist || node.smart) {
                    return Err("A Traktor playlist cannot contain nested nodes.".into());
                }
                let values = attributes(&element)?;
                let kind = value(&values, "TYPE").ok_or("A Traktor node has no type.")?;
                nodes.push(Node {
                    name: value(&values, "NAME").ok_or("A Traktor node has no name.")?,
                    playlist: kind == "PLAYLIST",
                    smart: kind == "SMARTLIST",
                    query: None,
                    version: None,
                    uuid: value(&values, "UUID"),
                    keys: Vec::new(),
                });
            } else if name == "PLAYLIST" && parent == Some("NODE") {
                if let Some(node) = nodes.last_mut() {
                    node.uuid = value(&attributes(&element)?, "UUID").or_else(|| node.uuid.clone());
                }
            } else if name == "SMARTLIST" && parent == Some("NODE") {
                if let Some(node) = nodes.last_mut() {
                    node.smart = true;
                    node.playlist = false;
                    node.uuid = value(&attributes(&element)?, "UUID").or_else(|| node.uuid.clone());
                }
            } else if name == "SEARCH_EXPRESSION" && parent == Some("SMARTLIST") {
                if let Some(node) = nodes.last_mut() {
                    let values = attributes(&element)?;
                    node.query = value(&values, "QUERY");
                    node.version = value(&values, "VERSION");
                }
            } else if name == "PRIMARYKEY"
                && parent == Some("ENTRY")
                && elements.iter().any(|part| part == "PLAYLIST")
            {
                let values = attributes(&element)?;
                if value(&values, "TYPE").as_deref() == Some("TRACK") {
                    let key = value(&values, "KEY")
                        .ok_or("A Traktor playlist entry has no track key.")?;
                    nodes
                        .last_mut()
                        .ok_or("The Traktor playlist is incomplete.")?
                        .keys
                        .push(key);
                    entries += 1;
                    if entries > MAX_ENTRIES {
                        return Err("The Traktor export contains too many playlist entries.".into());
                    }
                }
            }
            elements.push(name);
            if !empty {
                continue;
            }
        }
        let name = elements
            .pop()
            .ok_or("The Traktor export has an unexpected closing element.")?;
        if name == "ENTRY" && elements.last().map(String::as_str) == Some("COLLECTION") {
            if let Some(mut track) = current_track.take() {
                if let Some(key) = track.key.take() {
                    track_order.push(key.clone());
                    if tracks.insert(key, track).is_some() {
                        return Err("The Traktor collection repeats a track location.".into());
                    }
                    if tracks.len() > MAX_TRACKS {
                        return Err("The Traktor export contains too many tracks.".into());
                    }
                } else {
                    unkeyed_tracks = true;
                }
            }
        }
        if name == "NODE" && elements.iter().any(|part| part == "PLAYLISTS") {
            let node = nodes
                .pop()
                .ok_or("The Traktor playlist hierarchy is incomplete.")?;
            if node.playlist || node.smart {
                let mut parts: Vec<&str> =
                    nodes.iter().map(|parent| parent.name.as_str()).collect();
                parts.push(&node.name);
                let key = node.uuid.clone().unwrap_or_else(|| identity_hash(&parts));
                if !playlist_ids.insert(key.clone()) {
                    return Err("Two Traktor playlists have the same identity.".into());
                }
                playlists.push(Node {
                    uuid: Some(key),
                    ..node
                });
                if playlists.len() > MAX_PLAYLISTS {
                    return Err("The Traktor export contains too many playlists.".into());
                }
            }
        }
    }
    if !saw_root || !elements.is_empty() || !nodes.is_empty() {
        return Err("The Traktor NML export is incomplete.".into());
    }
    if playlists.is_empty() {
        return Err("No playlists or Smartlists were found in the Traktor export.".into());
    }
    let mut remaining_evaluations = 5_000_000;
    let mut total_entries = 0usize;
    let mut imported = Vec::new();
    for playlist in playlists {
        if playlist.smart {
            let result = smart::materialize(
                playlist.uuid.expect("playlist identity assigned"),
                playlist.name,
                playlist.query,
                playlist.version,
                smart::MaterializeContext {
                    tracks: &tracks,
                    order: &track_order,
                    complete_collection: saw_collection && !unkeyed_tracks,
                    remaining: &mut remaining_evaluations,
                },
            );
            total_entries += result.items.len();
            if total_entries > MAX_ENTRIES {
                return Err("The Traktor export contains too many materialized entries.".into());
            }
            imported.push(result);
            continue;
        }
        let mut occurrences = HashMap::<String, usize>::new();
        let items: Vec<SourceTrack> = playlist
            .keys
            .into_iter()
            .map(|key| {
                let occurrence = occurrences.entry(key.clone()).or_default();
                let item_key = identity_hash(&[&key, &occurrence.to_string()]);
                *occurrence += 1;
                let track = tracks.get(&key);
                SourceTrack {
                    artwork_url: None,
                    source_url: None,
                    key: item_key,
                    source_id: key.clone(),
                    title: track
                        .and_then(|track| track.title.clone())
                        .unwrap_or_else(|| "Unlisted track".into()),
                    artist: track.and_then(|track| track.artist.clone()),
                    album: track.and_then(|track| track.album.clone()),
                    duration_ms: track.and_then(|track| track.duration_ms),
                    isrc: None,
                    location: track.and_then(|track| track.location.clone()),
                }
            })
            .collect();
        total_entries += items.len();
        if total_entries > MAX_ENTRIES {
            return Err("The Traktor export contains too many playlist entries.".into());
        }
        imported.push(SourcePlaylist {
            smart: None,
            key: playlist.uuid.expect("playlist identity assigned"),
            legacy_key: None,
            name: playlist.name,
            items,
        });
    }
    Ok(imported)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_fixed_playlists_and_keeps_missing_and_repeated_entries() {
        let xml = r#"<NML><COLLECTION>
          <ENTRY TITLE="One &amp; Two" ARTIST="Artist">
            <LOCATION VOLUME="C:" DIR="/:Music/:" FILE="One.wav"/>
            <ALBUM TITLE="Album"/><INFO PLAYTIME="123"/>
          </ENTRY></COLLECTION><PLAYLISTS>
          <NODE TYPE="FOLDER" NAME="$ROOT"><SUBNODES>
            <NODE TYPE="PLAYLIST" NAME="Set"><PLAYLIST UUID="stable-id">
              <ENTRY><PRIMARYKEY TYPE="TRACK" KEY="C:/:Music/:One.wav"/></ENTRY>
              <ENTRY><PRIMARYKEY TYPE="TRACK" KEY="missing"/></ENTRY>
              <ENTRY><PRIMARYKEY TYPE="TRACK" KEY="C:/:Music/:One.wav"/></ENTRY>
            </PLAYLIST></NODE>
            <NODE TYPE="SMARTLIST" NAME="Dynamic"/>
          </SUBNODES></NODE></PLAYLISTS></NML>"#;
        let playlists = parse(xml).unwrap();
        assert_eq!(playlists.len(), 2);
        assert_eq!(
            playlists[1].smart.as_ref().unwrap().state,
            "unsupported_rule"
        );
        assert_eq!(playlists[0].key, "stable-id");
        let items = &playlists[0].items;
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].title, "One & Two");
        assert_eq!(items[0].album.as_deref(), Some("Album"));
        assert_eq!(items[0].duration_ms, Some(123_000));
        assert_eq!(
            items[0].location.as_deref(),
            Some("file:///C:/Music/One.wav")
        );
        assert_eq!(items[1].title, "Unlisted track");
        assert_ne!(items[0].key, items[2].key);
    }

    #[test]
    fn rejects_wrong_or_incomplete_exports_and_does_not_guess_volume_mounts() {
        assert!(parse("<DJ_PLAYLISTS/>").is_err());
        assert!(parse("<NML><PLAYLISTS>").is_err());
        assert!(parse("<NML><PLAYLISTS/></NML>").is_err());
        let location = HashMap::from([
            ("VOLUME".into(), "External".into()),
            ("DIR".into(), "/:Music/:".into()),
            ("FILE".into(), "One.wav".into()),
        ]);
        assert!(local_uri(&location).is_none());
    }
}

#[cfg(test)]
mod smart_tests {
    use super::*;

    #[test]
    fn materializes_supported_rules_from_collection_and_retains_unsupported_rules() {
        let nml = r#"<NML><COLLECTION>
          <ENTRY TITLE="First" ARTIST="Alpha"><LOCATION VOLUME="C:" DIR="/:Music/:" FILE="a.wav"/><INFO GENRE="House"/></ENTRY>
          <ENTRY TITLE="Second" ARTIST="Beta"><LOCATION VOLUME="C:" DIR="/:Music/:" FILE="b.wav"/><INFO GENRE="Techno"/></ENTRY>
        </COLLECTION><PLAYLISTS><NODE TYPE="FOLDER" NAME="$ROOT"><SUBNODES>
          <NODE TYPE="SMARTLIST" NAME="House"><SMARTLIST UUID="smart-1">
            <SEARCH_EXPRESSION VERSION="1" QUERY="$ARTIST % &quot;alpha&quot; &amp; $GENRE % &quot;house&quot; | $GENRE % &quot;ambient&quot;"/>
          </SMARTLIST></NODE>
          <NODE TYPE="SMARTLIST" NAME="Unsupported"><SMARTLIST UUID="smart-2">
            <SEARCH_EXPRESSION VERSION="1" QUERY="$KEY ~ 8d"/>
          </SMARTLIST></NODE>
        </SUBNODES></NODE></PLAYLISTS></NML>"#;
        let playlists = parse(nml).unwrap();
        assert_eq!(playlists[0].smart.as_ref().unwrap().state, "materialized");
        assert_eq!(playlists[0].items.len(), 1);
        assert_eq!(playlists[0].items[0].title, "First");
        assert_eq!(
            playlists[1].smart.as_ref().unwrap().state,
            "unsupported_rule"
        );
        assert!(playlists[1].items.is_empty());
    }
}
