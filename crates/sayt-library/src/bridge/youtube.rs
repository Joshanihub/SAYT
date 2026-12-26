use std::collections::HashMap;

use super::{identity_hash, SourcePlaylist, SourceTrack};

const MAX_ROWS: usize = 200_001;
const MAX_COLUMNS: usize = 256;
const MAX_FIELD_CHARS: usize = 4_096;

pub(super) fn csv_rows(csv: &str) -> Result<Vec<Vec<String>>, String> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut closed_quote = false;
    let mut chars = csv.chars().peekable();
    while let Some(ch) = chars.next() {
        if quoted {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    quoted = false;
                    closed_quote = true;
                }
            } else {
                field.push(ch);
            }
        } else {
            match ch {
                '"' if field.is_empty() && !closed_quote => quoted = true,
                ',' => {
                    row.push(std::mem::take(&mut field));
                    closed_quote = false;
                }
                '\r' | '\n' => {
                    if ch == '\r' && chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                    closed_quote = false;
                }
                _ if closed_quote => return Err("The CSV has an invalid quoted field.".into()),
                _ => field.push(ch),
            }
        }
        if field.len() > MAX_FIELD_CHARS * 4 || row.len() >= MAX_COLUMNS || rows.len() > MAX_ROWS {
            return Err("The CSV exceeds the import limits.".into());
        }
    }
    if quoted {
        return Err("The CSV has an unfinished quoted field.".into());
    }
    if !field.is_empty() || !row.is_empty() || closed_quote {
        row.push(field);
        rows.push(row);
    }
    if rows.len() > MAX_ROWS {
        return Err("The CSV has too many rows.".into());
    }
    Ok(rows)
}

/// Read loose Google Takeout playlist-video or Music library-song CSV files.
pub(super) fn parse(csv: &str) -> Result<Vec<SourcePlaylist>, String> {
    let rows = csv_rows(csv)?;
    let (header, entries) = rows
        .split_first()
        .ok_or("The YouTube Music CSV is empty.")?;
    let columns: HashMap<_, _> = header
        .iter()
        .enumerate()
        .map(|(index, name)| (name.trim().to_ascii_lowercase(), index))
        .collect();
    let video = *columns
        .get("video id")
        .ok_or("Choose a Google Takeout CSV with a Video ID column.")?;
    let title = columns.get("song title").copied();
    let artist = columns
        .get("artist name")
        .or_else(|| columns.get("artist name 1"))
        .copied();
    let album = columns.get("album title").copied();
    let mut occurrences = HashMap::<String, usize>::new();
    let mut items = Vec::new();
    for row in entries {
        let Some(id) = row
            .get(video)
            .map(|value| value.trim())
            .filter(|id| !id.is_empty())
        else {
            continue;
        };
        let source_id = format!("youtube:video:{id}");
        let occurrence = occurrences.entry(source_id.clone()).or_default();
        let key = identity_hash(&[&source_id, &occurrence.to_string()]);
        *occurrence += 1;
        let value = |column: Option<usize>| {
            column
                .and_then(|index| row.get(index))
                .filter(|value| !value.trim().is_empty())
                .cloned()
        };
        items.push(SourceTrack {
            artwork_url: None,
            source_url: None,
            key,
            source_id,
            title: value(title).unwrap_or_else(|| "Unavailable YouTube item".into()),
            artist: value(artist),
            album: value(album),
            duration_ms: None,
            isrc: None,
            location: None,
        });
    }
    Ok(vec![SourcePlaylist {
        smart: None,
        key: if title.is_some() {
            "saved-songs"
        } else {
            "playlist"
        }
        .into(),
        legacy_key: None,
        name: if title.is_some() {
            "YouTube Music library"
        } else {
            "YouTube playlist"
        }
        .into(),
        items,
    }])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_takeout_songs_and_playlist_ids_in_order() {
        let songs = parse(
            "Video ID,Song Title,Album Title,Artist Name\r\nabc,\"One, Two\",Album,Artist\r\n",
        )
        .unwrap();
        assert_eq!(songs[0].items[0].title, "One, Two");
        assert_eq!(songs[0].items[0].artist.as_deref(), Some("Artist"));
        let legacy_songs =
            parse("Video ID,Song Title,Artist Name 1\r\nabc,One,Legacy Artist\r\n").unwrap();
        assert_eq!(
            legacy_songs[0].items[0].artist.as_deref(),
            Some("Legacy Artist")
        );
        let playlist =
            parse("Video ID,Playlist Video Creation Timestamp\nabc,2024\nabc,2025\nmissing,2025")
                .unwrap();
        assert_eq!(playlist[0].items.len(), 3);
        assert_eq!(playlist[0].items[0].source_id, songs[0].items[0].source_id);
        assert_ne!(playlist[0].items[0].key, playlist[0].items[1].key);
        assert_eq!(playlist[0].items[2].title, "Unavailable YouTube item");
        assert!(parse("wrong,header\n1,2").is_err());
        assert!(parse("Video ID,Song Title\nabc,\"unfinished").is_err());
    }
}
