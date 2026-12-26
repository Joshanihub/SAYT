//! Read SAYT's provider-neutral playlist CSV interchange format.

use std::collections::HashMap;

use super::{identity_hash, youtube::csv_rows, SourcePlaylist, SourceTrack};

pub(super) fn parse_tidal(csv: &str) -> Result<Vec<SourcePlaylist>, String> {
    parse(csv, Some("tidal"))
}

pub(super) fn parse_custom(csv: &str) -> Result<Vec<SourcePlaylist>, String> {
    parse(csv, None)
}

fn parse(csv: &str, fixed_provider: Option<&str>) -> Result<Vec<SourcePlaylist>, String> {
    let rows = csv_rows(csv)?;
    let (header, entries) = rows.split_first().ok_or("The playlist CSV is empty.")?;
    let columns: HashMap<_, _> = header
        .iter()
        .enumerate()
        .map(|(index, name)| (name.trim().to_ascii_lowercase(), index))
        .collect();
    let required = |name: &str| {
        columns
            .get(name)
            .copied()
            .ok_or_else(|| format!("The playlist CSV needs a {name} column."))
    };
    let playlist_name = required("playlist_name")?;
    let title = required("title")?;
    let provider_column = if fixed_provider.is_none() {
        Some(required("provider")?)
    } else {
        None
    };
    let playlist_id = columns.get("playlist_id").copied();
    let track_id = columns.get("track_id").copied();
    let artist = columns.get("artist").copied();
    let album = columns.get("album").copied();
    let duration = columns.get("duration_ms").copied();
    let isrc = columns.get("isrc").copied();
    let mut playlists = Vec::<SourcePlaylist>::new();
    let mut indexes = HashMap::<String, usize>::new();
    let mut occurrences = HashMap::<(String, String), usize>::new();
    for (row_index, row) in entries.iter().enumerate() {
        let value = |column: Option<usize>| {
            column
                .and_then(|index| row.get(index))
                .map(|value| value.trim())
                .filter(|value| !value.is_empty())
        };
        if row.iter().all(|field| field.trim().is_empty()) {
            continue;
        }
        let provider = fixed_provider
            .or_else(|| value(provider_column))
            .ok_or_else(|| format!("CSV row {} needs a provider.", row_index + 2))?
            .to_ascii_lowercase();
        let name = value(Some(playlist_name))
            .ok_or_else(|| format!("CSV row {} needs a playlist_name.", row_index + 2))?;
        let track_title = value(Some(title))
            .ok_or_else(|| format!("CSV row {} needs a title.", row_index + 2))?;
        let playlist_key = identity_hash(&[&provider, value(playlist_id).unwrap_or(name)]);
        let index = *indexes.entry(playlist_key.clone()).or_insert_with(|| {
            let index = playlists.len();
            playlists.push(SourcePlaylist {
                smart: None,
                key: playlist_key.clone(),
                legacy_key: None,
                name: name.to_owned(),
                items: Vec::new(),
            });
            index
        });
        let source_id = match value(track_id) {
            Some(id) => format!("{provider}:track:{id}"),
            None => format!(
                "{provider}:metadata:{}",
                identity_hash(&[
                    track_title,
                    value(artist).unwrap_or_default(),
                    value(album).unwrap_or_default()
                ])
            ),
        };
        let occurrence = occurrences
            .entry((playlist_key, source_id.clone()))
            .or_default();
        let key = identity_hash(&[&source_id, &occurrence.to_string()]);
        *occurrence += 1;
        let duration_ms = value(duration)
            .map(|text| {
                text.parse::<i64>()
                    .ok()
                    .filter(|duration| *duration >= 0)
                    .ok_or_else(|| {
                        format!("CSV row {} needs a nonnegative duration_ms.", row_index + 2)
                    })
            })
            .transpose()?;
        playlists[index].items.push(SourceTrack {
            artwork_url: None,
            source_url: None,
            key,
            source_id,
            title: track_title.to_owned(),
            artist: value(artist).map(str::to_owned),
            album: value(album).map(str::to_owned),
            duration_ms,
            isrc: value(isrc).map(str::to_owned),
            location: None,
        });
    }
    if playlists.is_empty() {
        return Err("The playlist CSV contains no tracks.".into());
    }
    Ok(playlists)
}
