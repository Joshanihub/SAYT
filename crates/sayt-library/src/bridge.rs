//! Local playlist imports and their independent SAYT organization.

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fmt::Write,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    collection_error, new_collection_id, unix_time_millis, validate_collection_name, LibraryCatalog,
};

mod apple;
mod interchange;
mod offline_opensubsonic;
mod opensubsonic;
pub use offline_opensubsonic::{
    prepare_offline_opensubsonic, OfflineImportPreview, OfflineLibrary, OfflinePage,
    OfflinePlaylist, OfflineTrack, PreparedOfflineImport,
};
mod rekordbox;
mod serato;
mod soundiiz;
pub use soundiiz::{
    CollectionMember, CollectionPage, PreparedSoundiizCollection, RelatedEntity,
    SoundiizCollectionPreview, SourceCollection,
};
mod spotify;
mod traktor;
mod youtube;

const MAX_EXPORT_BYTES: u64 = 32 * 1024 * 1024;
const MAX_PAGE_SIZE: u32 = 200;
const MAX_NOTE_CHARS: usize = 512;
const MATCH_DURATION_TOLERANCE_MS: i64 = 1_500;
const UNSTABLE_PLAYLIST_KEY_PREFIX: &str = "source-v1";
const MAX_PLAYLIST_IDENTITY_COMPARISONS: usize = 100_000;
const MAX_PLAYLIST_TRACK_OVERLAP_COMPARISONS: usize = 1_000_000;
const ONLINE_MATCH_CACHE_MILLIS: i64 = 7 * 24 * 60 * 60 * 1_000;
const ONLINE_MATCH_ALGORITHM_VERSION: &str = "2";
const MAX_ONLINE_CANDIDATES: usize = 50;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartDefinition {
    pub query: Option<String>,
    pub version: Option<String>,
    pub state: String,
    pub detail: String,
}

struct SourcePlaylist {
    smart: Option<SmartDefinition>,
    key: String,
    legacy_key: Option<String>,
    name: String,
    items: Vec<SourceTrack>,
}

