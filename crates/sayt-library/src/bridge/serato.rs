//! Read Serato crate records without modifying the source file.
use std::collections::HashMap;

use super::{identity_hash, SourcePlaylist, SourceTrack};

const MAX_TRACKS: usize = 200_000;
const SUPPORTED_VERSION: &str = "1.0/Serato ScratchLive Crate";

type RecordParts<'a> = (&'a [u8], &'a [u8], &'a [u8]);

fn record(bytes: &[u8]) -> Result<RecordParts<'_>, String> {
    if bytes.len() < 8 {
        return Err("The Serato crate has a truncated record header.".into());
    }
    let length = u32::from_be_bytes(bytes[4..8].try_into().expect("four bytes")) as usize;
    if length == 0 || length > bytes.len() - 8 {
        return Err("The Serato crate has an invalid record length.".into());
    }
    Ok((&bytes[..4], &bytes[8..8 + length], &bytes[8 + length..]))
}

fn text(bytes: &[u8]) -> Result<String, String> {
    if !bytes.len().is_multiple_of(2) {
        return Err("The Serato crate contains incomplete UTF-16 text.".into());
    }
    let (pairs, remainder) = bytes.as_chunks::<2>();
    if !remainder.is_empty() {
        return Err("The Serato crate contains incomplete UTF-16 text.".into());
    }
    let units: Vec<u16> = pairs.iter().map(|pair| u16::from_be_bytes(*pair)).collect();
    let units = units.strip_prefix(&[0xfeff]).unwrap_or(&units);
    String::from_utf16(units).map_err(|_| "The Serato crate contains invalid UTF-16 text.".into())
}

pub(super) fn parse(mut bytes: &[u8], name: &str) -> Result<Vec<SourcePlaylist>, String> {
    let mut version = None;
    let mut items = Vec::new();
    let mut occurrences = HashMap::<String, usize>::new();
    while !bytes.is_empty() {
        let (tag, payload, rest) = record(bytes)?;
        bytes = rest;
        match tag {
            b"vrsn" => {
                if version.is_some() {
                    return Err("The Serato crate repeats its version record.".into());
                }
                version = Some(text(payload)?);
            }
            b"otrk" => {
                if items.len() >= MAX_TRACKS {
                    return Err("The Serato crate contains too many tracks.".into());
                }
                let mut nested = payload;
                let mut path = None;
                while !nested.is_empty() {
                    let (child, value, rest) = record(nested)?;
                    nested = rest;
                    if child == b"ptrk" {
                        if path.is_some() {
                            return Err("A Serato track repeats its path record.".into());
                        }
                        let decoded = text(value)?;
                        if decoded.trim().is_empty() {
                            return Err("A Serato track has an empty path.".into());
                        }
                        path = Some(decoded);
                    }
                }
                let path = path.ok_or("A Serato track has no supported path record.")?;
                let occurrence = occurrences.entry(path.clone()).or_default();
                let key = identity_hash(&[&path, &occurrence.to_string()]);
                *occurrence += 1;
                let filename = path.rsplit(['/', '\\']).next().unwrap_or(&path).to_owned();
                items.push(SourceTrack {
                    artwork_url: None,
                    source_url: None,
                    key,
                    source_id: format!("serato:path:{path}"),
                    title: filename,
                    artist: None,
                    album: None,
                    duration_ms: None,
                    isrc: None,
                    location: Some(path),
                });
            }
            _ => {} // Other top-level records do not describe track membership.
        }
    }
    if version.as_deref() != Some(SUPPORTED_VERSION) {
        return Err(
            "This Serato crate version is not supported. Export a standard Serato crate.".into(),
        );
    }
    let parts: Vec<&str> = name.split("%%").collect();
    let display_name = if parts.len() > 1 && parts.iter().all(|part| !part.is_empty()) {
        parts[parts.len() - 1]
    } else {
        name
    };
    Ok(vec![SourcePlaylist {
        smart: None,
        key: "crate".into(),
        legacy_key: None,
        name: display_name.to_owned(),
        items,
    }])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record_bytes(tag: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut bytes = tag.to_vec();
        bytes.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        bytes.extend_from_slice(payload);
        bytes
    }

    fn utf16(text: &str) -> Vec<u8> {
        text.encode_utf16().flat_map(u16::to_be_bytes).collect()
    }

    #[test]
    fn preserves_repeated_paths_and_rejects_truncation() {
        let mut crate_bytes = record_bytes(b"vrsn", &utf16(SUPPORTED_VERSION));
        let track = record_bytes(b"ptrk", &utf16("Music/Example.wav"));
        crate_bytes.extend(record_bytes(b"otrk", &track));
        crate_bytes.extend(record_bytes(b"otrk", &track));
        let playlists = parse(&crate_bytes, "Example").unwrap();
        assert_eq!(playlists[0].items.len(), 2);
        assert_eq!(
            playlists[0].items[0].location.as_deref(),
            Some("Music/Example.wav")
        );
        assert_ne!(playlists[0].items[0].key, playlists[0].items[1].key);
        crate_bytes.pop();
        assert!(parse(&crate_bytes, "Example").is_err());
    }

    #[test]
    fn rejects_unknown_versions_and_invalid_nested_lengths() {
        assert!(parse(&record_bytes(b"vrsn", &utf16("unknown")), "Example").is_err());
        let mut bytes = record_bytes(b"vrsn", &utf16(SUPPORTED_VERSION));
        bytes.extend(record_bytes(b"otrk", b"ptrk\x00\x00\x00\x10x"));
        assert!(parse(&bytes, "Example").is_err());
    }
}