struct SourceTrack {
    artwork_url: Option<String>,
    source_url: Option<String>,
    key: String,
    source_id: String,
    title: String,
    artist: Option<String>,
    album: Option<String>,
    duration_ms: Option<i64>,
    isrc: Option<String>,
    location: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OnlineTrackMetadata {
    pub id: String,
    pub title: String,
    pub artist: Option<String>,
    pub artists: Vec<String>,
    pub album: Option<String>,
    pub duration_ms: Option<i64>,
    pub artwork_url: Option<String>,
    pub permalink: Option<String>,
    pub isrc: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudiusPlaylistInput {
    pub id: String,
    pub name: String,
    pub permalink: Option<String>,
    pub artwork_url: Option<String>,
    pub tracks: Vec<OnlineTrackMetadata>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OnlineMatch {
    pub track: OnlineTrackMetadata,
    pub score: u8,
    pub reason: String,
    pub manual: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgePlaylist {
    pub id: String,
    pub provider: String,
    pub source_key: String,
    pub source_name: String,
    pub source_file_name: String,
    pub source_hierarchy: Option<Vec<String>>,
    pub source_artwork_url: Option<String>,
    pub name: String,
    pub item_count: u32,
    pub resolved_count: u32,
    pub source_present: bool,
    pub synced_at: i64,
    pub smart_definition: Option<SmartDefinition>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeItem {
    pub key: String,
    pub origin: String,
    pub source_track_id: Option<String>,
    pub source_location: Option<String>,
    pub artwork_url: Option<String>,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_ms: Option<i64>,
    pub source_position: Option<u32>,
    pub source_present: bool,
    pub local_track_id: Option<String>,
    pub match_kind: String,
    pub hidden: bool,
    pub note: String,
    pub load_supported: bool,
    pub missing: bool,
    pub other_provider_count: u32,
    pub source_metadata: Option<OnlineTrackMetadata>,
    pub online_match: Option<OnlineMatch>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgePlaylistDetail {
    pub playlist: BridgePlaylist,
    pub items: Vec<BridgeItem>,
    pub total: u32,
    pub offset: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeImportSummary {
    pub playlists: u32,
    pub entries: u32,
    pub resolved: u32,
}

/// Parsed source snapshot held until the user confirms an import.
pub struct PreparedBridgeImport {
    provider: String,
    file_identity: String,
    file_name: String,
    source_server: Option<String>,
    source_path: PathBuf,
    source_digest: [u8; 32],
    playlists: Vec<SourcePlaylist>,
    manual_matches: HashMap<(String, String), String>,
}

pub(super) fn selected_file_digest(path: &Path, provider: &str) -> Result<[u8; 32], String> {
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|_| {
            format!("The selected {provider} export changed or is unavailable. Select it again.")
        })?
        .take(MAX_EXPORT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| {
            format!("Could not recheck the selected {provider} export. Select it again.")
        })?;
    if bytes.len() as u64 > MAX_EXPORT_BYTES {
        return Err(format!(
            "The selected {provider} export exceeds the 32 MiB import limit."
        ));
    }
    Ok(Sha256::digest(&bytes).into())
}

pub(super) fn source_bytes_digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeReviewRow {
    pub playlist_key: String,
    pub source_playlist_key: String,
    pub playlist_name: String,
    pub item_key: String,
    pub position: u32,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub isrc: Option<String>,
    pub match_kind: String,
    pub local_track_id: Option<String>,
    pub local_load_supported: Option<bool>,
    pub duplicate: bool,
    pub incomplete: bool,
    pub issue: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeReviewPage {
    pub items: Vec<BridgeReviewRow>,
    pub total: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeImportPreview {
    pub file_name: String,
    pub source_server: Option<String>,
    pub playlists: u32,
    pub entries: u32,
    pub existing_playlists: u32,
    pub matched: u32,
    pub possible: u32,
    pub ambiguous: u32,
    pub unmatched: u32,
    pub names: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeCopySummary {
    pub collection_id: String,
    pub name: String,
    pub added: u32,
    pub already_present: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeMatchCandidate {
    pub track_id: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_ms: Option<i64>,
    pub reason: String,
    pub load_supported: bool,
}

#[derive(Clone)]
struct LocalTrack {
    id: String,
    title: String,
    artist: Option<String>,
    album: Option<String>,
    duration_ms: Option<i64>,
    load_supported: bool,
}

struct LocalIndex {
    tracks: Vec<LocalTrack>,
    paths: HashMap<String, String>,
    names: HashMap<(String, String), Vec<usize>>,
}

fn identity_hash(parts: &[&str]) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_le_bytes());
        hash.update(part.as_bytes());
    }
    let mut hex = String::with_capacity(64);
    for byte in hash.finalize() {
        write!(&mut hex, "{byte:02x}").expect("writing to a String cannot fail");
    }
    hex
}

fn optional_json<T: serde::de::DeserializeOwned>(
    row: &rusqlite::Row<'_>,
    index: usize,
) -> rusqlite::Result<Option<T>> {
    row.get::<_, Option<String>>(index)?
        .map(|json| {
            serde_json::from_str(&json).map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    index,
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })
        })
        .transpose()
}

fn source_playlist_content_hash(items: &[SourceTrack]) -> String {
    let mut source_ids: Vec<&str> = items.iter().map(|item| item.source_id.as_str()).collect();
    source_ids.sort_unstable();
    identity_hash(&source_ids)
}

fn source_track_counts(items: &[SourceTrack]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for item in items {
        *counts.entry(item.source_id.clone()).or_default() += 1;
    }
    counts
}

fn unstable_playlist_key(scope: &str, content_hash: &str, identical_occurrence: usize) -> String {
    format!("{UNSTABLE_PLAYLIST_KEY_PREFIX}:{scope}:{content_hash}:{identical_occurrence}")
}

fn unstable_playlist_identity(key: &str) -> Option<(&str, &str, usize)> {
    let mut parts = key.split(':');
    if parts.next()? != UNSTABLE_PLAYLIST_KEY_PREFIX {
        return None;
    }
    let scope = parts.next()?;
    let content_hash = parts.next()?;
    let identical_occurrence = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((scope, content_hash, identical_occurrence))
}

fn reconcile_unstable_playlist_keys(
    transaction: &rusqlite::Transaction<'_>,
    provider: &str,
    file_identity: &str,
    playlists: &mut [SourcePlaylist],
) -> Result<(), String> {
    let incoming_scopes: HashSet<String> = playlists
        .iter()
        .filter_map(|playlist| {
            unstable_playlist_identity(&playlist.key).map(|(scope, _, _)| scope.to_owned())
        })
        .collect();
    if incoming_scopes.is_empty() {
        return Ok(());
    }

    struct ExistingPlaylist {
        key: String,
        name: String,
        source_id_counts: HashMap<String, usize>,
    }

    let mut existing = HashMap::<String, ExistingPlaylist>::new();
    let mut statement = transaction
        .prepare(
            "SELECT p.source_key, p.source_name, i.source_track_id
             FROM bridge_playlists p
             LEFT JOIN bridge_items i ON i.playlist_id = p.id
                 AND i.origin = 'source' AND i.source_present = 1
             WHERE p.provider = ?1 AND p.source_file_key = ?2 AND p.source_present = 1",
        )
        .map_err(|error| format!("Could not read imported playlist identities: {error}"))?;
    let rows = statement
        .query_map(params![provider, file_identity], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
            ))
        })
        .map_err(|error| format!("Could not read imported playlist identities: {error}"))?;
    for row in rows {
        let (key, name, source_id) =
            row.map_err(|error| format!("Could not read imported playlist identities: {error}"))?;
        let playlist = existing
            .entry(key.clone())
            .or_insert_with(|| ExistingPlaylist {
                key,
                name,
                source_id_counts: HashMap::new(),
            });
        if let Some(source_id) = source_id {
            *playlist.source_id_counts.entry(source_id).or_default() += 1;
        }
    }
    drop(statement);

    let mut incoming_by_scope = BTreeMap::<String, Vec<usize>>::new();
    let mut incoming_legacy_keys = HashMap::<String, HashSet<String>>::new();
    for (index, playlist) in playlists.iter().enumerate() {
        if let Some((scope, _, _)) = unstable_playlist_identity(&playlist.key) {
            incoming_by_scope
                .entry(scope.to_owned())
                .or_default()
                .push(index);
            if let Some(legacy_key) = &playlist.legacy_key {
                incoming_legacy_keys
                    .entry(scope.to_owned())
                    .or_default()
                    .insert(legacy_key.clone());
            }
        }
    }

    // A previous version stored duplicate identities by occurrence only. Include
    // those prior aliases so removing a sibling does not hide a surviving list.
    let mut legacy_alias_budget = MAX_PLAYLIST_IDENTITY_COMPARISONS;
    for (scope, indices) in &incoming_by_scope {
        let Some(first_index) = indices.first() else {
            continue;
        };
        let name = &playlists[*first_index].name;
        let old_named_count = existing.values().filter(|old| old.name == *name).count();
        let possible_occurrences = old_named_count.saturating_add(indices.len());
        if possible_occurrences > legacy_alias_budget {
            continue;
        }
        for occurrence in 0..possible_occurrences {
            let occurrence = occurrence.to_string();
            let alias = match provider {
                "rekordbox" => identity_hash(&[scope, &occurrence]),
                "spotify" => identity_hash(&[name, &occurrence]),
                _ => continue,
            };
            incoming_legacy_keys
                .entry(scope.clone())
                .or_default()
                .insert(alias);
        }
        legacy_alias_budget -= possible_occurrences;
    }

    let mut remaining_playlist_pair_budget = MAX_PLAYLIST_IDENTITY_COMPARISONS;
    let mut remaining_track_overlap_budget = MAX_PLAYLIST_TRACK_OVERLAP_COMPARISONS;
    for (scope, incoming_indices) in incoming_by_scope {
        let aliases = &incoming_legacy_keys[&scope];
        let mut old_indices: Vec<String> = existing
            .values()
            .filter(|old| {
                old.name == playlists[incoming_indices[0]].name
                    && (unstable_playlist_identity(&old.key)
                        .is_some_and(|(old_scope, _, _)| old_scope == scope)
                        || aliases.contains(&old.key))
            })
            .map(|old| old.key.clone())
            .collect();
        old_indices.sort();
        let mut unmatched_incoming = Vec::new();
        let mut used_old = HashSet::new();

        for index in incoming_indices {
            if existing.contains_key(&playlists[index].key) {
                used_old.insert(playlists[index].key.clone());
            } else {
                unmatched_incoming.push(index);
            }
        }

        // Older alpha catalogs stored only the position-based key. Keep it when
        // the source contents still identify exactly one former playlist.
        let mut matched_legacy = Vec::new();
        for index in &unmatched_incoming {
            let Some(legacy_key) = playlists[*index].legacy_key.as_deref() else {
                continue;
            };
            let Some(old) = existing.get(legacy_key) else {
                continue;
            };
            let incoming_counts = source_track_counts(&playlists[*index].items);
            if !used_old.contains(legacy_key)
                && old.name == playlists[*index].name
                && !incoming_counts.is_empty()
                && old.source_id_counts == incoming_counts
            {
                matched_legacy.push((*index, legacy_key.to_owned()));
            }
        }
        let matched_legacy_indices: HashSet<usize> =
            matched_legacy.iter().map(|(index, _)| *index).collect();
        for (index, old_key) in matched_legacy {
            playlists[index].key = old_key.clone();
            used_old.insert(old_key);
        }
        unmatched_incoming.retain(|index| !matched_legacy_indices.contains(index));

        let remaining_incoming: Vec<usize> = unmatched_incoming
            .into_iter()
            .filter(|index| !used_old.contains(&playlists[*index].key))
            .collect();
        let remaining_old: Vec<&ExistingPlaylist> = old_indices
            .iter()
            .filter_map(|key| existing.get(key))
            .filter(|old| !used_old.contains(&old.key))
            .collect();
        let playlist_pair_count = remaining_incoming.len().saturating_mul(remaining_old.len());
        if playlist_pair_count > remaining_playlist_pair_budget {
            continue;
        }
        remaining_playlist_pair_budget -= playlist_pair_count;

        let mut old_track_owners = HashMap::<String, Vec<(usize, usize)>>::new();
        for (old_index, old) in remaining_old.iter().enumerate() {
            for (source_id, count) in &old.source_id_counts {
                old_track_owners
                    .entry(source_id.clone())
                    .or_default()
                    .push((old_index, *count));
            }
        }
        let mut incoming_best = HashMap::<usize, (String, usize, bool)>::new();
        let mut old_best = HashMap::<String, (usize, usize, bool)>::new();
        let mut pair_overlaps = HashMap::<(usize, String), usize>::new();
        let mut comparison_limit_exceeded = false;
        'incoming: for incoming_index in &remaining_incoming {
            let incoming_counts = source_track_counts(&playlists[*incoming_index].items);
            for (source_id, incoming_count) in incoming_counts {
                let Some(owners) = old_track_owners.get(&source_id) else {
                    continue;
                };
                for (old_index, old_count) in owners {
                    if remaining_track_overlap_budget == 0 {
                        comparison_limit_exceeded = true;
                        break 'incoming;
                    }
                    remaining_track_overlap_budget -= 1;
                    let overlap = incoming_count.min(*old_count);
                    let old_key = remaining_old[*old_index].key.clone();
                    *pair_overlaps.entry((*incoming_index, old_key)).or_default() += overlap;
                }
            }
        }
        if comparison_limit_exceeded {
            continue;
        }
        for ((incoming_index, old_key), overlap) in pair_overlaps {
            update_unique_best(&mut incoming_best, incoming_index, old_key.clone(), overlap);
            update_unique_best(&mut old_best, old_key, incoming_index, overlap);
        }
        for (incoming_index, (old_index, overlap, incoming_tied)) in incoming_best {
            if incoming_tied {
                continue;
            }
            let Some(old) = remaining_old.iter().find(|old| old.key == old_index) else {
                continue;
            };
            let Some((old_incoming, old_overlap, old_tied)) = old_best.get(&old.key) else {
                continue;
            };
            if *old_tied || *old_incoming != incoming_index || *old_overlap != overlap {
                continue;
            }
            playlists[incoming_index].key = old.key.clone();
            used_old.insert(old.key.clone());
        }
    }
    Ok(())
}

fn update_unique_best<K: Eq + std::hash::Hash + Clone, V: Eq + Clone>(
    best: &mut HashMap<K, (V, usize, bool)>,
    key: K,
    candidate: V,
    score: usize,
) {
    use std::collections::hash_map::Entry;
    match best.entry(key) {
        Entry::Vacant(entry) => {
            entry.insert((candidate, score, false));
        }
        Entry::Occupied(mut entry) => {
            let (current_candidate, current_score, tied) = entry.get_mut();
            if score > *current_score {
                *current_candidate = candidate;
                *current_score = score;
                *tied = false;
            } else if score == *current_score {
                *tied = true;
            }
        }
    }
}

fn normalized_name(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn matching_name(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .map(|character| {
            if character.is_alphanumeric() {
                character
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

struct MatchSource {
    provider: String,
    title: String,
    artist: Option<String>,
    album: Option<String>,
    duration_ms: Option<i64>,
    metadata: Option<OnlineTrackMetadata>,
}

fn match_source(connection: &Connection, id: &str, key: &str) -> Result<MatchSource, String> {
    connection
        .query_row(
            "SELECT i.title, i.artist, i.album, i.duration_ms, i.source_metadata, p.provider
         FROM bridge_items i JOIN bridge_playlists p ON p.id = i.playlist_id
         WHERE i.playlist_id = ?1 AND i.item_key = ?2 AND i.origin = 'source'",
            params![id, key],
            |row| {
                Ok(MatchSource {
                    title: row.get(0)?,
                    artist: row.get(1)?,
                    album: row.get(2)?,
                    duration_ms: row.get(3)?,
                    metadata: optional_json(row, 4)?,
                    provider: row.get(5)?,
                })
            },
        )
        .optional()
        .map_err(|error| format!("Could not read the imported track: {error}"))?
        .ok_or_else(|| "This imported track is no longer available.".into())
}

fn match_fingerprint(source: &MatchSource) -> String {
    identity_hash(&[
        ONLINE_MATCH_ALGORITHM_VERSION,
        &source.title,
        source.artist.as_deref().unwrap_or_default(),
        source.album.as_deref().unwrap_or_default(),
        &source
            .duration_ms
            .map(|value| value.to_string())
            .unwrap_or_default(),
        source
            .metadata
            .as_ref()
            .and_then(|track| track.isrc.as_deref())
            .unwrap_or_default(),
    ])
}

fn recording_versions(title: &str) -> Vec<&'static str> {
    const VERSIONS: &[&str] = &[
        "live",
        "remix",
        "acoustic",
        "instrumental",
        "karaoke",
        "nightcore",
        "sped up",
        "slowed",
        "clean",
        "explicit",
        "extended",
        "radio edit",
        "acapella",
    ];
    let normalized = format!(" {} ", matching_name(title));
    VERSIONS
        .iter()
        .copied()
        .filter(|version| normalized.contains(&format!(" {version} ")))
        .collect()
}

fn rank_online_track(source: &MatchSource, track: OnlineTrackMetadata) -> OnlineMatch {
    let exact_id = source.provider == "audius"
        && source
            .metadata
            .as_ref()
            .is_some_and(|original| original.id == track.id);
    let same_isrc = source
        .metadata
        .as_ref()
        .and_then(|original| original.isrc.as_ref())
        .zip(track.isrc.as_ref())
        .is_some_and(|(left, right)| {
            !left.trim().is_empty() && left.trim().eq_ignore_ascii_case(right.trim())
        });
    let title = matching_name(&source.title) == matching_name(&track.title);
    let artist = source
        .artist
        .as_ref()
        .zip(track.artist.as_ref())
        .is_some_and(|(left, right)| matching_name(left) == matching_name(right));
    let album = source
        .album
        .as_ref()
        .zip(track.album.as_ref())
        .is_some_and(|(left, right)| matching_name(left) == matching_name(right));
    let duration = duration_agrees(source.duration_ms, track.duration_ms);
    let version_conflict = recording_versions(&source.title) != recording_versions(&track.title);
    let (score, reason) = if exact_id {
        (100, "Same Audius track ID")
    } else if version_conflict {
        (0, "Recording version differs; review manually")
    } else if same_isrc {
        (98, "Same ISRC")
    } else if title && artist && duration {
        (92, "Same title, artist and duration")
    } else if title && artist && album {
        (85, "Same title, artist and album")
    } else if title && artist {
        (75, "Same title and artist; check the recording")
    } else if title {
        (45, "Same title; artist or recording differs")
    } else {
        (0, "Different title; review recording manually")
    };
    OnlineMatch {
        track,
        score,
        reason: reason.into(),
        manual: false,
    }
}

fn store_online_match(
    connection: &Connection,
    id: &str,
    key: &str,
    candidate: &OnlineMatch,
    manual: bool,
) -> Result<(), String> {
    let json = serde_json::to_string(candidate)
        .map_err(|error| format!("Could not encode the selected match: {error}"))?;
    connection.execute(
        "INSERT INTO bridge_online_matches(playlist_id, item_key, provider, track_id, candidate_json, manual, selected, updated_at)
         VALUES (?1, ?2, 'audius', ?3, ?4, ?5, 1, ?6)
         ON CONFLICT(playlist_id, item_key, provider, track_id) DO UPDATE SET
         candidate_json = excluded.candidate_json, manual = excluded.manual, selected = 1, updated_at = excluded.updated_at",
        params![id, key, candidate.track.id, json, manual, unix_time_millis()],
    ).map_err(|error| format!("Could not save the selected match: {error}"))?;
    Ok(())
}

fn normalized_path(value: &str) -> String {
    let path = value.replace('\\', "/");
    let path = path.strip_prefix("//?/").unwrap_or(&path);
    if cfg!(windows) {
        path.to_lowercase()
    } else {
        path.to_owned()
    }
}

fn file_uri_path(uri: &str) -> Option<String> {
    let encoded = uri
        .strip_prefix("file://localhost/")
        .or_else(|| uri.strip_prefix("file:///"))?;
    let mut bytes = Vec::with_capacity(encoded.len());
    let mut input = encoded.as_bytes().iter().copied();
    while let Some(byte) = input.next() {
        if byte == b'%' {
            let high = (input.next()? as char).to_digit(16)?;
            let low = (input.next()? as char).to_digit(16)?;
            bytes.push((high * 16 + low) as u8);
        } else {
            bytes.push(byte);
        }
    }
    let decoded = String::from_utf8(bytes).ok()?;
    if decoded.as_bytes().get(1) == Some(&b':') {
        Some(decoded)
    } else {
        Some(format!("/{decoded}"))
    }
}

fn duration_agrees(left: Option<i64>, right: Option<i64>) -> bool {
    matches!((left, right), (Some(a), Some(b)) if a.abs_diff(b) <= MATCH_DURATION_TOLERANCE_MS as u64)
}

impl LocalIndex {
    fn read(connection: &Connection) -> Result<Self, String> {
        let mut statement = connection
            .prepare(
                "SELECT id, coalesce(user_title, title), coalesce(user_artist, artist),
                    coalesce(user_album, album), duration_seconds, load_supported
             FROM tracks WHERE missing = 0 ORDER BY id",
            )
            .map_err(|error| format!("Could not read local match candidates: {error}"))?;
        let tracks = statement
            .query_map([], |row| {
                let seconds: Option<f64> = row.get(4)?;
                Ok(LocalTrack {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    artist: row.get(2)?,
                    album: row.get(3)?,
                    duration_ms: seconds
                        .filter(|value| value.is_finite() && *value > 0.0)
                        .map(|value| (value * 1_000.0).round() as i64),
                    load_supported: row.get::<_, i64>(5)? != 0,
                })
            })
            .map_err(|error| format!("Could not read local match candidates: {error}"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Could not read a local match candidate: {error}"))?;
        let mut names = HashMap::<(String, String), Vec<usize>>::new();
        for (index, track) in tracks.iter().enumerate() {
            if let Some(artist) = &track.artist {
                names
                    .entry((normalized_name(&track.title), normalized_name(artist)))
                    .or_default()
                    .push(index);
            }
        }
        let mut statement = connection
            .prepare("SELECT path, track_id FROM locations WHERE missing = 0 ORDER BY id")
            .map_err(|error| format!("Could not read local track locations: {error}"))?;
        let locations = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|error| format!("Could not read local track locations: {error}"))?;
        let mut paths = HashMap::new();
        for location in locations {
            let (path, id) =
                location.map_err(|error| format!("Could not read a track location: {error}"))?;
            paths.insert(normalized_path(&path), id);
        }
        Ok(Self {
            tracks,
            paths,
            names,
        })
    }

    fn resolve(&self, source: &SourceTrack) -> (Option<String>, &'static str) {
        if let Some(id) = source
            .location
            .as_deref()
            .and_then(file_uri_path)
            .and_then(|path| self.paths.get(&normalized_path(&path)))
        {
            return (Some(id.clone()), "path");
        }
        let Some(artist) = &source.artist else {
            return (None, "unresolved");
        };
        let key = (normalized_name(&source.title), normalized_name(artist));
        let mut candidates = self
            .names
            .get(&key)
            .into_iter()
            .flatten()
            .map(|index| &self.tracks[*index])
            .filter(|track| {
                let same_album = matches!((&source.album, &track.album),
                    (Some(left), Some(right)) if normalized_name(left) == normalized_name(right));
                let compatible_album = match (&source.album, &track.album) {
                    (Some(_), Some(_)) => same_album,
                    _ => true,
                };
                let no_duration_or_album = source.duration_ms.is_none()
                    && track.duration_ms.is_none()
                    && source.album.is_none()
                    && track.album.is_none();
                compatible_album
                    && if no_duration_or_album {
                        true
                    } else if source.duration_ms.is_some() && track.duration_ms.is_some() {
                        duration_agrees(source.duration_ms, track.duration_ms)
                    } else {
                        same_album
                    }
            });
        let first = candidates.next();
        match (first, candidates.next()) {
            (Some(_), Some(_)) => (None, "ambiguous"),
            (Some(_), None) if source.album.is_none() && source.duration_ms.is_none() => {
                (None, "possible")
            }
            (Some(track), None) => (Some(track.id.clone()), "metadata"),
            (None, _) => (None, "unresolved"),
        }
    }
}

impl LibraryCatalog {
    pub fn cached_online_candidates(
        &self,
        id: &str,
        key: &str,
    ) -> Result<Option<Vec<OnlineMatch>>, String> {
        let connection = self.connection()?;
        let source = match_source(&connection, id, key)?;
        let cached: Option<(String, String, i64)> = connection
            .query_row(
                "SELECT fingerprint, candidates_json, updated_at FROM bridge_online_search_cache
             WHERE playlist_id = ?1 AND item_key = ?2",
                params![id, key],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(|error| format!("Could not read cached matches: {error}"))?;
        let Some((fingerprint, json, updated)) = cached else {
            return Ok(None);
        };
        if fingerprint != match_fingerprint(&source)
            || unix_time_millis().saturating_sub(updated) > ONLINE_MATCH_CACHE_MILLIS
        {
            return Ok(None);
        }
        serde_json::from_str(&json)
            .map(Some)
            .map_err(|error| format!("Could not read cached matches: {error}"))
    }

    pub fn save_online_candidates(
        &self,
        id: &str,
        key: &str,
        tracks: Vec<OnlineTrackMetadata>,
    ) -> Result<Vec<OnlineMatch>, String> {
        if tracks.len() > MAX_ONLINE_CANDIDATES {
            return Err("Too many online match candidates.".into());
        }
        let connection = self.connection()?;
        let transaction = connection
            .unchecked_transaction()
            .map_err(|error| format!("Could not start match storage: {error}"))?;
        let source = match_source(&transaction, id, key)?;
        let mut seen = HashSet::new();
        let mut candidates: Vec<_> = tracks
            .into_iter()
            .filter(|track| {
                !track.id.is_empty() && !track.title.is_empty() && seen.insert(track.id.clone())
            })
            .map(|track| rank_online_track(&source, track))
            .collect();
        candidates.sort_by(|left, right| {
            right
                .score
                .cmp(&left.score)
                .then_with(|| left.track.id.cmp(&right.track.id))
        });
        let json = serde_json::to_string(&candidates)
            .map_err(|error| format!("Could not store match candidates: {error}"))?;
        let now = unix_time_millis();
        transaction.execute(
            "INSERT INTO bridge_online_search_cache(playlist_id, item_key, fingerprint, candidates_json, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT(playlist_id, item_key) DO UPDATE SET
             fingerprint = excluded.fingerprint, candidates_json = excluded.candidates_json, updated_at = excluded.updated_at",
            params![id, key, match_fingerprint(&source), json, now],
        ).map_err(|error| format!("Could not save match candidates: {error}"))?;
        let manual: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM bridge_online_matches WHERE playlist_id = ?1 AND item_key = ?2 AND selected = 1 AND manual = 1)",
            params![id, key], |row| row.get(0),
        ).map_err(|error| format!("Could not read the selected match: {error}"))?;
        if !manual {
            transaction.execute("UPDATE bridge_online_matches SET selected = 0 WHERE playlist_id = ?1 AND item_key = ?2", params![id, key])
                .map_err(|error| format!("Could not update the selected match: {error}"))?;
            if let Some(best) = candidates.first().filter(|best| {
                best.score >= 92 && candidates.get(1).is_none_or(|next| next.score < best.score)
            }) {
                store_online_match(&transaction, id, key, best, false)?;
            }
        }
        transaction
            .commit()
            .map_err(|error| format!("Could not finish saving matches: {error}"))?;
        Ok(candidates)
    }

    pub fn select_online_match(&self, id: &str, key: &str, track_id: &str) -> Result<(), String> {
        let connection = self.connection()?;
        let transaction = connection
            .unchecked_transaction()
            .map_err(|error| format!("Could not start match selection: {error}"))?;
        let json: String = transaction.query_row(
            "SELECT candidates_json FROM bridge_online_search_cache WHERE playlist_id = ?1 AND item_key = ?2",
            params![id, key], |row| row.get(0),
        ).optional().map_err(|error| format!("Could not read match candidates: {error}"))?
            .ok_or_else(|| "Search for candidates before selecting a match.".to_string())?;
        let candidates: Vec<OnlineMatch> = serde_json::from_str(&json)
            .map_err(|error| format!("Could not read match candidates: {error}"))?;
        let candidate = candidates
            .iter()
            .find(|candidate| candidate.track.id == track_id)
            .ok_or_else(|| "That match is no longer in the candidate list.".to_string())?;
        transaction.execute("UPDATE bridge_online_matches SET selected = 0 WHERE playlist_id = ?1 AND item_key = ?2", params![id, key])
            .map_err(|error| format!("Could not change the selected match: {error}"))?;
        let mut selected = candidate.clone();
        selected.manual = true;
        store_online_match(&transaction, id, key, &selected, true)?;
        transaction
            .commit()
            .map_err(|error| format!("Could not save the selected match: {error}"))
    }

    /// Copy resolved, visible tracks in Bridge order without changing the source.
    /// Repeating a copy into the same playlist leaves existing entries in place.
    pub fn copy_bridge_to_collection(
        &self,
        playlist_id: &str,
        collection_id: Option<&str>,
        new_name: Option<&str>,
    ) -> Result<BridgeCopySummary, String> {
        if collection_id.is_some() == new_name.is_some() {
            return Err("Choose an existing playlist or provide a new playlist name.".into());
        }
        let connection = self.connection()?;
        let transaction = connection
            .unchecked_transaction()
            .map_err(|error| format!("Could not start the playlist copy: {error}"))?;
        let source_exists = transaction
            .query_row(
                "SELECT 1 FROM bridge_playlists WHERE id = ?1",
                [playlist_id],
                |_| Ok(()),
            )
            .optional()
            .map_err(|error| format!("Could not find the Bridge playlist: {error}"))?
            .is_some();
        if !source_exists {
            return Err(
                "That Bridge playlist no longer exists. Refresh and select it again.".into(),
            );
        }
        let track_ids = {
            let mut statement = transaction
                .prepare(
                    "SELECT i.local_track_id FROM bridge_items i JOIN tracks t ON t.id = i.local_track_id
                     WHERE i.playlist_id = ?1 AND i.hidden = 0
                       AND (i.origin = 'local' OR i.source_present = 1)
                     ORDER BY i.local_position, i.item_key",
                )
                .map_err(|error| format!("Could not read resolved tracks: {error}"))?;
            let rows = statement
                .query_map([playlist_id], |row| row.get::<_, String>(0))
                .map_err(|error| format!("Could not read resolved tracks: {error}"))?;
            let mut seen = HashSet::new();
            let mut tracks = Vec::new();
            for row in rows {
                let track_id =
                    row.map_err(|error| format!("Could not read a resolved track: {error}"))?;
                if seen.insert(track_id.clone()) {
                    tracks.push(track_id);
                }
            }
            tracks
        };
        if track_ids.is_empty() {
            return Err(
                "Match at least one visible track to the local Library before copying.".into(),
            );
        }
        let now = unix_time_millis();
        let (id, name) = if let Some(id) = collection_id {
            let name = transaction
                .query_row(
                    "SELECT name FROM collections WHERE id = ?1 AND kind = 'playlist'",
                    [id],
                    |row| row.get::<_, String>(0),
                )
                .optional()
                .map_err(|error| format!("Could not find the destination playlist: {error}"))?
                .ok_or_else(|| {
                    "The destination playlist no longer exists. Refresh and choose another."
                        .to_string()
                })?;
            (id.to_string(), name)
        } else {
            let name = validate_collection_name(new_name.unwrap_or_default())?;
            let id = new_collection_id();
            transaction
                .execute(
                    "INSERT INTO collections(id, name, kind, created_at, updated_at) VALUES (?1, ?2, 'playlist', ?3, ?3)",
                    params![id, name, now],
                )
                .map_err(|error| collection_error("create", error))?;
            (id, name)
        };
        let mut position = transaction
            .query_row(
                "SELECT COALESCE(MAX(position) + 1, 0) FROM collection_items WHERE collection_id = ?1",
                [&id],
                |row| row.get::<_, i64>(0),
            )
            .map_err(|error| format!("Could not read the destination order: {error}"))?;
        let mut added = 0_u32;
        let mut already_present = 0_u32;
        for track_id in track_ids {
            let inserted = transaction
                .execute(
                    "INSERT INTO collection_items(collection_id, track_id, position) VALUES (?1, ?2, ?3)
                     ON CONFLICT(collection_id, track_id) DO NOTHING",
                    params![id, track_id, position],
                )
                .map_err(|error| format!("Could not copy a track to the playlist: {error}"))?;
            if inserted == 0 {
                already_present = already_present.saturating_add(1);
            } else {
                added = added.saturating_add(1);
                position = position
                    .checked_add(1)
                    .ok_or("The playlist order is full.")?;
            }
        }
        transaction
            .execute(
                "UPDATE collections SET updated_at = ?2 WHERE id = ?1",
                params![id, now],
            )
            .map_err(|error| format!("Could not update the destination playlist: {error}"))?;
        transaction
            .commit()
            .map_err(|error| format!("Could not save the playlist copy: {error}"))?;
        Ok(BridgeCopySummary {
            collection_id: id,
            name,
            added,
            already_present,
        })
    }

    /// Import the file explicitly selected in the native picker. Selecting it again refreshes it.
    pub fn import_rekordbox(&self, path: &Path) -> Result<BridgeImportSummary, String> {
        self.import_playlist_export(path, "rekordbox", rekordbox::parse)
    }

    /// Import a native-selected Traktor NML export without changing the source file.
    pub fn import_traktor(&self, path: &Path) -> Result<BridgeImportSummary, String> {
        self.import_playlist_export(path, "traktor", traktor::parse)
    }

    pub fn import_apple_music(&self, path: &Path) -> Result<BridgeImportSummary, String> {
        self.import_playlist_export(path, "apple music", apple::parse)
    }

    pub fn import_serato_crate(&self, path: &Path) -> Result<BridgeImportSummary, String> {
        self.commit_bridge_import(self.prepare_bridge_import(path, "serato")?)
    }

    fn prepare_serato_import(&self, path: &Path) -> Result<PreparedBridgeImport, String> {
        let canonical = path
            .canonicalize()
            .map_err(|_| "The selected Serato crate is unavailable.")?;
        let mut bytes = Vec::new();
        File::open(&canonical)
            .map_err(|_| "Could not open the Serato crate.")?
            .take(MAX_EXPORT_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "Could not read the Serato crate.")?;
        if bytes.len() as u64 > MAX_EXPORT_BYTES {
            return Err("The Serato crate exceeds the 32 MiB import limit.".into());
        }
        let name = canonical
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or("Serato crate");
        let playlists = serato::parse(&bytes, name)?;
        let file_name = canonical
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Serato crate");
        Ok(PreparedBridgeImport {
            provider: "serato".into(),
            file_identity: normalized_path(&canonical.to_string_lossy()),
            file_name: file_name.into(),
            source_server: None,
            source_path: canonical,
            source_digest: Sha256::digest(&bytes).into(),
            playlists,
            manual_matches: HashMap::new(),
        })
    }

    /// Import metadata from a user-selected OpenSubsonic JSON response.
    pub fn import_opensubsonic(&self, path: &Path) -> Result<BridgeImportSummary, String> {
        self.import_playlist_export(path, "opensubsonic", opensubsonic::parse)
    }

    pub fn import_spotify(&self, path: &Path) -> Result<BridgeImportSummary, String> {
        self.import_playlist_export(path, "spotify", spotify::parse)
    }

    pub fn import_youtube_music(&self, path: &Path) -> Result<BridgeImportSummary, String> {
        self.import_playlist_export(path, "youtube music", youtube::parse)
    }

    pub fn import_tidal_csv(&self, path: &Path) -> Result<BridgeImportSummary, String> {
        self.import_playlist_export(path, "tidal", interchange::parse_tidal)
    }

    pub fn import_interchange_csv(&self, path: &Path) -> Result<BridgeImportSummary, String> {
        self.import_playlist_export(path, "custom csv", interchange::parse_custom)
    }

    fn import_playlist_export(
        &self,
        path: &Path,
        provider: &str,
        parse: fn(&str) -> Result<Vec<SourcePlaylist>, String>,
    ) -> Result<BridgeImportSummary, String> {
        self.commit_bridge_import(self.prepare_playlist_export(path, provider, parse)?)
    }

    fn prepare_playlist_export(
        &self,
        path: &Path,
        provider: &str,
        parse: fn(&str) -> Result<Vec<SourcePlaylist>, String>,
    ) -> Result<PreparedBridgeImport, String> {
        let canonical = path
            .canonicalize()
            .map_err(|_| format!("The selected {provider} export is unavailable."))?;
        let file = File::open(&canonical)
            .map_err(|_| format!("Could not open the selected {provider} export."))?;
        let mut bytes = Vec::new();
        file.take(MAX_EXPORT_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| format!("Could not read the selected {provider} export."))?;
        if bytes.len() as u64 > MAX_EXPORT_BYTES {
            return Err(format!(
                "The {provider} export exceeds the 32 MiB import limit."
            ));
        }
        let xml = std::str::from_utf8(&bytes)
            .map_err(|_| format!("Export the {provider} playlist file as UTF-8 and try again."))?;
        let mut playlists = parse(xml.trim_start_matches('\u{feff}'))?;
        let file_identity = normalized_path(&canonical.to_string_lossy());
        let file_name = canonical
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Playlist export");
        if provider == "youtube music" {
            for playlist in &mut playlists {
                if playlist.key == "playlist" {
                    let stem = canonical
                        .file_stem()
                        .and_then(|name| name.to_str())
                        .unwrap_or("Playlist");
                    playlist.name = stem.strip_suffix("-videos").unwrap_or(stem).to_owned();
                }
            }
        }
        if provider == "soundiiz tidal" {
            if let Some(playlist) = playlists.first_mut() {
                playlist.name = canonical
                    .file_stem()
                    .and_then(|name| name.to_str())
                    .unwrap_or("Soundiiz playlist")
                    .to_owned();
            }
        }
        let source_server = (provider == "opensubsonic")
            .then(|| opensubsonic::server_type(xml))
            .flatten();
        Ok(PreparedBridgeImport {
            provider: provider.into(),
            file_identity,
            file_name: file_name.into(),
            source_server,
            source_path: canonical,
            source_digest: Sha256::digest(&bytes).into(),
            playlists,
            manual_matches: HashMap::new(),
        })
    }

    pub fn prepare_bridge_import(
        &self,
        path: &Path,
        provider: &str,
    ) -> Result<PreparedBridgeImport, String> {
        let parse: fn(&str) -> Result<Vec<SourcePlaylist>, String> = match provider {
            "serato" => return self.prepare_serato_import(path),
            "rekordbox" => rekordbox::parse,
            "traktor" => traktor::parse,
            "apple music" => apple::parse,
            "opensubsonic" => opensubsonic::parse,
            "soundiiz tidal" => soundiiz::parse_playlist,
            "spotify" => spotify::parse,
            "youtube music" => youtube::parse,
            "tidal" => interchange::parse_tidal,
            "custom csv" => interchange::parse_custom,
            _ => return Err("Choose a supported playlist export format.".into()),
        };
        self.prepare_playlist_export(path, provider, parse)
    }

    pub fn bridge_import_preview(
        &self,
        prepared: &PreparedBridgeImport,
    ) -> Result<BridgeImportPreview, String> {
        let connection = self.connection()?;
        let existing_playlists = connection
            .query_row(
                "SELECT count(*) FROM bridge_playlists WHERE provider = ?1 AND source_file_key = ?2",
                params![prepared.provider, prepared.file_identity],
                |row| row.get(0),
            )
            .map_err(|error| format!("Could not inspect existing imports: {error}"))?;
        let local = LocalIndex::read(&connection)?;
        let mut matched = 0;
        let mut possible = 0;
        let mut ambiguous = 0;
        let mut unmatched = 0;
        for item in prepared
            .playlists
            .iter()
            .flat_map(|playlist| &playlist.items)
        {
            match local.resolve(item).1 {
                "path" | "metadata" => matched += 1,
                "possible" => possible += 1,
                "ambiguous" => ambiguous += 1,
                _ => unmatched += 1,
            }
        }
        Ok(BridgeImportPreview {
            file_name: prepared.file_name.clone(),
            source_server: prepared.source_server.clone(),
            playlists: prepared.playlists.len() as u32,
            entries: prepared
                .playlists
                .iter()
                .map(|playlist| playlist.items.len() as u32)
                .sum(),
            existing_playlists,
            matched,
            possible,
            ambiguous,
            unmatched,
            names: prepared
                .playlists
                .iter()
                .take(20)
                .map(|playlist| playlist.name.clone())
                .collect(),
        })
    }

    pub fn bridge_review_page(
        &self,
        prepared: &PreparedBridgeImport,
        offset: u32,
        limit: u32,
    ) -> Result<BridgeReviewPage, String> {
        let connection = self.connection()?;
        let local = LocalIndex::read(&connection)?;
        let total = prepared
            .playlists
            .iter()
            .map(|p| p.items.len())
            .sum::<usize>();
        let mut seen = HashSet::new();
        let mut items = Vec::new();
        let mut index = 0usize;
        for playlist in &prepared.playlists {
            seen.clear();
            for (position, item) in playlist.items.iter().enumerate() {
                let duplicate = !seen.insert(item.source_id.as_str());
                if index >= offset as usize && items.len() < limit.clamp(1, MAX_PAGE_SIZE) as usize
                {
                    let manual = prepared
                        .manual_matches
                        .get(&(playlist.key.clone(), item.key.clone()));
                    let (local_track_id, kind) = match manual {
                        Some(id) => (Some(id.clone()), "manual"),
                        None => local.resolve(item),
                    };
                    let local_load_supported = local_track_id.as_ref().and_then(|id| {
                        local
                            .tracks
                            .iter()
                            .find(|track| track.id == *id)
                            .map(|track| track.load_supported)
                    });
                    items.push(BridgeReviewRow {
                        playlist_key: playlist.key.clone(),
                        source_playlist_key: playlist.key.clone(),
                        playlist_name: playlist.name.clone(),
                        item_key: item.key.clone(),
                        position: position as u32,
                        title: item.title.clone(),
                        artist: item.artist.clone(),
                        album: item.album.clone(),
                        isrc: item.isrc.clone(),
                        match_kind: kind.into(),
                        local_track_id,
                        local_load_supported,
                        duplicate,
                        incomplete: item.artist.is_none() || item.title.starts_with("Unavailable "),
                        issue: if item.source_id.starts_with("invalid:") {
                            Some(item.title.clone())
                        } else {
                            None
                        },
                    });
                }
                index += 1;
            }
        }
        Ok(BridgeReviewPage {
            items,
            total: total as u32,
        })
    }

    pub fn bridge_review_match(
        &self,
        prepared: &mut PreparedBridgeImport,
        playlist_key: &str,
        item_key: &str,
        track_id: Option<&str>,
    ) -> Result<(), String> {
        if !prepared
            .playlists
            .iter()
            .any(|p| p.key == playlist_key && p.items.iter().any(|i| i.key == item_key))
        {
            return Err("This entry is no longer in the preview.".into());
        }
        let key = (playlist_key.to_owned(), item_key.to_owned());
        if let Some(id) = track_id {
            let connection = self.connection()?;
            let exists: bool = connection
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM tracks WHERE id = ?1 AND missing = 0)",
                    [id],
                    |row| row.get(0),
                )
                .map_err(|error| format!("Could not check the selected local track: {error}"))?;
            if !exists {
                return Err("The selected local track is unavailable.".into());
            }
            prepared.manual_matches.insert(key, id.to_owned());
        } else {
            prepared.manual_matches.remove(&key);
        }
        Ok(())
    }

    pub fn commit_bridge_import(
        &self,
        prepared: PreparedBridgeImport,
    ) -> Result<BridgeImportSummary, String> {
        if selected_file_digest(&prepared.source_path, &prepared.provider)?
            != prepared.source_digest
        {
            return Err(
                "The selected source changed after review. Select it again before confirming."
                    .into(),
            );
        }
        self.persist_bridge_playlists(
            &prepared.provider,
            &prepared.file_identity,
            &prepared.file_name,
            prepared.playlists,
            None,
            &prepared.manual_matches,
        )
    }

    pub fn import_audius_playlist(
        &self,
        playlist: AudiusPlaylistInput,
    ) -> Result<BridgeImportSummary, String> {
        if playlist.id.trim().is_empty() || playlist.name.trim().is_empty() {
            return Err("Audius did not return a playlist identity and name.".into());
        }
        if playlist.tracks.len() > 50_000 {
            return Err("This playlist exceeds the 50,000 entry import limit.".into());
        }
        let mut occurrences = HashMap::<String, usize>::new();
        let mut items = Vec::with_capacity(playlist.tracks.len());
        for track in &playlist.tracks {
            if track.id.trim().is_empty() || track.title.trim().is_empty() {
                return Err("An Audius playlist entry has no track identity or title.".into());
            }
            let source_id = format!("audius:{}", track.id);
            let occurrence = occurrences.entry(source_id.clone()).or_default();
            let key = identity_hash(&[&source_id, &occurrence.to_string()]);
            *occurrence += 1;
            items.push(SourceTrack {
                artwork_url: None,
                source_url: None,
                key,
                source_id,
                title: track.title.clone(),
                artist: track.artist.clone(),
                album: track.album.clone(),
                duration_ms: track.duration_ms.filter(|duration| *duration >= 0),
                isrc: track.isrc.clone(),
                location: track.permalink.clone(),
            });
        }
        let identity = format!("audius:{}", playlist.id);
        let source = SourcePlaylist {
            smart: None,
            key: playlist.id.clone(),
            legacy_key: None,
            name: playlist.name.clone(),
            items,
        };
        self.persist_bridge_playlists(
            "audius",
            &identity,
            playlist.permalink.as_deref().unwrap_or("Audius"),
            vec![source],
            Some(&playlist),
            &HashMap::new(),
        )
    }

    fn persist_bridge_playlists(
        &self,
        provider: &str,
        file_identity: &str,
        file_name: &str,
        playlists: Vec<SourcePlaylist>,
        online: Option<&AudiusPlaylistInput>,
        manual_matches: &HashMap<(String, String), String>,
    ) -> Result<BridgeImportSummary, String> {
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction()
            .map_err(|error| format!("Could not start the playlist import: {error}"))?;
        let local = LocalIndex::read(&transaction)?;
        let imported_metadata = if provider == "youtube music" {
            let mut statement = transaction
                .prepare(
                    "SELECT i.source_track_id, i.title, i.artist, i.album, i.duration_ms
                 FROM bridge_items i JOIN bridge_playlists p ON p.id = i.playlist_id
                 WHERE p.provider = ?1 AND i.source_track_id IS NOT NULL
                   AND i.title <> 'Unavailable YouTube item' ORDER BY p.synced_at DESC",
                )
                .map_err(|error| format!("Could not read imported track metadata: {error}"))?;
            let rows = statement
                .query_map([provider], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        (
                            row.get::<_, String>(1)?,
                            row.get::<_, Option<String>>(2)?,
                            row.get::<_, Option<String>>(3)?,
                            row.get::<_, Option<i64>>(4)?,
                        ),
                    ))
                })
                .map_err(|error| format!("Could not read imported track metadata: {error}"))?;
            let mut metadata = HashMap::new();
            for row in rows {
                let (key, track) = row
                    .map_err(|error| format!("Could not read imported track metadata: {error}"))?;
                metadata.entry(key).or_insert(track);
            }
            metadata
        } else {
            HashMap::new()
        };
        let mut playlists = playlists;
        reconcile_unstable_playlist_keys(&transaction, provider, file_identity, &mut playlists)?;
        transaction.execute(
            "UPDATE bridge_playlists SET source_present = 0 WHERE provider = ?1 AND source_file_key = ?2",
            params![provider, file_identity],
        ).map_err(|error| format!("Could not refresh the source playlist list: {error}"))?;
        let mut summary = BridgeImportSummary {
            playlists: 0,
            entries: 0,
            resolved: 0,
        };
        for playlist in playlists {
            let id = identity_hash(&[provider, file_identity, &playlist.key]);
            transaction.execute(
                "INSERT INTO bridge_playlists(id, provider, source_key, source_name, source_file_name, synced_at, source_file_key)
                 VALUES (?1, ?6, ?2, ?3, ?4, ?5, ?7)
                 ON CONFLICT(id) DO UPDATE SET source_name = excluded.source_name,
                     source_file_name = excluded.source_file_name, synced_at = excluded.synced_at, source_present = 1",
                params![id, playlist.key, playlist.name, file_name, unix_time_millis(), provider, file_identity],
            ).map_err(|error| format!("Could not save the imported playlist: {error}"))?;
            let smart = playlist
                .smart
                .as_ref()
                .map(serde_json::to_string)
                .transpose()
                .map_err(|error| format!("Could not encode the Smartlist definition: {error}"))?;
            transaction
                .execute(
                    "UPDATE bridge_playlists SET smart_definition = ?2 WHERE id = ?1",
                    params![id, smart],
                )
                .map_err(|error| format!("Could not save the Smartlist definition: {error}"))?;
            if let Some(remote) = online {
                transaction
                    .execute(
                        "UPDATE bridge_playlists SET source_artwork_url = ?2 WHERE id = ?1",
                        params![id, remote.artwork_url],
                    )
                    .map_err(|error| {
                        format!("Could not save playlist artwork metadata: {error}")
                    })?;
            }
            transaction.execute(
                "UPDATE bridge_items SET source_present = 0 WHERE playlist_id = ?1 AND origin = 'source'",
                [&id],
            ).map_err(|error| format!("Could not refresh the playlist snapshot: {error}"))?;
            let next_position: i64 = transaction.query_row(
                "SELECT coalesce(max(local_position) + 1, 0) FROM bridge_items WHERE playlist_id = ?1",
                [&id], |row| row.get(0),
            ).map_err(|error| format!("Could not read the local playlist order: {error}"))?;
            summary.playlists += 1;
            for ((next_position, position), mut item) in
                (next_position..).zip(0_i64..).zip(playlist.items)
            {
                if item.title == "Unavailable YouTube item" {
                    if let Some((title, artist, album, duration)) =
                        imported_metadata.get(&item.source_id)
                    {
                        item.title = title.clone();
                        item.artist = artist.clone();
                        item.album = album.clone();
                        item.duration_ms = *duration;
                    }
                }
                let (track_id, match_kind) =
                    match manual_matches.get(&(playlist.key.clone(), item.key.clone())) {
                        Some(id) if local.tracks.iter().any(|track| track.id == *id) => {
                            (Some(id.clone()), "manual")
                        }
                        Some(_) => {
                            return Err(
                                "A selected local track changed. Review the import again.".into()
                            )
                        }
                        None => local.resolve(&item),
                    };
                transaction.execute(
                    "INSERT INTO bridge_items(playlist_id, item_key, origin, source_track_id,
                         source_location, title, artist, album, duration_ms, source_position,
                         source_present, local_position, local_track_id, match_kind)
                     VALUES (?1, ?2, 'source', ?3, ?4, ?5, ?6, ?7, ?8, ?9, 1, ?10, ?11, ?12)
                     ON CONFLICT(playlist_id, item_key) DO UPDATE SET
                         source_track_id = excluded.source_track_id, source_location = excluded.source_location,
                         title = excluded.title, artist = excluded.artist, album = excluded.album,
                         duration_ms = excluded.duration_ms, source_position = excluded.source_position,
                         source_present = 1,
                         local_track_id = CASE WHEN bridge_items.match_kind IN ('manual', 'ignored')
                             AND bridge_items.title IS excluded.title AND bridge_items.artist IS excluded.artist
                             AND bridge_items.album IS excluded.album AND bridge_items.duration_ms IS excluded.duration_ms
                             THEN bridge_items.local_track_id ELSE excluded.local_track_id END,
                         match_kind = CASE WHEN bridge_items.match_kind IN ('manual', 'ignored')
                             AND bridge_items.title IS excluded.title AND bridge_items.artist IS excluded.artist
                             AND bridge_items.album IS excluded.album AND bridge_items.duration_ms IS excluded.duration_ms
                             THEN bridge_items.match_kind ELSE excluded.match_kind END",
                    params![id, item.key, item.source_id, item.location, item.title, item.artist,
                        item.album, item.duration_ms, position, next_position, track_id, match_kind],
                ).map_err(|error| format!("Could not save an imported playlist entry: {error}"))?;
                if let Some(track) = online.and_then(|remote| remote.tracks.get(position as usize))
                {
                    let metadata = serde_json::to_string(track)
                        .map_err(|error| format!("Could not store track metadata: {error}"))?;
                    transaction
                        .execute(
                            "UPDATE bridge_items SET source_metadata = ?3, artwork_url = ?4
                         WHERE playlist_id = ?1 AND item_key = ?2",
                            params![id, item.key, metadata, track.artwork_url],
                        )
                        .map_err(|error| {
                            format!("Could not save online track metadata: {error}")
                        })?;
                } else if item.isrc.is_some()
                    || item.artwork_url.is_some()
                    || item.source_url.is_some()
                {
                    let metadata = OnlineTrackMetadata {
                        id: item.source_id.clone(),
                        title: item.title.clone(),
                        artist: item.artist.clone(),
                        artists: item.artist.iter().cloned().collect(),
                        album: item.album.clone(),
                        duration_ms: item.duration_ms,
                        artwork_url: item.artwork_url.clone(),
                        permalink: item.source_url.clone(),
                        isrc: item.isrc.clone(),
                    };
                    let json = serde_json::to_string(&metadata)
                        .map_err(|error| format!("Could not store track metadata: {error}"))?;
                    transaction.execute(
                        "UPDATE bridge_items SET source_metadata = ?3, artwork_url = ?4 WHERE playlist_id = ?1 AND item_key = ?2",
                        params![id, item.key, json, item.artwork_url],
                    ).map_err(|error| format!("Could not save track identifiers: {error}"))?;
                } else {
                    transaction.execute(
                        "UPDATE bridge_items SET source_metadata = NULL, artwork_url = NULL WHERE playlist_id = ?1 AND item_key = ?2",
                        params![id, item.key],
                    ).map_err(|error| format!("Could not update track identifiers: {error}"))?;
                }
                summary.entries += 1;
            }
            let customized: bool = transaction
                .query_row(
                    "SELECT order_customized FROM bridge_playlists WHERE id = ?1",
                    [&id],
                    |row| row.get(0),
                )
                .map_err(|error| format!("Could not read playlist order preferences: {error}"))?;
            if !customized {
                follow_source_order(&transaction, &id)?;
            }
            let resolved: u32 = transaction
                .query_row(
                    "SELECT count(*) FROM bridge_items WHERE playlist_id = ?1
                 AND origin = 'source' AND source_present = 1 AND local_track_id IS NOT NULL",
                    [&id],
                    |row| row.get(0),
                )
                .map_err(|error| format!("Could not count matched playlist entries: {error}"))?;
            summary.resolved += resolved;
        }
        transaction
            .commit()
            .map_err(|error| format!("Could not finish the playlist import: {error}"))?;
        Ok(summary)
    }

    pub fn bridge_playlists(&self) -> Result<Vec<BridgePlaylist>, String> {
        let connection = self.connection()?;
        let mut statement = connection.prepare(
            "SELECT p.id, p.provider, p.source_key, p.source_name, p.source_file_name,
                    p.source_artwork_url, coalesce(p.local_name, p.source_name), count(i.item_key),
                    coalesce(sum(CASE WHEN i.local_track_id IS NOT NULL THEN 1 ELSE 0 END), 0), p.synced_at,
                    p.source_present, p.smart_definition
             FROM bridge_playlists p LEFT JOIN bridge_items i ON i.playlist_id = p.id
             GROUP BY p.id ORDER BY coalesce(p.local_name, p.source_name) COLLATE NOCASE, p.id"
        ).map_err(|error| format!("Could not read imported playlists: {error}"))?;
        let rows = statement
            .query_map([], playlist_from_row)
            .map_err(|error| format!("Could not read imported playlists: {error}"))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Could not read an imported playlist: {error}"))
    }

    pub fn bridge_playlist(
        &self,
        id: &str,
        offset: u32,
        limit: u32,
    ) -> Result<BridgePlaylistDetail, String> {
        let playlist = self
            .bridge_playlists()?
            .into_iter()
            .find(|playlist| playlist.id == id)
            .ok_or_else(|| "This imported playlist is no longer available.".to_string())?;
        let connection = self.connection()?;
        let total: u32 = connection
            .query_row(
                "SELECT count(*) FROM bridge_items WHERE playlist_id = ?1",
                [id],
                |row| row.get(0),
            )
            .map_err(|error| format!("Could not count playlist entries: {error}"))?;
        let mut statement = connection.prepare(
            "SELECT i.item_key, i.origin, i.source_track_id, i.artwork_url, i.title, i.artist, i.album,
                    i.duration_ms, i.source_position, i.source_present, i.local_track_id, i.match_kind,
                    i.hidden, i.note, coalesce(t.load_supported, 0), coalesce(t.missing, 1),
                    (SELECT count(DISTINCT p2.provider) FROM bridge_items i2
                     JOIN bridge_playlists p2 ON p2.id = i2.playlist_id
                     WHERE i2.local_track_id = i.local_track_id AND i2.origin = 'source'
                       AND i2.source_present = 1 AND p2.source_present = 1 AND p2.provider <> p.provider),
                    i.source_metadata,
                    (SELECT m.candidate_json FROM bridge_online_matches m
                     WHERE m.playlist_id = i.playlist_id AND m.item_key = i.item_key AND m.selected = 1),
                    i.source_location
             FROM bridge_items i JOIN bridge_playlists p ON p.id = i.playlist_id
             LEFT JOIN tracks t ON t.id = i.local_track_id
             WHERE i.playlist_id = ?1 ORDER BY i.local_position, i.item_key LIMIT ?2 OFFSET ?3"
        ).map_err(|error| format!("Could not read playlist entries: {error}"))?;
        let rows = statement
            .query_map(params![id, limit.clamp(1, MAX_PAGE_SIZE), offset], |row| {
                Ok(BridgeItem {
                    key: row.get(0)?,
                    origin: row.get(1)?,
                    source_track_id: row.get(2)?,
                    artwork_url: row.get(3)?,
                    title: row.get(4)?,
                    artist: row.get(5)?,
                    album: row.get(6)?,
                    duration_ms: row.get(7)?,
                    source_position: row.get(8)?,
                    source_present: row.get::<_, i64>(9)? != 0,
                    local_track_id: row.get(10)?,
                    match_kind: row.get(11)?,
                    hidden: row.get::<_, i64>(12)? != 0,
                    note: row.get(13)?,
                    load_supported: row.get::<_, i64>(14)? != 0,
                    missing: row.get::<_, i64>(15)? != 0,
                    other_provider_count: row.get(16)?,
                    source_metadata: optional_json(row, 17)?,
                    online_match: optional_json(row, 18)?,
                    source_location: row.get(19)?,
                })
            })
            .map_err(|error| format!("Could not read playlist entries: {error}"))?;
        let items = rows
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Could not read a playlist entry: {error}"))?;
        Ok(BridgePlaylistDetail {
            playlist,
            items,
            total,
            offset,
        })
    }

    pub fn rename_bridge_playlist(&self, id: &str, name: &str) -> Result<(), String> {
        let name = super::validate_collection_name(name)?;
        let changed = self
            .connection()?
            .execute(
                "UPDATE bridge_playlists SET local_name = ?2 WHERE id = ?1",
                params![id, name],
            )
            .map_err(|error| format!("Could not rename the local playlist: {error}"))?;
        require_changed(changed)
    }

    pub fn update_bridge_item(
        &self,
        id: &str,
        key: &str,
        hidden: bool,
        note: &str,
    ) -> Result<(), String> {
        if note.chars().count() > MAX_NOTE_CHARS {
            return Err(format!(
                "Playlist notes must be {MAX_NOTE_CHARS} characters or fewer."
            ));
        }
        let changed = self.connection()?.execute(
            "UPDATE bridge_items SET hidden = ?3, note = ?4 WHERE playlist_id = ?1 AND item_key = ?2",
            params![id, key, i64::from(hidden), note],
        ).map_err(|error| format!("Could not update the local playlist entry: {error}"))?;
        require_changed(changed)
    }

    pub fn set_bridge_match(
        &self,
        id: &str,
        key: &str,
        track_id: Option<&str>,
    ) -> Result<(), String> {
        let connection = self.connection()?;
        if let Some(track_id) = track_id {
            let exists: bool = connection
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM tracks WHERE id = ?1 AND missing = 0)",
                    [track_id],
                    |row| row.get(0),
                )
                .map_err(|error| format!("Could not check the selected local track: {error}"))?;
            if !exists {
                return Err("The selected local track is unavailable.".into());
            }
        }
        let changed = connection
            .execute(
                "UPDATE bridge_items SET local_track_id = ?3, match_kind = ?4
             WHERE playlist_id = ?1 AND item_key = ?2 AND origin = 'source'",
                params![
                    id,
                    key,
                    track_id,
                    if track_id.is_some() {
                        "manual"
                    } else {
                        "ignored"
                    }
                ],
            )
            .map_err(|error| format!("Could not save the playlist match: {error}"))?;
        require_changed(changed)
    }

    pub fn retry_bridge_match(&self, id: &str, key: &str) -> Result<(), String> {
        let connection = self.connection()?;
        let source = connection.query_row(
            "SELECT coalesce(source_track_id, ''), title, artist, album, duration_ms, source_location
             FROM bridge_items WHERE playlist_id = ?1 AND item_key = ?2 AND origin = 'source'",
            params![id, key], |row| Ok(SourceTrack {
                artwork_url: None,
                source_url: None,
                key: key.to_owned(), source_id: row.get(0)?, title: row.get(1)?,
                artist: row.get(2)?, album: row.get(3)?, duration_ms: row.get(4)?, isrc: None, location: row.get(5)?,
            }),
        ).optional().map_err(|error| format!("Could not read the imported entry: {error}"))?
            .ok_or_else(|| "This imported entry is no longer available.".to_string())?;
        let (track_id, kind) = LocalIndex::read(&connection)?.resolve(&source);
        let changed = connection
            .execute(
                "UPDATE bridge_items SET local_track_id = ?3, match_kind = ?4
             WHERE playlist_id = ?1 AND item_key = ?2 AND origin = 'source'",
                params![id, key, track_id, kind],
            )
            .map_err(|error| format!("Could not retry the playlist match: {error}"))?;
        require_changed(changed)
    }

    pub fn bridge_match_candidates(
        &self,
        id: &str,
        key: &str,
    ) -> Result<Vec<BridgeMatchCandidate>, String> {
        let connection = self.connection()?;
        let source: (String, Option<String>, Option<i64>) = connection
            .query_row(
                "SELECT title, artist, duration_ms FROM bridge_items
             WHERE playlist_id = ?1 AND item_key = ?2 AND origin = 'source'",
                params![id, key],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(|error| format!("Could not read the imported entry: {error}"))?
            .ok_or_else(|| "This imported entry is no longer available.".to_string())?;
        let index = LocalIndex::read(&connection)?;
        let mut candidates = Vec::new();
        for track in index.tracks {
            let title = normalized_name(&source.0) == normalized_name(&track.title);
            let artist = matches!((&source.1, &track.artist),
                (Some(a), Some(b)) if normalized_name(a) == normalized_name(b));
            if !title {
                continue;
            }
            let duration = duration_agrees(source.2, track.duration_ms);
            let mut reasons = Vec::new();
            if title {
                reasons.push("same title");
            }
            if artist {
                reasons.push("same artist");
            }
            if duration {
                reasons.push("similar duration");
            }
            let score = u8::from(title) * 4 + u8::from(artist) * 2 + u8::from(duration);
            candidates.push((
                score,
                BridgeMatchCandidate {
                    track_id: track.id,
                    title: track.title,
                    artist: track.artist,
                    album: track.album,
                    duration_ms: track.duration_ms,
                    reason: reasons.join(", "),
                    load_supported: track.load_supported,
                },
            ));
        }
        candidates.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.title.cmp(&b.1.title))
                .then_with(|| a.1.track_id.cmp(&b.1.track_id))
        });
        Ok(candidates
            .into_iter()
            .take(20)
            .map(|(_, candidate)| candidate)
            .collect())
    }

    pub fn add_bridge_local_track(&self, id: &str, track_id: &str) -> Result<(), String> {
        let connection = self.connection()?;
        let track: (String, Option<String>, Option<String>, Option<f64>) = connection
            .query_row(
                "SELECT coalesce(user_title, title), coalesce(user_artist, artist),
                    coalesce(user_album, album), duration_seconds FROM tracks WHERE id = ?1",
                [track_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()
            .map_err(|error| format!("Could not read the local track: {error}"))?
            .ok_or_else(|| "That track is no longer in the library.".to_string())?;
        let exists: bool = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM bridge_items WHERE playlist_id = ?1 AND local_track_id = ?2 AND hidden = 0)",
            params![id, track_id], |row| row.get(0),
        ).map_err(|error| format!("Could not check playlist membership: {error}"))?;
        if exists {
            return Err("This local track is already in the playlist.".into());
        }
        let key = format!("local:{track_id}");
        connection.execute(
            "INSERT INTO bridge_items(playlist_id, item_key, origin, title, artist, album, duration_ms,
                 source_present, local_position, local_track_id, match_kind)
             VALUES (?1, ?2, 'local', ?3, ?4, ?5, ?6, 1,
                 (SELECT coalesce(max(local_position) + 1, 0) FROM bridge_items WHERE playlist_id = ?1), ?7, 'local')
             ON CONFLICT(playlist_id, item_key) DO UPDATE SET hidden = 0, local_track_id = excluded.local_track_id",
            params![id, key, track.0, track.1, track.2, track.3.map(|seconds| (seconds * 1_000.0).round() as i64), track_id],
        ).map_err(|error| format!("Could not add the local track to the playlist: {error}"))?;
        Ok(())
    }

    pub fn move_bridge_item(&self, id: &str, key: &str, delta: i32) -> Result<(), String> {
        if !matches!(delta, -1 | 1) {
            return Err("Move an entry one position up or down.".into());
        }
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction()
            .map_err(|error| format!("Could not start reordering the playlist: {error}"))?;
        let mut statement = transaction.prepare(
            "SELECT item_key FROM bridge_items WHERE playlist_id = ?1 ORDER BY local_position, item_key"
        ).map_err(|error| format!("Could not read playlist order: {error}"))?;
        let mut keys = statement
            .query_map([id], |row| row.get::<_, String>(0))
            .map_err(|error| format!("Could not read playlist order: {error}"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Could not read a playlist entry: {error}"))?;
        drop(statement);
        let index = keys
            .iter()
            .position(|entry| entry == key)
            .ok_or_else(|| "This playlist entry is no longer available.".to_string())?;
        let target = index as i64 + i64::from(delta);
        if target < 0 || target >= keys.len() as i64 {
            return Err("The entry is already at the end of the playlist.".into());
        }
        keys.swap(index, target as usize);
        transaction
            .execute(
                "UPDATE bridge_playlists SET order_customized = 1 WHERE id = ?1",
                [id],
            )
            .map_err(|error| format!("Could not save the playlist order preference: {error}"))?;
        for (position, key) in keys.iter().enumerate() {
            transaction.execute(
                "UPDATE bridge_items SET local_position = ?3 WHERE playlist_id = ?1 AND item_key = ?2",
                params![id, key, position as i64],
            ).map_err(|error| format!("Could not save playlist order: {error}"))?;
        }
        transaction
            .commit()
            .map_err(|error| format!("Could not save playlist order: {error}"))
    }
}

fn follow_source_order(connection: &Connection, id: &str) -> Result<(), String> {
    let mut statement = connection.prepare(
        "SELECT item_key FROM bridge_items WHERE playlist_id = ?1
         ORDER BY CASE WHEN origin = 'source' AND source_present = 1 THEN 0 ELSE 1 END,
                  CASE WHEN origin = 'source' AND source_present = 1 THEN source_position ELSE local_position END,
                  item_key",
    ).map_err(|error| format!("Could not read the refreshed playlist order: {error}"))?;
    let keys = statement
        .query_map([id], |row| row.get::<_, String>(0))
        .map_err(|error| format!("Could not read the refreshed playlist order: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not read a refreshed playlist entry: {error}"))?;
    drop(statement);
    for (position, key) in keys.iter().enumerate() {
        connection.execute(
            "UPDATE bridge_items SET local_position = ?3 WHERE playlist_id = ?1 AND item_key = ?2",
            params![id, key, position as i64],
        ).map_err(|error| format!("Could not save the refreshed playlist order: {error}"))?;
    }
    Ok(())
}

fn require_changed(changed: usize) -> Result<(), String> {
    if changed == 0 {
        Err("This playlist entry is no longer available. Refresh and retry.".into())
    } else {
        Ok(())
    }
}

fn playlist_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<BridgePlaylist> {
    let provider: String = row.get(1)?;
    let file_name: String = row.get(4)?;
    // Serato encodes regular subcrate ancestry in the crate filename.
    let source_hierarchy = if provider == "serato" {
        let stem = Path::new(&file_name)
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        let parts: Vec<String> = stem.split("%%").map(str::to_owned).collect();
        (parts.len() > 1 && parts.iter().all(|part| !part.is_empty())).then_some(parts)
    } else {
        None
    };
    Ok(BridgePlaylist {
        id: row.get(0)?,
        provider,
        source_key: row.get(2)?,
        source_name: row.get(3)?,
        source_file_name: file_name,
        source_hierarchy,
        source_artwork_url: row.get(5)?,
        name: row.get(6)?,
        item_count: row.get(7)?,
        resolved_count: row.get(8)?,
        synced_at: row.get(9)?,
        source_present: row.get::<_, i64>(10)? != 0,
        smart_definition: optional_json(row, 11)?,
    })
}
