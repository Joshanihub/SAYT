//! Durable local music catalog, bounded metadata scanning, and user collections.
//!
//! The catalog stores references to source files. It never edits, moves, or copies
//! audio. Track identity is a SHA-256 digest of the complete file bytes.

use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc,
    },
    time::{SystemTime, UNIX_EPOCH},
};

mod analysis_pcm;
mod beatgrid_analysis;
mod beatgrid_catalog;
mod bpm_analysis;
mod bridge;
mod key_analysis;
mod key_catalog;
mod marker_analysis;
mod marker_catalog;
mod phrase_analysis;
mod phrase_catalog;
pub use beatgrid_analysis::{
    DownbeatEvidence, GridConfidence, GridEstimate, GridStatus, TempoAlternative,
};
pub use beatgrid_catalog::BeatgridAnalysisRecord;
pub use bridge::{
    prepare_offline_opensubsonic, AudiusPlaylistInput, BridgeCopySummary, BridgeImportPreview,
    BridgeImportSummary, BridgeItem, BridgeMatchCandidate, BridgePlaylist, BridgePlaylistDetail,
    BridgeReviewPage, BridgeReviewRow, CollectionMember, CollectionPage, OfflineImportPreview,
    OfflineLibrary, OfflinePage, OfflinePlaylist, OfflineTrack, OnlineMatch, OnlineTrackMetadata,
    PreparedBridgeImport, PreparedOfflineImport, PreparedSoundiizCollection, RelatedEntity,
    SmartDefinition, SoundiizCollectionPreview, SourceCollection,
};
pub use key_analysis::{KeyAlternative, KeyEstimate, KeyMode, MusicalKey};
pub use key_catalog::{KeyAnalysisRecord, KeyPreparation};
pub use marker_analysis::{
    MarkerAcceptance, MarkerAnalysisProgress, MarkerAnalysisRecord, MarkerConfidence,
    MarkerEvidence, MarkerPreparation, MarkerSuggestion, MarkerSuggestionStatus,
    MarkerSuggestionType,
};
pub use phrase_analysis::{PhraseAlignment, PhraseBoundaryEvidence, PhraseConfidence};
pub use phrase_catalog::{
    PhraseAnalysisRecord, PhrasePreparation, PhraseProposal, PhraseProposalStatus,
};

use base64::{engine::general_purpose::STANDARD as BASE64_STANDARD, Engine as _};
use hound::{SampleFormat, WavReader};
use lofty::{
    config::ParseOptions,
    file::{AudioFile, TaggedFileExt},
    prelude::ItemKey,
    probe::Probe,
};
use rusqlite::{
    backup::Backup, params, types::Value, Connection, OptionalExtension, Transaction,
    TransactionBehavior,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

const SCHEMA_VERSION: i32 = 14;
const SEARCH_PAGE_SIZE: u32 = 100;
const MAX_PAGE_SIZE: u32 = 200;
const MAX_SEARCH_CHARS: usize = 256;
const MAX_COLLECTION_NAME_CHARS: usize = 64;
const MAX_PHRASE_SECTIONS_PER_TRACK: u32 = 64;
const MAX_PHRASE_ANALYSIS_HISTORY_PER_TRACK: u32 = 8;
const MAX_AUTOMATIC_PHRASE_PROPOSALS: usize = 25;
const MAX_PREPARATION_CUE_POINTS_PER_TRACK: u32 = 8;
const MAX_PREPARATION_LOOP_REGIONS_PER_TRACK: u32 = 8;
const MAX_PREPARATION_MARKER_NAME_CHARS: usize = 32;
const MILLISECONDS_PER_SECOND: f64 = 1_000.0;
const HASH_BUFFER_BYTES: usize = 64 * 1024;
const MIN_PCM_SAMPLE_RATE_HZ: u32 = 8_000;
const MAX_PCM_SAMPLE_RATE_HZ: u32 = 192_000;
const MAX_PCM_FILE_BYTES: u64 = 512 * 1024 * 1024;
const MAX_PCM_FRAMES: u64 = 32_000_000;
const MAX_ARTWORK_SOURCE_BYTES: u64 = 128 * 1024 * 1024;
const MAX_ARTWORK_BYTES: usize = 3 * 1024 * 1024;
const MIN_BPM_CORRECTION: f64 = 30.0;
const MAX_BPM_CORRECTION: f64 = 300.0;
const WAVEFORM_ENCODING_VERSION: i32 = 1;
const SUPPORTED_AUDIO_EXTENSIONS: &[&str] = &[
    "aac", "aif", "aiff", "ape", "flac", "m4a", "m4b", "mp1", "mp2", "mp3", "mp4", "mpc", "ogg",
    "opus", "spx", "wav", "wv",
];

static NEXT_COLLECTION_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TrackFilter {
    #[default]
    All,
    Recent,
    Missing,
    Unanalyzed,
    Favorites,
    Unsupported,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackQuery {
    #[serde(default)]
    pub search: String,
    #[serde(default)]
    pub filter: TrackFilter,
    pub collection_id: Option<String>,
    pub folder_id: Option<i64>,
    #[serde(default = "default_sort")]
    pub sort: String,
    #[serde(default)]
    pub descending: bool,
    #[serde(default)]
    pub offset: u32,
    #[serde(default = "default_limit")]
    pub limit: u32,
}

fn default_sort() -> String {
    "title".to_string()
}

fn default_limit() -> u32 {
    SEARCH_PAGE_SIZE
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrackRecord {
    pub id: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_seconds: Option<f64>,
    pub format: String,
    pub bpm: Option<f64>,
    pub bpm_analysis_candidate: Option<f64>,
    pub bpm_analysis_confidence: Option<f64>,
    pub bpm_analysis_status: Option<String>,
    pub bpm_correction: Option<f64>,
    pub musical_key: Option<String>,
    pub path: String,
    pub file_size: u64,
    pub import_state: String,
    pub load_supported: bool,
    pub load_status: String,
    pub missing: bool,
    pub favorite: bool,
    pub duplicate_locations: u32,
    pub artwork_available: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BpmAnalysisRecord {
    pub track_id: String,
    pub candidate_bpm: Option<f64>,
    pub confidence: f64,
    pub status: String,
    pub algorithm_version: String,
    pub analyzed_at: i64,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PhraseSectionKind {
    Intro,
    Groove,
    Build,
    Drop,
    Break,
    Climax,
    Extension,
    Outro,
}

impl PhraseSectionKind {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Intro => "intro",
            Self::Groove => "groove",
            Self::Build => "build",
            Self::Drop => "drop",
            Self::Break => "break",
            Self::Climax => "climax",
            Self::Extension => "extension",
            Self::Outro => "outro",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "intro" => Ok(Self::Intro),
            "groove" => Ok(Self::Groove),
            "build" => Ok(Self::Build),
            "drop" => Ok(Self::Drop),
            "break" => Ok(Self::Break),
            "climax" => Ok(Self::Climax),
            "extension" => Ok(Self::Extension),
            "outro" => Ok(Self::Outro),
            _ => Err("A saved phrase section has an unsupported label.".to_string()),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PhraseSection {
    pub id: i64,
    pub kind: PhraseSectionKind,
    pub start_ms: u64,
    pub end_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PreparationCuePoint {
    pub id: i64,
    pub name: String,
    pub position_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PreparationLoopRegion {
    pub id: i64,
    pub name: String,
    pub start_ms: u64,
    pub end_ms: u64,
}

struct StoredTrackWaveform {
    encoding_version: i32,
    source_sha256: String,
    peaks: Vec<u8>,
}

struct StoredBpmAnalysis {
    record: BpmAnalysisRecord,
    source_sha256: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BpmAnalysisProgress {
    pub track_id: String,
    pub state: String,
    pub processed_frames: u64,
    pub total_frames: Option<u64>,
    pub candidate_bpm: Option<f64>,
    pub confidence: Option<f64>,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BpmAnalysisStart {
    pub started: bool,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrackPage {
    pub items: Vec<TrackRecord>,
    pub total: u64,
    pub offset: u32,
    pub limit: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LibraryFolder {
    pub id: i64,
    pub path: String,
    pub track_count: u64,
    pub missing_count: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LibraryCollection {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub item_count: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScanProgress {
    pub state: String,
    pub roots_total: u32,
    pub roots_done: u32,
    pub partial_roots: u32,
    pub files_seen: u64,
    pub tracks_indexed: u64,
    pub unsupported: u64,
    pub unreadable: u64,
    pub traversal_errors: u64,
    pub current_file: Option<String>,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScanSummary {
    pub roots_scanned: u32,
    pub partial_roots: u32,
    pub files_seen: u64,
    pub tracks_indexed: u64,
    pub unsupported: u64,
    pub unreadable: u64,
    pub traversal_errors: u64,
    pub cancelled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScanStart {
    pub started: bool,
    pub message: String,
}

#[derive(Clone, Copy, Debug)]
enum CollectionKind {
    Crate,
    Playlist,
}

impl CollectionKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Crate => "crate",
            Self::Playlist => "playlist",
        }
    }
}

/// A short-lived SQLite catalog handle. Open one per command or worker thread.
pub struct LibraryCatalog {
    database_path: PathBuf,
}

fn preparation_track_duration(
    connection: &Connection,
    track_id: &str,
    marker_kind: &str,
) -> Result<Option<f64>, String> {
    connection
        .query_row(
            "SELECT duration_seconds FROM tracks WHERE id = ?1",
            [track_id],
            |row| row.get::<_, Option<f64>>(0),
        )
        .optional()
        .map_err(|error| format!("Could not find the track for {marker_kind} editing: {error}"))?
        .ok_or_else(|| "That track is no longer in the library. Refresh and retry.".to_string())
        .map(|duration| duration.filter(|duration| duration.is_finite() && *duration > 0.0))
}

pub(crate) fn require_preparation_track_duration(
    connection: &Connection,
    track_id: &str,
    marker_kind: &str,
) -> Result<f64, String> {
    preparation_track_duration(connection, track_id, marker_kind)?.ok_or_else(|| {
        format!(
            "This track has no known duration. Rescan its folder before adding a {marker_kind}."
        )
    })
}

pub(crate) fn normalize_preparation_marker_name(
    name: &str,
    marker_kind: &str,
) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(format!("Enter a name for the manual {marker_kind}."));
    }
    if name.chars().count() > MAX_PREPARATION_MARKER_NAME_CHARS {
        return Err(format!(
            "Manual {marker_kind} names must be {MAX_PREPARATION_MARKER_NAME_CHARS} characters or fewer."
        ));
    }
    if name.chars().any(char::is_control) {
        return Err(format!(
            "Manual {marker_kind} names cannot contain control characters."
        ));
    }
    Ok(name.to_string())
}

pub(crate) fn insert_preparation_cue_point(
    transaction: &Transaction<'_>,
    track_id: &str,
    name: &str,
    position_ms: u64,
) -> Result<PreparationCuePoint, String> {
    let name = normalize_preparation_marker_name(name, "cue point")?;
    let position_ms = i64::try_from(position_ms)
        .map_err(|_| "Cue point time is too large for this track.".to_string())?;
    let duration_seconds = require_preparation_track_duration(transaction, track_id, "cue point")?;
    if position_ms as f64 / MILLISECONDS_PER_SECOND > duration_seconds {
        return Err("Cue point time cannot exceed the track duration.".into());
    }
    let cue_count = transaction
        .query_row(
            "SELECT COUNT(*) FROM track_preparation_cue_points WHERE track_id = ?1",
            [track_id],
            |row| row.get::<_, u32>(0),
        )
        .map_err(|error| format!("Could not check the cue-point limit: {error}"))?;
    if cue_count >= MAX_PREPARATION_CUE_POINTS_PER_TRACK {
        return Err(format!(
            "A track can contain at most {MAX_PREPARATION_CUE_POINTS_PER_TRACK} manual cue points. Remove one before adding another."
        ));
    }
    let duplicate = transaction.query_row(
        "SELECT EXISTS(SELECT 1 FROM track_preparation_cue_points WHERE track_id = ?1 AND position_ms = ?2)",
        params![track_id, position_ms], |row| row.get::<_, bool>(0),
    ).map_err(|error| format!("Could not check for a duplicate cue point: {error}"))?;
    if duplicate {
        return Err(
            "A cue point already exists at this time. Choose another position and retry.".into(),
        );
    }
    transaction.execute(
        "INSERT INTO track_preparation_cue_points(track_id, name, position_ms) VALUES (?1, ?2, ?3)",
        params![track_id, name, position_ms],
    ).map_err(|error| format!("Could not save the manual cue point: {error}"))?;
    Ok(PreparationCuePoint {
        id: transaction.last_insert_rowid(),
        name,
        position_ms: position_ms as u64,
    })
}

pub(crate) fn insert_preparation_loop_region(
    transaction: &Transaction<'_>,
    track_id: &str,
    name: &str,
    start_ms: u64,
    end_ms: u64,
) -> Result<PreparationLoopRegion, String> {
    let name = normalize_preparation_marker_name(name, "loop region")?;
    if start_ms >= end_ms {
        return Err("Loop region end time must be later than its start time.".into());
    }
    let start_ms = i64::try_from(start_ms)
        .map_err(|_| "Loop region start time is too large for this track.".to_string())?;
    let end_ms = i64::try_from(end_ms)
        .map_err(|_| "Loop region end time is too large for this track.".to_string())?;
    let duration_seconds =
        require_preparation_track_duration(transaction, track_id, "loop region")?;
    if end_ms as f64 / MILLISECONDS_PER_SECOND > duration_seconds {
        return Err("Loop region cannot end after the track duration.".into());
    }
    let loop_count = transaction
        .query_row(
            "SELECT COUNT(*) FROM track_preparation_loop_regions WHERE track_id = ?1",
            [track_id],
            |row| row.get::<_, u32>(0),
        )
        .map_err(|error| format!("Could not check the loop-region limit: {error}"))?;
    if loop_count >= MAX_PREPARATION_LOOP_REGIONS_PER_TRACK {
        return Err(format!(
            "A track can contain at most {MAX_PREPARATION_LOOP_REGIONS_PER_TRACK} manual loop regions. Remove one before adding another."
        ));
    }
    let duplicate = transaction.query_row(
        "SELECT EXISTS(SELECT 1 FROM track_preparation_loop_regions WHERE track_id = ?1 AND start_ms = ?2 AND end_ms = ?3)",
        params![track_id, start_ms, end_ms], |row| row.get::<_, bool>(0),
    ).map_err(|error| format!("Could not check for a duplicate loop region: {error}"))?;
    if duplicate {
        return Err(
            "A loop region already uses this exact range. Adjust the start or end and retry."
                .into(),
        );
    }
    transaction.execute(
        "INSERT INTO track_preparation_loop_regions(track_id, name, start_ms, end_ms) VALUES (?1, ?2, ?3, ?4)",
        params![track_id, name, start_ms, end_ms],
    ).map_err(|error| format!("Could not save the manual loop region: {error}"))?;
    Ok(PreparationLoopRegion {
        id: transaction.last_insert_rowid(),
        name,
        start_ms: start_ms as u64,
        end_ms: end_ms as u64,
    })
}

impl LibraryCatalog {
    pub fn open(data_directory: impl AsRef<Path>) -> Result<Self, String> {
        let data_directory = data_directory.as_ref();
        fs::create_dir_all(data_directory)
            .map_err(|error| format!("Could not create the SAYT library data folder: {error}"))?;
        let database_path = data_directory.join("music-library.sqlite3");
        let mut initialize_journal = !database_path.exists();
        if database_path.exists() {
            let integrity = Self::connect(&database_path).and_then(|connection| {
                connection.query_row("PRAGMA quick_check", [], |row| row.get::<_, String>(0))
            });
            if !matches!(integrity.as_deref(), Ok("ok")) {
                Self::quarantine_database(&database_path)?;
                initialize_journal = true;
            }
        }

        let catalog = Self { database_path };
        let connection = catalog.connection()?;
        if initialize_journal {
            connection
                .execute_batch("PRAGMA journal_mode = WAL;")
                .map_err(|error| {
                    format!("Could not initialize local catalog journaling: {error}")
                })?;
        }
        catalog.migrate(&connection)?;
        Ok(catalog)
    }

    /// Opens an already-initialized catalog for a short-lived command connection.
    /// The one-time full integrity check belongs to application startup, not search requests.
    pub fn open_for_commands(data_directory: impl AsRef<Path>) -> Result<Self, String> {
        let data_directory = data_directory.as_ref();
        fs::create_dir_all(data_directory)
            .map_err(|error| format!("Could not create the SAYT library data folder: {error}"))?;
        let catalog = Self {
            database_path: data_directory.join("music-library.sqlite3"),
        };
        let connection = catalog.connection()?;
        catalog.migrate(&connection)?;
        Ok(catalog)
    }

    fn connect(database_path: &Path) -> Result<Connection, rusqlite::Error> {
        let connection = Connection::open(database_path)?;
        connection.busy_timeout(std::time::Duration::from_secs(5))?;
        connection.execute_batch("PRAGMA foreign_keys = ON;")?;
        Ok(connection)
    }

    fn connection(&self) -> Result<Connection, String> {
        Self::connect(&self.database_path)
            .map_err(|error| format!("Could not open the local music catalog: {error}"))
    }

    fn migrate(&self, connection: &Connection) -> Result<(), String> {
        let mut version = connection
            .pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))
            .map_err(|error| format!("Could not read the music catalog version: {error}"))?;
        if version > SCHEMA_VERSION {
            return Err(format!(
                "This SAYT build cannot read music catalog version {version}. Update SAYT before opening this catalog."
            ));
        }
        if version == 0 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                     CREATE TABLE roots (
                         id INTEGER PRIMARY KEY,
                         path TEXT NOT NULL UNIQUE,
                         scan_generation INTEGER NOT NULL DEFAULT 0,
                         last_scan_at INTEGER,
                         scan_state TEXT NOT NULL DEFAULT 'never'
                     );
                     CREATE TABLE tracks (
                         id TEXT PRIMARY KEY,
                         content_sha256 TEXT UNIQUE,
                         title TEXT NOT NULL,
                         artist TEXT,
                         album TEXT,
                         user_title TEXT,
                         user_artist TEXT,
                         user_album TEXT,
                         duration_seconds REAL,
                         format TEXT NOT NULL,
                         bpm REAL,
                         musical_key TEXT,
                         file_size INTEGER NOT NULL,
                         import_state TEXT NOT NULL,
                         load_supported INTEGER NOT NULL,
                         load_status TEXT NOT NULL,
                         missing INTEGER NOT NULL DEFAULT 0,
                         favorite INTEGER NOT NULL DEFAULT 0,
                         artwork_path TEXT,
                         search_text TEXT NOT NULL,
                         first_seen_at INTEGER NOT NULL,
                         last_seen_at INTEGER NOT NULL
                     );
                     CREATE TABLE locations (
                         id INTEGER PRIMARY KEY,
                         track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                         root_id INTEGER NOT NULL REFERENCES roots(id) ON DELETE CASCADE,
                         path TEXT NOT NULL,
                         file_size INTEGER NOT NULL,
                         modified_at INTEGER NOT NULL,
                         last_seen_generation INTEGER NOT NULL,
                         missing INTEGER NOT NULL DEFAULT 0,
                         UNIQUE(root_id, path)
                     );
                     CREATE INDEX locations_track_id_idx ON locations(track_id);
                     CREATE INDEX locations_root_idx ON locations(root_id, last_seen_generation);
                     CREATE TABLE collections (
                         id TEXT PRIMARY KEY,
                         name TEXT NOT NULL COLLATE NOCASE UNIQUE,
                         kind TEXT NOT NULL CHECK(kind IN ('crate', 'playlist')),
                         created_at INTEGER NOT NULL,
                         updated_at INTEGER NOT NULL
                     );
                     CREATE TABLE collection_items (
                         collection_id TEXT NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
                         track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                         position INTEGER NOT NULL,
                         PRIMARY KEY(collection_id, track_id)
                     );
                     CREATE INDEX collection_items_order_idx ON collection_items(collection_id, position);
                     CREATE TABLE user_metadata (
                         track_id TEXT PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
                         notes TEXT,
                         created_at INTEGER NOT NULL,
                         updated_at INTEGER NOT NULL
                     );
                     PRAGMA user_version = 1;
                     COMMIT;",
                )
                .map_err(|error| format!("Could not create the music catalog schema: {error}"))?;
            version = 1;
        }
        if version == 1 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                     CREATE TABLE bpm_analysis (
                         track_id TEXT PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
                         algorithm_version TEXT NOT NULL,
                         source_sha256 TEXT NOT NULL,
                         candidate_bpm REAL,
                         confidence REAL NOT NULL CHECK(confidence >= 0.0 AND confidence <= 1.0),
                         status TEXT NOT NULL CHECK(status IN ('estimated', 'uncertain')),
                         analyzed_at INTEGER NOT NULL
                     );
                     CREATE TABLE bpm_corrections (
                         track_id TEXT PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
                         bpm REAL NOT NULL CHECK(bpm >= 30.0 AND bpm <= 300.0),
                         modified_at INTEGER NOT NULL
                     );
                     PRAGMA user_version = 2;
                     COMMIT;",
                )
                .map_err(|error| format!("Could not add track analysis storage: {error}"))?;
            version = 2;
        }
        if version == 2 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                     CREATE TABLE track_waveforms (
                         track_id TEXT PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
                         encoding_version INTEGER NOT NULL,
                         source_sha256 TEXT NOT NULL,
                         peaks BLOB NOT NULL CHECK(length(peaks) = 160),
                         analyzed_at INTEGER NOT NULL
                     );
                     PRAGMA user_version = 3;
                     COMMIT;",
                )
                .map_err(|error| format!("Could not add persistent track waveforms: {error}"))?;
            version = 3;
        }
        if version == 3 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                     CREATE TABLE manual_beatgrids (
                         track_id TEXT PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
                         first_downbeat_ms INTEGER NOT NULL CHECK(first_downbeat_ms >= 0),
                         modified_at INTEGER NOT NULL
                     );
                     PRAGMA user_version = 4;
                     COMMIT;",
                )
                .map_err(|error| format!("Could not add manual beatgrid storage: {error}"))?;
            version = 4;
        }
        if version == 4 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                     CREATE TABLE track_phrase_sections (
                         id INTEGER PRIMARY KEY AUTOINCREMENT,
                         track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                         kind TEXT NOT NULL CHECK(kind IN (
                             'intro', 'groove', 'build', 'drop',
                             'break', 'climax', 'extension', 'outro'
                         )),
                         start_ms INTEGER NOT NULL CHECK(start_ms >= 0),
                         end_ms INTEGER NOT NULL CHECK(end_ms > start_ms),
                         UNIQUE(track_id, start_ms)
                     );
                     PRAGMA user_version = 5;
                     COMMIT;",
                )
                .map_err(|error| format!("Could not add manual phrase-section storage: {error}"))?;
            version = 5;
        }
        if version == 5 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                     CREATE TABLE track_preparation_cue_points (
                         id INTEGER PRIMARY KEY AUTOINCREMENT,
                         track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                         name TEXT NOT NULL CHECK(length(name) BETWEEN 1 AND 32 AND name = trim(name)),
                         position_ms INTEGER NOT NULL CHECK(position_ms >= 0),
                         UNIQUE(track_id, position_ms)
                     );
                     CREATE TABLE track_preparation_loop_regions (
                         id INTEGER PRIMARY KEY AUTOINCREMENT,
                         track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                         name TEXT NOT NULL CHECK(length(name) BETWEEN 1 AND 32 AND name = trim(name)),
                         start_ms INTEGER NOT NULL CHECK(start_ms >= 0),
                         end_ms INTEGER NOT NULL CHECK(end_ms > start_ms),
                         UNIQUE(track_id, start_ms, end_ms)
                     );
                     PRAGMA user_version = 6;
                     COMMIT;",
                )
                .map_err(|error| {
                    format!("Could not add local track-preparation marker storage: {error}")
                })?;
        }
        if version < 7 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                     CREATE TABLE bridge_playlists (
                         id TEXT PRIMARY KEY,
                         provider TEXT NOT NULL,
                         source_key TEXT NOT NULL,
                         source_file_key TEXT NOT NULL,
                         source_name TEXT NOT NULL,
                         source_file_name TEXT NOT NULL,
                         source_artwork_url TEXT,
                         local_name TEXT,
                         order_customized INTEGER NOT NULL DEFAULT 0,
                         source_present INTEGER NOT NULL DEFAULT 1,
                         synced_at INTEGER NOT NULL
                     );
                     CREATE TABLE bridge_items (
                         playlist_id TEXT NOT NULL REFERENCES bridge_playlists(id) ON DELETE CASCADE,
                         item_key TEXT NOT NULL,
                         origin TEXT NOT NULL CHECK(origin IN ('source', 'local')),
                         source_track_id TEXT,
                         source_location TEXT,
                         artwork_url TEXT,
                         title TEXT NOT NULL,
                         artist TEXT,
                         album TEXT,
                         duration_ms INTEGER,
                         source_position INTEGER,
                         source_present INTEGER NOT NULL DEFAULT 1,
                         local_position INTEGER NOT NULL,
                         local_track_id TEXT REFERENCES tracks(id) ON DELETE SET NULL,
                         match_kind TEXT NOT NULL,
                         hidden INTEGER NOT NULL DEFAULT 0,
                         note TEXT NOT NULL DEFAULT '',
                         PRIMARY KEY(playlist_id, item_key)
                     );
                     CREATE INDEX bridge_items_order_idx ON bridge_items(playlist_id, local_position);
                     CREATE INDEX bridge_items_local_track_idx ON bridge_items(local_track_id);
                     PRAGMA user_version = 7;
                     COMMIT;",
                )
                .map_err(|error| format!("Could not add playlist bridge storage: {error}"))?;
        }
        if version < 8 {
            connection.execute_batch(
                "BEGIN IMMEDIATE;
                 ALTER TABLE bridge_items ADD COLUMN source_metadata TEXT;
                 CREATE TABLE bridge_online_matches (
                     playlist_id TEXT NOT NULL,
                     item_key TEXT NOT NULL,
                     provider TEXT NOT NULL,
                     track_id TEXT NOT NULL,
                     candidate_json TEXT NOT NULL,
                     manual INTEGER NOT NULL DEFAULT 0,
                     selected INTEGER NOT NULL DEFAULT 0,
                     updated_at INTEGER NOT NULL,
                     PRIMARY KEY(playlist_id, item_key, provider, track_id),
                     FOREIGN KEY(playlist_id, item_key) REFERENCES bridge_items(playlist_id, item_key) ON DELETE CASCADE
                 );
                 CREATE UNIQUE INDEX bridge_online_selected_idx ON bridge_online_matches(playlist_id, item_key) WHERE selected = 1;
                 CREATE TABLE bridge_online_search_cache (
                     playlist_id TEXT NOT NULL,
                     item_key TEXT NOT NULL,
                     fingerprint TEXT NOT NULL,
                     candidates_json TEXT NOT NULL,
                     updated_at INTEGER NOT NULL,
                     PRIMARY KEY(playlist_id, item_key),
                     FOREIGN KEY(playlist_id, item_key) REFERENCES bridge_items(playlist_id, item_key) ON DELETE CASCADE
                 );
                 PRAGMA user_version = 8;
                 COMMIT;"
            ).map_err(|error| format!("Could not add online playlist match storage: {error}"))?;
        }
        if version < 9 {
            connection.execute_batch(
                "BEGIN IMMEDIATE;
                 CREATE TABLE offline_subsonic_libraries (
                     id TEXT PRIMARY KEY, name TEXT NOT NULL, imported_at INTEGER NOT NULL
                 );
                 CREATE TABLE offline_subsonic_tracks (
                     library_id TEXT NOT NULL REFERENCES offline_subsonic_libraries(id) ON DELETE CASCADE,
                     song_id TEXT NOT NULL, title TEXT, artist TEXT, album TEXT,
                     duration_ms INTEGER, cover_art_id TEXT, PRIMARY KEY(library_id, song_id)
                 );
                 CREATE TABLE offline_subsonic_playlists (
                     library_id TEXT NOT NULL REFERENCES offline_subsonic_libraries(id) ON DELETE CASCADE,
                     playlist_id TEXT NOT NULL, name TEXT NOT NULL, declared_count INTEGER,
                     entries_loaded INTEGER NOT NULL DEFAULT 0, PRIMARY KEY(library_id, playlist_id)
                 );
                 CREATE TABLE offline_subsonic_entries (
                     library_id TEXT NOT NULL, playlist_id TEXT NOT NULL, position INTEGER NOT NULL,
                     song_id TEXT, PRIMARY KEY(library_id, playlist_id, position),
                     FOREIGN KEY(library_id, playlist_id) REFERENCES offline_subsonic_playlists(library_id, playlist_id) ON DELETE CASCADE
                 );
                 INSERT INTO offline_subsonic_libraries
                   SELECT 'legacy:' || id, source_file_name, synced_at FROM bridge_playlists WHERE provider = 'opensubsonic';
                 INSERT OR IGNORE INTO offline_subsonic_tracks(library_id, song_id, title, artist, album, duration_ms)
                   SELECT 'legacy:' || p.id,
                     CASE WHEN substr(i.source_track_id, 1, length('opensubsonic:')) = 'opensubsonic:'
                       THEN substr(i.source_track_id, length('opensubsonic:') + 1) ELSE i.source_track_id END,
                     i.title, i.artist, i.album, i.duration_ms
                   FROM bridge_items i JOIN bridge_playlists p ON p.id = i.playlist_id
                   WHERE p.provider = 'opensubsonic' AND i.origin = 'source' AND i.source_present = 1
                     AND i.source_track_id IS NOT NULL;
                 INSERT INTO offline_subsonic_playlists(library_id, playlist_id, name, entries_loaded)
                   SELECT 'legacy:' || id, substr(source_key, length('playlist:') + 1), source_name, 1
                   FROM bridge_playlists WHERE provider = 'opensubsonic' AND substr(source_key, 1, length('playlist:')) = 'playlist:';
                 INSERT OR IGNORE INTO offline_subsonic_entries(library_id, playlist_id, position, song_id)
                   SELECT 'legacy:' || p.id, substr(p.source_key, length('playlist:') + 1),
                     coalesce(i.source_position, i.local_position),
                     CASE WHEN substr(i.source_track_id, 1, length('opensubsonic:')) = 'opensubsonic:'
                       THEN substr(i.source_track_id, length('opensubsonic:') + 1) ELSE i.source_track_id END
                   FROM bridge_items i JOIN bridge_playlists p ON p.id = i.playlist_id
                   WHERE p.provider = 'opensubsonic' AND substr(p.source_key, 1, length('playlist:')) = 'playlist:'
                     AND i.origin = 'source' AND i.source_present = 1;
                 PRAGMA user_version = 9;
                 COMMIT;"
            ).map_err(|error| format!("Could not add offline OpenSubsonic catalog storage: {error}"))?;
        }
        if version < 10 {
            connection.execute_batch(
                "BEGIN IMMEDIATE;
                 ALTER TABLE bridge_playlists ADD COLUMN smart_definition TEXT;
                 CREATE TABLE bridge_source_entities (
                   provider TEXT NOT NULL, kind TEXT NOT NULL, source_id TEXT NOT NULL,
                   name TEXT, artist TEXT, album TEXT, isrc TEXT, duration_ms INTEGER,
                   source_url TEXT, artwork_url TEXT, extra_json TEXT,
                   PRIMARY KEY(provider, kind, source_id)
                 );
                 CREATE TABLE bridge_source_collections (
                   id TEXT PRIMARY KEY, provider TEXT NOT NULL, file_identity TEXT NOT NULL,
                   file_name TEXT NOT NULL, kind TEXT NOT NULL, source_name TEXT NOT NULL,
                   local_name TEXT, imported_at INTEGER NOT NULL
                 );
                 CREATE TABLE bridge_source_relations (
                   provider TEXT NOT NULL, from_kind TEXT NOT NULL, from_id TEXT NOT NULL,
                   to_kind TEXT NOT NULL, to_id TEXT NOT NULL,
                   PRIMARY KEY(provider, from_kind, from_id, to_kind, to_id),
                   FOREIGN KEY(provider, from_kind, from_id) REFERENCES bridge_source_entities(provider, kind, source_id),
                   FOREIGN KEY(provider, to_kind, to_id) REFERENCES bridge_source_entities(provider, kind, source_id)
                 );
                 CREATE TABLE bridge_source_members (
                   collection_id TEXT NOT NULL REFERENCES bridge_source_collections(id) ON DELETE CASCADE,
                   position INTEGER NOT NULL, provider TEXT NOT NULL, kind TEXT NOT NULL, source_id TEXT NOT NULL,
                   PRIMARY KEY(collection_id, position),
                   FOREIGN KEY(provider, kind, source_id) REFERENCES bridge_source_entities(provider, kind, source_id)
                 );
                 PRAGMA user_version = 10;
                 COMMIT;"
            ).map_err(|error| format!("Could not add typed Bridge collections: {error}"))?;
        }
        if version < 11 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                 CREATE TABLE automatic_beatgrids (
                   track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                   source_sha256 TEXT NOT NULL, algorithm_version TEXT NOT NULL,
                   estimate_json TEXT NOT NULL, analyzed_at INTEGER NOT NULL,
                   PRIMARY KEY(track_id, source_sha256, algorithm_version)
                 );
                 PRAGMA user_version = 11;
                 COMMIT;",
                )
                .map_err(|error| format!("Could not add automatic beatgrid storage: {error}"))?;
        }
        if version < 12 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                 CREATE TABLE track_key_analyses (
                   track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                   source_sha256 TEXT NOT NULL, algorithm_version TEXT NOT NULL,
                   estimate_json TEXT NOT NULL, analyzed_at INTEGER NOT NULL,
                   PRIMARY KEY(track_id, source_sha256, algorithm_version)
                 );
                 CREATE TABLE track_key_corrections (
                   track_id TEXT PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
                   tonic INTEGER NOT NULL CHECK(tonic BETWEEN 0 AND 11),
                   mode TEXT NOT NULL CHECK(mode IN ('major', 'minor')),
                   modified_at INTEGER NOT NULL
                 );
                 PRAGMA user_version = 12;
                 COMMIT;",
                )
                .map_err(|error| format!("Could not add key preparation storage: {error}"))?;
        }
        if version < 13 {
            connection.execute_batch(
                "BEGIN IMMEDIATE;
                 CREATE TABLE track_phrase_analyses (
                   id INTEGER PRIMARY KEY AUTOINCREMENT,
                   track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                   source_sha256 TEXT NOT NULL,
                   algorithm_version TEXT NOT NULL,
                   coverage_ms INTEGER NOT NULL CHECK(coverage_ms >= 0),
                   analyzed_at INTEGER NOT NULL
                 );
                 CREATE INDEX track_phrase_analyses_latest
                   ON track_phrase_analyses(track_id, id DESC);
                 CREATE TABLE automatic_phrase_proposals (
                   id INTEGER PRIMARY KEY AUTOINCREMENT,
                   analysis_id INTEGER NOT NULL REFERENCES track_phrase_analyses(id) ON DELETE CASCADE,
                   suggested_start_ms INTEGER NOT NULL CHECK(suggested_start_ms >= 0),
                   suggested_end_ms INTEGER NOT NULL CHECK(suggested_end_ms > suggested_start_ms),
                   suggested_kind TEXT CHECK(suggested_kind IS NULL OR suggested_kind IN (
                     'intro', 'groove', 'build', 'drop', 'break', 'climax', 'extension', 'outro'
                   )),
                   start_ms INTEGER NOT NULL CHECK(start_ms >= 0),
                   end_ms INTEGER NOT NULL CHECK(end_ms > start_ms),
                   kind TEXT CHECK(kind IS NULL OR kind IN (
                     'intro', 'groove', 'build', 'drop', 'break', 'climax', 'extension', 'outro'
                   )),
                   heuristic_score REAL NOT NULL CHECK(heuristic_score BETWEEN 0 AND 1),
                   confidence TEXT NOT NULL CHECK(confidence IN ('low', 'moderate', 'strong')),
                   evidence_json TEXT NOT NULL,
                   explanation TEXT NOT NULL,
                   review_status TEXT NOT NULL CHECK(review_status IN ('proposed', 'conflict', 'accepted', 'rejected')),
                   review_message TEXT,
                   accepted_section_id INTEGER REFERENCES track_phrase_sections(id) ON DELETE SET NULL,
                   modified_at INTEGER NOT NULL
                 );
                 CREATE INDEX automatic_phrase_proposals_analysis
                   ON automatic_phrase_proposals(analysis_id, start_ms, id);
                 PRAGMA user_version = 13;
                 COMMIT;"
            ).map_err(|error| format!("Could not add automatic phrase proposal storage: {error}"))?;
        }
        if version < 14 {
            connection.execute_batch(
                "BEGIN IMMEDIATE;
                 CREATE TABLE track_marker_analyses (
                   id INTEGER PRIMARY KEY AUTOINCREMENT,
                   track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                   source_sha256 TEXT NOT NULL,
                   algorithm_version TEXT NOT NULL,
                   coverage_ms INTEGER NOT NULL CHECK(coverage_ms >= 0),
                   analyzed_at INTEGER NOT NULL
                 );
                 CREATE INDEX track_marker_analyses_latest
                   ON track_marker_analyses(track_id, id DESC);
                 CREATE TABLE automatic_marker_suggestions (
                   id INTEGER PRIMARY KEY AUTOINCREMENT,
                   analysis_id INTEGER NOT NULL REFERENCES track_marker_analyses(id) ON DELETE CASCADE,
                   candidate_key TEXT NOT NULL,
                   suggestion_type TEXT NOT NULL CHECK(suggestion_type IN ('cue', 'loop')),
                   suggested_name TEXT NOT NULL,
                   suggested_position_ms INTEGER,
                   suggested_start_ms INTEGER,
                   suggested_end_ms INTEGER,
                   name TEXT NOT NULL,
                   position_ms INTEGER,
                   start_ms INTEGER,
                   end_ms INTEGER,
                   heuristic_score REAL NOT NULL CHECK(heuristic_score BETWEEN 0 AND 1),
                   confidence TEXT NOT NULL CHECK(confidence IN ('low', 'moderate', 'strong')),
                   evidence_json TEXT NOT NULL,
                   explanation TEXT NOT NULL,
                   alignment TEXT NOT NULL CHECK(alignment IN (
                     'manual_bar_anchor', 'estimated_downbeat', 'estimated_beat_phase',
                     'elapsed_time', 'track_edge'
                   )),
                   source_section_id INTEGER REFERENCES track_phrase_sections(id) ON DELETE SET NULL,
                   source_phrase_proposal_id INTEGER REFERENCES automatic_phrase_proposals(id) ON DELETE SET NULL,
                   source_section_kind TEXT CHECK(source_section_kind IS NULL OR source_section_kind IN (
                     'intro', 'groove', 'build', 'drop', 'break', 'climax', 'extension', 'outro'
                   )),
                   review_status TEXT NOT NULL CHECK(review_status IN ('proposed', 'conflict', 'accepted', 'rejected')),
                   review_message TEXT,
                   accepted_marker_id INTEGER,
                   modified_at INTEGER NOT NULL,
                   UNIQUE(analysis_id, candidate_key),
                   CHECK(
                     (suggestion_type = 'cue'
                       AND suggested_position_ms >= 0 AND suggested_start_ms IS NULL AND suggested_end_ms IS NULL
                       AND position_ms >= 0 AND start_ms IS NULL AND end_ms IS NULL)
                     OR
                     (suggestion_type = 'loop'
                       AND suggested_position_ms IS NULL AND suggested_start_ms >= 0 AND suggested_end_ms > suggested_start_ms
                       AND position_ms IS NULL AND start_ms >= 0 AND end_ms > start_ms)
                   )
                 );
                 CREATE INDEX automatic_marker_suggestions_analysis
                   ON automatic_marker_suggestions(analysis_id, suggestion_type, position_ms, start_ms, id);
                 PRAGMA user_version = 14;
                 COMMIT;"
            ).map_err(|error| format!("Could not add automatic cue/loop suggestion storage: {error}"))?;
        }
        Ok(())
    }

    fn quarantine_database(database_path: &Path) -> Result<(), String> {
        let stamp = unix_time_millis();
        let original_name = database_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("music-library.sqlite3");
        let quarantine_path = database_path.with_file_name(format!(
            "{original_name}.corrupt-{stamp}-{}.bak",
            std::process::id()
        ));
        fs::rename(database_path, &quarantine_path).map_err(|error| {
            format!(
                "The music catalog failed its integrity check, and SAYT could not preserve a recovery copy: {error}"
            )
        })?;
        for suffix in ["-wal", "-shm"] {
            let sidecar = PathBuf::from(format!("{}{suffix}", database_path.display()));
            if sidecar.exists() {
                let quarantined = PathBuf::from(format!("{}{suffix}", quarantine_path.display()));
                fs::rename(sidecar, quarantined).map_err(|error| {
                    format!("Could not preserve a catalog recovery sidecar: {error}")
                })?;
            }
        }
        Ok(())
    }

    pub fn refresh_missing_state(&self) -> Result<(), String> {
        let connection = self.connection()?;
        Self::refresh_missing_state_connection(&connection)
    }

    fn refresh_missing_state_connection(connection: &Connection) -> Result<(), String> {
        let mut statement = connection
            .prepare("SELECT id, track_id, path FROM locations")
            .map_err(|error| format!("Could not inspect saved music locations: {error}"))?;
        let locations = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })
            .map_err(|error| format!("Could not read saved music locations: {error}"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Could not read a saved music location: {error}"))?;
        drop(statement);

        let transaction = connection
            .unchecked_transaction()
            .map_err(|error| format!("Could not update missing-file state: {error}"))?;
        for (location_id, _, path) in locations {
            transaction
                .execute(
                    "UPDATE locations SET missing = ?2 WHERE id = ?1",
                    params![
                        location_id,
                        i64::from(location_is_missing(Path::new(&path)))
                    ],
                )
                .map_err(|error| format!("Could not update a missing location: {error}"))?;
        }
        transaction
            .execute(
                "UPDATE tracks SET missing = NOT EXISTS (
                    SELECT 1 FROM locations WHERE locations.track_id = tracks.id AND locations.missing = 0
                )",
                [],
            )
            .map_err(|error| format!("Could not refresh missing-file state: {error}"))?;
        transaction
            .commit()
            .map_err(|error| format!("Could not save missing-file state: {error}"))
    }

    pub fn list_tracks(&self, query: &TrackQuery) -> Result<TrackPage, String> {
        let connection = self.connection()?;
        if query.search.chars().count() > MAX_SEARCH_CHARS {
            return Err(format!(
                "Search is limited to {MAX_SEARCH_CHARS} characters"
            ));
        }
        let limit = query.limit.clamp(1, MAX_PAGE_SIZE);
        let offset = query.offset;
        let search = query.search.trim().to_lowercase();
        let normalized_search = normalize_search_separators(&search);
        let sort = match query.sort.as_str() {
            "recent" => "t.first_seen_at",
            "artist" => "COALESCE(t.user_artist, t.artist, '')",
            "album" => "COALESCE(t.user_album, t.album, '')",
            "duration" => "COALESCE(t.duration_seconds, 0)",
            "format" => "t.format",
            "bpm" => "COALESCE(
                (SELECT correction.bpm FROM bpm_corrections correction WHERE correction.track_id = t.id),
                (SELECT CASE WHEN analysis.status = 'estimated' THEN analysis.candidate_bpm END
                 FROM bpm_analysis analysis WHERE analysis.track_id = t.id),
                t.bpm, 0
            )",
            _ => "COALESCE(t.user_title, t.title)",
        };
        let (order_by, direction) = if query.collection_id.is_some() {
            (
                "(SELECT ci.position FROM collection_items ci WHERE ci.collection_id = ?4 AND ci.track_id = t.id)",
                "ASC",
            )
        } else {
            (sort, if query.descending { "DESC" } else { "ASC" })
        };
        let where_sql = "(?1 = '' OR instr(t.search_text, ?1) > 0
             OR (?2 <> '' AND instr(replace(replace(t.search_text, '_', ' '), '-', ' '), ?2) > 0))
             AND (?3 = 0 OR (?3 = 1 AND t.first_seen_at >= ?6)
                  OR (?3 = 2 AND t.missing = 1)
                  OR (?3 = 3 AND t.bpm IS NULL AND t.musical_key IS NULL
                      AND NOT EXISTS (SELECT 1 FROM bpm_analysis analysis WHERE analysis.track_id = t.id))
                  OR (?3 = 4 AND t.favorite = 1)
                  OR (?3 = 5 AND t.load_supported = 0))
             AND (?4 IS NULL OR EXISTS (
                  SELECT 1 FROM collection_items ci WHERE ci.collection_id = ?4 AND ci.track_id = t.id))
             AND (?5 IS NULL OR EXISTS (
                  SELECT 1 FROM locations fl WHERE fl.track_id = t.id AND fl.root_id = ?5))";
        let count_sql = format!("SELECT COUNT(*) FROM tracks t WHERE {where_sql}");
        let mut count_statement = connection
            .prepare(&count_sql)
            .map_err(|error| format!("Could not prepare the music search: {error}"))?;
        let filter_code = match query.filter {
            TrackFilter::All => 0_i64,
            TrackFilter::Recent => 1,
            TrackFilter::Missing => 2,
            TrackFilter::Unanalyzed => 3,
            TrackFilter::Favorites => 4,
            TrackFilter::Unsupported => 5,
        };
        let recent_after = unix_time_millis().saturating_sub(30 * 24 * 60 * 60 * 1000);
        let collection_parameter = query
            .collection_id
            .as_ref()
            .map_or(Value::Null, |value| Value::Text(value.clone()));
        let folder_parameter = query.folder_id.map_or(Value::Null, Value::Integer);
        let total = count_statement
            .query_row(
                params![
                    search,
                    normalized_search,
                    filter_code,
                    collection_parameter,
                    folder_parameter,
                    recent_after
                ],
                |row| row.get::<_, i64>(0),
            )
            .map_err(|error| format!("Could not count matching music tracks: {error}"))?;
        drop(count_statement);

        let list_sql = format!(
            "SELECT t.id, COALESCE(t.user_title, t.title), COALESCE(t.user_artist, t.artist),
                    COALESCE(t.user_album, t.album), t.duration_seconds, t.format, t.bpm,
                    (SELECT analysis.candidate_bpm FROM bpm_analysis analysis WHERE analysis.track_id = t.id),
                    (SELECT analysis.confidence FROM bpm_analysis analysis WHERE analysis.track_id = t.id),
                    (SELECT analysis.status FROM bpm_analysis analysis WHERE analysis.track_id = t.id),
                    (SELECT correction.bpm FROM bpm_corrections correction WHERE correction.track_id = t.id),
                    t.musical_key,
                    COALESCE((SELECT l.path FROM locations l WHERE l.track_id = t.id ORDER BY l.missing ASC, l.last_seen_generation DESC, l.id LIMIT 1), ''),
                    t.file_size, t.import_state, t.load_supported, t.load_status, t.missing, t.favorite,
                    (SELECT COUNT(*) FROM locations d WHERE d.track_id = t.id AND d.missing = 0), t.artwork_path IS NOT NULL
             FROM tracks t WHERE {where_sql}
             ORDER BY {order_by} {direction}, t.id ASC LIMIT ?7 OFFSET ?8"
        );
        let mut statement = connection
            .prepare(&list_sql)
            .map_err(|error| format!("Could not prepare the music list: {error}"))?;
        let items = statement
            .query_map(
                params![
                    search,
                    normalized_search,
                    filter_code,
                    collection_parameter,
                    folder_parameter,
                    recent_after,
                    limit,
                    offset
                ],
                |row| {
                    Ok(TrackRecord {
                        id: row.get(0)?,
                        title: row.get(1)?,
                        artist: row.get(2)?,
                        album: row.get(3)?,
                        duration_seconds: row.get(4)?,
                        format: row.get(5)?,
                        bpm: row.get(6)?,
                        bpm_analysis_candidate: row.get(7)?,
                        bpm_analysis_confidence: row.get(8)?,
                        bpm_analysis_status: row.get(9)?,
                        bpm_correction: row.get(10)?,
                        musical_key: row.get(11)?,
                        path: row.get(12)?,
                        file_size: row.get::<_, i64>(13)?.max(0) as u64,
                        import_state: row.get(14)?,
                        load_supported: row.get::<_, i64>(15)? != 0,
                        load_status: row.get(16)?,
                        missing: row.get::<_, i64>(17)? != 0,
                        favorite: row.get::<_, i64>(18)? != 0,
                        duplicate_locations: row.get::<_, u32>(19)?,
                        artwork_available: row.get::<_, i64>(20)? != 0,
                    })
                },
            )
            .map_err(|error| format!("Could not search the music catalog: {error}"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Could not read a music catalog entry: {error}"))?;
        Ok(TrackPage {
            items,
            total: total.max(0) as u64,
            offset,
            limit,
        })
    }

    /// Analyze a catalog-owned WAV or MP3 file outside the real-time audio path.
    /// BPM and waveform results are cached by content identity and version.
    pub fn analyze_bpm(
        &self,
        track_id: &str,
        cancellation: &AtomicBool,
        mut report: impl FnMut(BpmAnalysisProgress),
    ) -> Result<Option<BpmAnalysisRecord>, String> {
        let path = self.resolve_track_path(track_id)?;
        let expected_digest = track_id.strip_prefix("sha256:").ok_or_else(|| {
            "This catalog track has no supported content identity. Re-scan its folder.".to_string()
        })?;

        report(BpmAnalysisProgress {
            track_id: track_id.to_string(),
            state: "preparing".to_string(),
            processed_frames: 0,
            total_frames: None,
            candidate_bpm: None,
            confidence: None,
            message: "Checking the selected library file before analysis".to_string(),
        });
        let Some(current_digest) = hash_file_cancellable(&path, cancellation)? else {
            report(analysis_progress(
                track_id,
                "cancelled",
                0,
                None,
                None,
                None,
                "BPM analysis was cancelled",
            ));
            return Ok(None);
        };
        if current_digest != expected_digest {
            return Err(
                "This file changed after it was added to the library. Re-scan the folder before analyzing it."
                    .to_string(),
            );
        }

        let connection = self.connection()?;
        let cached = read_bpm_analysis(&connection, track_id)?;
        let cached_waveform = read_track_waveform(&connection, track_id)?;
        if let (Some(cached), Some(waveform)) = (cached, cached_waveform) {
            if cached.record.algorithm_version != bpm_analysis::algorithm_version()
                || cached.source_sha256 != expected_digest
                || waveform.encoding_version != WAVEFORM_ENCODING_VERSION
                || waveform.source_sha256 != expected_digest
                || waveform.peaks.len() != bpm_analysis::WAVEFORM_PEAK_COUNT
            {
                drop(connection);
            } else {
                let state = if cached.record.status == "estimated" {
                    "complete"
                } else {
                    "uncertain"
                };
                report(analysis_progress(
                    track_id,
                    state,
                    0,
                    None,
                    cached.record.candidate_bpm,
                    Some(cached.record.confidence),
                    "Using saved BPM and waveform analysis for this track",
                ));
                return Ok(Some(cached.record));
            }
        } else {
            drop(connection);
        }

        let analysis = bpm_analysis::analyze_wav(&path, cancellation, |processed, total| {
            report(analysis_progress(
                track_id,
                "analyzing",
                processed,
                total,
                None,
                None,
                "Analyzing local BPM and waveform",
            ));
        })?;
        let bpm_analysis::AnalysisAttempt::Complete(analysis) = analysis else {
            report(analysis_progress(
                track_id,
                "cancelled",
                0,
                None,
                None,
                None,
                "BPM analysis was cancelled",
            ));
            return Ok(None);
        };
        if cancellation.load(Ordering::Acquire) {
            report(analysis_progress(
                track_id,
                "cancelled",
                0,
                None,
                None,
                None,
                "BPM analysis was cancelled",
            ));
            return Ok(None);
        }

        let Some(final_digest) = hash_file_cancellable(&path, cancellation)? else {
            report(analysis_progress(
                track_id,
                "cancelled",
                0,
                None,
                None,
                None,
                "BPM analysis was cancelled",
            ));
            return Ok(None);
        };
        if final_digest != expected_digest {
            return Err(
                "This file changed while BPM analysis was running. Re-scan the folder and retry."
                    .to_string(),
            );
        }

        let analyzed_at = unix_time_millis();
        let estimate = analysis.tempo;
        let status = estimate.status.as_str();
        if analysis.waveform_peaks.len() != bpm_analysis::WAVEFORM_PEAK_COUNT {
            return Err("Waveform analysis returned an invalid number of peaks".to_string());
        }
        let quantized_peaks = analysis
            .waveform_peaks
            .iter()
            .map(|peak| (peak.clamp(0.0, 1.0) * u8::MAX as f32).round() as u8)
            .collect::<Vec<_>>();
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction()
            .map_err(|error| format!("Could not begin saving track analysis: {error}"))?;
        transaction
            .execute(
                "INSERT INTO bpm_analysis(
                    track_id, algorithm_version, source_sha256, candidate_bpm, confidence, status, analyzed_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(track_id) DO UPDATE SET
                    algorithm_version = excluded.algorithm_version,
                    source_sha256 = excluded.source_sha256,
                    candidate_bpm = excluded.candidate_bpm,
                    confidence = excluded.confidence,
                    status = excluded.status,
                    analyzed_at = excluded.analyzed_at",
                params![
                    track_id,
                    bpm_analysis::algorithm_version(),
                    current_digest,
                    estimate.candidate_bpm,
                    estimate.confidence,
                    status,
                    analyzed_at,
                ],
            )
            .map_err(|error| format!("Could not save the BPM analysis result: {error}"))?;
        transaction
            .execute(
                "INSERT INTO track_waveforms(track_id, encoding_version, source_sha256, peaks, analyzed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(track_id) DO UPDATE SET
                    encoding_version = excluded.encoding_version,
                    source_sha256 = excluded.source_sha256,
                    peaks = excluded.peaks,
                    analyzed_at = excluded.analyzed_at",
                params![
                    track_id,
                    WAVEFORM_ENCODING_VERSION,
                    current_digest,
                    quantized_peaks,
                    analyzed_at,
                ],
            )
            .map_err(|error| format!("Could not save the track waveform: {error}"))?;
        transaction
            .commit()
            .map_err(|error| format!("Could not commit track analysis: {error}"))?;
        let record = BpmAnalysisRecord {
            track_id: track_id.to_string(),
            candidate_bpm: estimate.candidate_bpm,
            confidence: estimate.confidence,
            status: status.to_string(),
            algorithm_version: bpm_analysis::algorithm_version().to_string(),
            analyzed_at,
        };
        report(analysis_progress(
            track_id,
            if status == "estimated" {
                "complete"
            } else {
                "uncertain"
            },
            0,
            None,
            estimate.candidate_bpm,
            Some(estimate.confidence),
            if status == "estimated" {
                "BPM estimate saved"
            } else {
                "Analysis completed, but the tempo is uncertain"
            },
        ));
        Ok(Some(record))
    }

    /// Return persisted waveform peaks only when they match the current format
    /// version and catalog content identity.
    pub fn waveform_peaks(&self, track_id: &str) -> Result<Option<Vec<f32>>, String> {
        let expected_digest = track_id.strip_prefix("sha256:").ok_or_else(|| {
            "This catalog track has no supported content identity. Re-scan its folder.".to_string()
        })?;
        let connection = self.connection()?;
        let Some(record) = read_track_waveform(&connection, track_id)? else {
            return Ok(None);
        };
        if record.source_sha256 != expected_digest {
            return Ok(None);
        }
        if record.encoding_version != WAVEFORM_ENCODING_VERSION {
            return Err(
                "The saved waveform uses an unsupported format. Analyze the track again."
                    .to_string(),
            );
        }
        if record.peaks.len() != bpm_analysis::WAVEFORM_PEAK_COUNT {
            return Err(
                "The saved waveform data is incomplete. Analyze the track again.".to_string(),
            );
        }
        Ok(Some(
            record
                .peaks
                .into_iter()
                .map(|peak| f32::from(peak) / f32::from(u8::MAX))
                .collect(),
        ))
    }

    /// Read the saved manual first-downbeat position for a catalog track.
    pub fn beatgrid_anchor_ms(&self, track_id: &str) -> Result<Option<u64>, String> {
        let connection = self.connection()?;
        let saved_anchor = connection
            .query_row(
                "SELECT grid.first_downbeat_ms
                 FROM tracks track
                 LEFT JOIN manual_beatgrids grid ON grid.track_id = track.id
                 WHERE track.id = ?1",
                [track_id],
                |row| row.get::<_, Option<i64>>(0),
            )
            .optional()
            .map_err(|error| format!("Could not read the saved beatgrid anchor: {error}"))?
            .ok_or_else(|| {
                "That track is no longer in the library. Refresh and retry.".to_string()
            })?;
        saved_anchor
            .map(|anchor| {
                u64::try_from(anchor).map_err(|_| {
                    "The saved beatgrid anchor is invalid. Reset the beatgrid and try again."
                        .to_string()
                })
            })
            .transpose()
    }

    /// Save or clear a manual 4/4 grid anchor, bounded by the catalog duration.
    pub fn set_beatgrid_anchor_ms(
        &self,
        track_id: &str,
        first_downbeat_ms: Option<u64>,
    ) -> Result<(), String> {
        let connection = self.connection()?;
        let duration_seconds = connection
            .query_row(
                "SELECT duration_seconds FROM tracks WHERE id = ?1",
                [track_id],
                |row| row.get::<_, Option<f64>>(0),
            )
            .optional()
            .map_err(|error| format!("Could not find the track for beatgrid editing: {error}"))?
            .ok_or_else(|| {
                "That track is no longer in the library. Refresh and retry.".to_string()
            })?;

        match first_downbeat_ms {
            Some(first_downbeat_ms) => {
                let duration_seconds = duration_seconds.filter(|duration| {
                    duration.is_finite() && *duration > 0.0
                }).ok_or_else(|| {
                    "This track has no known duration. Rescan its folder before setting a downbeat."
                        .to_string()
                })?;
                if first_downbeat_ms as f64 / 1_000.0 >= duration_seconds {
                    return Err(
                        "The first downbeat must fall before the end of the track.".to_string()
                    );
                }
                let first_downbeat_ms = i64::try_from(first_downbeat_ms).map_err(|_| {
                    "The first downbeat position is too large for this track.".to_string()
                })?;
                connection
                    .execute(
                        "INSERT INTO manual_beatgrids(track_id, first_downbeat_ms, modified_at)
                         VALUES (?1, ?2, ?3)
                         ON CONFLICT(track_id) DO UPDATE SET
                            first_downbeat_ms = excluded.first_downbeat_ms,
                            modified_at = excluded.modified_at",
                        params![track_id, first_downbeat_ms, unix_time_millis()],
                    )
                    .map_err(|error| format!("Could not save the manual beatgrid: {error}"))?;
            }
            None => {
                connection
                    .execute(
                        "DELETE FROM manual_beatgrids WHERE track_id = ?1",
                        [track_id],
                    )
                    .map_err(|error| format!("Could not reset the manual beatgrid: {error}"))?;
            }
        }
        Ok(())
    }

    /// Read user-authored phrase sections in timeline order for a catalog track.
    pub fn phrase_sections(&self, track_id: &str) -> Result<Vec<PhraseSection>, String> {
        let connection = self.connection()?;
        let exists = connection
            .query_row("SELECT 1 FROM tracks WHERE id = ?1", [track_id], |_| Ok(()))
            .optional()
            .map_err(|error| format!("Could not find the track for phrase sections: {error}"))?
            .is_some();
        if !exists {
            return Err("That track is no longer in the library. Refresh and retry.".to_string());
        }

        let mut statement = connection
            .prepare(
                "SELECT id, kind, start_ms, end_ms
                 FROM track_phrase_sections
                 WHERE track_id = ?1
                 ORDER BY start_ms, id",
            )
            .map_err(|error| format!("Could not prepare the phrase-section query: {error}"))?;
        let records = statement
            .query_map([track_id], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            })
            .map_err(|error| format!("Could not read the saved phrase sections: {error}"))?;

        let mut sections = Vec::new();
        for record in records {
            let (id, kind, start_ms, end_ms) = record
                .map_err(|error| format!("Could not read a saved phrase section: {error}"))?;
            let start_ms = u64::try_from(start_ms).map_err(|_| {
                "A saved phrase section has an invalid start time. Remove it and retry.".to_string()
            })?;
            let end_ms = u64::try_from(end_ms).map_err(|_| {
                "A saved phrase section has an invalid end time. Remove it and retry.".to_string()
            })?;
            if start_ms >= end_ms {
                return Err(
                    "A saved phrase section has an invalid time range. Remove it and retry."
                        .to_string(),
                );
            }
            sections.push(PhraseSection {
                id,
                kind: PhraseSectionKind::parse(&kind)?,
                start_ms,
                end_ms,
            });
        }
        Ok(sections)
    }

    /// Add one manual phrase section after validating bounds and overlap atomically.
    pub fn add_phrase_section(
        &self,
        track_id: &str,
        kind: PhraseSectionKind,
        start_ms: u64,
        end_ms: u64,
    ) -> Result<PhraseSection, String> {
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| format!("Could not begin the phrase-section save: {error}"))?;
        let section =
            phrase_catalog::insert_manual_phrase(&transaction, track_id, kind, start_ms, end_ms)?;
        transaction
            .commit()
            .map_err(|error| format!("Could not finish saving the phrase section: {error}"))?;
        Ok(section)
    }

    /// Remove a saved phrase section only from the supplied catalog track.
    pub fn remove_phrase_section(&self, track_id: &str, section_id: i64) -> Result<(), String> {
        let connection = self.connection()?;
        let removed = connection
            .execute(
                "DELETE FROM track_phrase_sections WHERE track_id = ?1 AND id = ?2",
                params![track_id, section_id],
            )
            .map_err(|error| format!("Could not remove the manual phrase section: {error}"))?;
        if removed == 0 {
            return Err(
                "That phrase section no longer exists for this track. Refresh and retry."
                    .to_string(),
            );
        }
        Ok(())
    }

    /// Read explicitly authored preparation cue points in timeline order.
    pub fn preparation_cue_points(
        &self,
        track_id: &str,
    ) -> Result<Vec<PreparationCuePoint>, String> {
        let connection = self.connection()?;
        let duration_seconds = preparation_track_duration(&connection, track_id, "cue point")?;
        let mut statement = connection
            .prepare(
                "SELECT id, name, position_ms
                 FROM track_preparation_cue_points
                 WHERE track_id = ?1
                 ORDER BY position_ms, id",
            )
            .map_err(|error| format!("Could not prepare the cue-point query: {error}"))?;
        let records = statement
            .query_map([track_id], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                ))
            })
            .map_err(|error| format!("Could not read the saved cue points: {error}"))?;

        let mut cue_points = Vec::new();
        for record in records {
            let (id, name, position_ms) =
                record.map_err(|error| format!("Could not read a saved cue point: {error}"))?;
            let position_ms = u64::try_from(position_ms).map_err(|_| {
                "A saved cue point has an invalid time. Remove it and retry.".to_string()
            })?;
            if duration_seconds
                .is_some_and(|duration| position_ms as f64 / MILLISECONDS_PER_SECOND > duration)
            {
                return Err(
                    "A saved cue point is beyond this track's duration. Remove it and retry."
                        .to_string(),
                );
            }
            let normalized_name = normalize_preparation_marker_name(&name, "cue point")?;
            cue_points.push(PreparationCuePoint {
                id,
                name: normalized_name,
                position_ms,
            });
        }
        Ok(cue_points)
    }

    /// Save one manual cue point, bounded by the track duration and per-track limit.
    pub fn add_preparation_cue_point(
        &self,
        track_id: &str,
        name: &str,
        position_ms: u64,
    ) -> Result<PreparationCuePoint, String> {
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| format!("Could not begin saving the cue point: {error}"))?;
        let cue_point = insert_preparation_cue_point(&transaction, track_id, name, position_ms)?;
        transaction
            .commit()
            .map_err(|error| format!("Could not finish saving the cue point: {error}"))?;
        Ok(cue_point)
    }

    /// Remove a manual cue point only from the supplied catalog track.
    pub fn remove_preparation_cue_point(
        &self,
        track_id: &str,
        cue_point_id: i64,
    ) -> Result<(), String> {
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| format!("Could not begin removing the cue point: {error}"))?;
        let removed = transaction
            .execute(
                "DELETE FROM track_preparation_cue_points WHERE track_id = ?1 AND id = ?2",
                params![track_id, cue_point_id],
            )
            .map_err(|error| format!("Could not remove the manual cue point: {error}"))?;
        if removed == 0 {
            return Err(
                "That cue point no longer exists for this track. Refresh and retry.".to_string(),
            );
        }
        transaction.execute(
            "UPDATE automatic_marker_suggestions SET review_status = 'conflict',
                 review_message = 'The accepted cue point was removed. Review or accept the suggestion again.',
                 accepted_marker_id = NULL, modified_at = ?1
             WHERE suggestion_type = 'cue' AND accepted_marker_id = ?2
               AND analysis_id IN (SELECT id FROM track_marker_analyses WHERE track_id = ?3)",
            params![unix_time_millis(), cue_point_id, track_id],
        ).map_err(|error| format!("Could not update the accepted cue suggestion: {error}"))?;
        transaction
            .commit()
            .map_err(|error| format!("Could not finish removing the cue point: {error}"))?;
        Ok(())
    }

    /// Read explicitly authored preparation loop regions in timeline order.
    pub fn preparation_loop_regions(
        &self,
        track_id: &str,
    ) -> Result<Vec<PreparationLoopRegion>, String> {
        let connection = self.connection()?;
        let duration_seconds = preparation_track_duration(&connection, track_id, "loop region")?;
        let mut statement = connection
            .prepare(
                "SELECT id, name, start_ms, end_ms
                 FROM track_preparation_loop_regions
                 WHERE track_id = ?1
                 ORDER BY start_ms, end_ms, id",
            )
            .map_err(|error| format!("Could not prepare the loop-region query: {error}"))?;
        let records = statement
            .query_map([track_id], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            })
            .map_err(|error| format!("Could not read the saved loop regions: {error}"))?;

        let mut loop_regions = Vec::new();
        for record in records {
            let (id, name, start_ms, end_ms) =
                record.map_err(|error| format!("Could not read a saved loop region: {error}"))?;
            let start_ms = u64::try_from(start_ms).map_err(|_| {
                "A saved loop region has an invalid start time. Remove it and retry.".to_string()
            })?;
            let end_ms = u64::try_from(end_ms).map_err(|_| {
                "A saved loop region has an invalid end time. Remove it and retry.".to_string()
            })?;
            if start_ms >= end_ms
                || duration_seconds
                    .is_some_and(|duration| end_ms as f64 / MILLISECONDS_PER_SECOND > duration)
            {
                return Err(
                    "A saved loop region has an invalid range for this track. Remove it and retry."
                        .to_string(),
                );
            }
            loop_regions.push(PreparationLoopRegion {
                id,
                name: normalize_preparation_marker_name(&name, "loop region")?,
                start_ms,
                end_ms,
            });
        }
        Ok(loop_regions)
    }

    /// Save one manual loop region after validating its bounds and per-track limit.
    pub fn add_preparation_loop_region(
        &self,
        track_id: &str,
        name: &str,
        start_ms: u64,
        end_ms: u64,
    ) -> Result<PreparationLoopRegion, String> {
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| format!("Could not begin saving the loop region: {error}"))?;
        let loop_region =
            insert_preparation_loop_region(&transaction, track_id, name, start_ms, end_ms)?;
        transaction
            .commit()
            .map_err(|error| format!("Could not finish saving the loop region: {error}"))?;
        Ok(loop_region)
    }

    /// Remove a manual loop region only from the supplied catalog track.
    pub fn remove_preparation_loop_region(
        &self,
        track_id: &str,
        loop_region_id: i64,
    ) -> Result<(), String> {
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| format!("Could not begin removing the loop region: {error}"))?;
        let removed = transaction
            .execute(
                "DELETE FROM track_preparation_loop_regions WHERE track_id = ?1 AND id = ?2",
                params![track_id, loop_region_id],
            )
            .map_err(|error| format!("Could not remove the manual loop region: {error}"))?;
        if removed == 0 {
            return Err(
                "That loop region no longer exists for this track. Refresh and retry.".to_string(),
            );
        }
        transaction.execute(
            "UPDATE automatic_marker_suggestions SET review_status = 'conflict',
                 review_message = 'The accepted loop region was removed. Review or accept the suggestion again.',
                 accepted_marker_id = NULL, modified_at = ?1
             WHERE suggestion_type = 'loop' AND accepted_marker_id = ?2
               AND analysis_id IN (SELECT id FROM track_marker_analyses WHERE track_id = ?3)",
            params![unix_time_millis(), loop_region_id, track_id],
        ).map_err(|error| format!("Could not update the accepted loop suggestion: {error}"))?;
        transaction
            .commit()
            .map_err(|error| format!("Could not finish removing the loop region: {error}"))?;
        Ok(())
    }

    /// Store a user BPM correction independently from file tags and analysis.
    pub fn set_bpm_correction(&self, track_id: &str, bpm: Option<f64>) -> Result<(), String> {
        if let Some(bpm) = bpm {
            if !bpm.is_finite() || !(MIN_BPM_CORRECTION..=MAX_BPM_CORRECTION).contains(&bpm) {
                return Err(format!(
                    "Manual BPM must be between {MIN_BPM_CORRECTION:.0} and {MAX_BPM_CORRECTION:.0}"
                ));
            }
        }
        let connection = self.connection()?;
        let exists = connection
            .query_row("SELECT 1 FROM tracks WHERE id = ?1", [track_id], |_| Ok(()))
            .optional()
            .map_err(|error| {
                format!("Could not find the catalog track for BPM correction: {error}")
            })?
            .is_some();
        if !exists {
            return Err("That track is no longer in the library. Refresh and retry.".to_string());
        }
        match bpm {
            Some(bpm) => {
                connection
                    .execute(
                        "INSERT INTO bpm_corrections(track_id, bpm, modified_at)
                         VALUES (?1, ?2, ?3)
                         ON CONFLICT(track_id) DO UPDATE SET bpm = excluded.bpm, modified_at = excluded.modified_at",
                        params![track_id, bpm, unix_time_millis()],
                    )
                    .map_err(|error| format!("Could not save the manual BPM correction: {error}"))?;
            }
            None => {
                connection
                    .execute(
                        "DELETE FROM bpm_corrections WHERE track_id = ?1",
                        [track_id],
                    )
                    .map_err(|error| {
                        format!("Could not clear the manual BPM correction: {error}")
                    })?;
            }
        }
        Ok(())
    }

    /// Return a tempo safe for existing beat controls: correction, confident
    /// analysis, then a usable file tag. Uncertain analysis is intentionally skipped.
    pub fn playback_bpm(&self, track_id: &str) -> Result<Option<f64>, String> {
        let connection = self.connection()?;
        let bpm = connection
            .query_row(
                "SELECT COALESCE(
                    correction.bpm,
                    CASE WHEN analysis.status = 'estimated' THEN analysis.candidate_bpm END,
                    track.bpm
                 )
                 FROM tracks track
                 LEFT JOIN bpm_analysis analysis ON analysis.track_id = track.id
                 LEFT JOIN bpm_corrections correction ON correction.track_id = track.id
                 WHERE track.id = ?1",
                [track_id],
                |row| row.get::<_, Option<f64>>(0),
            )
            .optional()
            .map_err(|error| format!("Could not read the selected track tempo: {error}"))?
            .flatten();
        Ok(bpm.filter(|bpm| {
            bpm.is_finite() && (MIN_BPM_CORRECTION..=MAX_BPM_CORRECTION).contains(bpm)
        }))
    }

    pub fn list_folders(&self) -> Result<Vec<LibraryFolder>, String> {
        let connection = self.connection()?;
        let mut statement = connection
            .prepare(
                "SELECT r.id, r.path,
                        COUNT(DISTINCT CASE WHEN l.missing = 0 THEN t.id END),
                        COUNT(DISTINCT CASE WHEN l.missing = 1 THEN t.id END)
                 FROM roots r LEFT JOIN locations l ON l.root_id = r.id
                 LEFT JOIN tracks t ON t.id = l.track_id GROUP BY r.id ORDER BY r.path COLLATE NOCASE",
            )
            .map_err(|error| format!("Could not prepare the music folders: {error}"))?;
        let folders = statement
            .query_map([], |row| {
                Ok(LibraryFolder {
                    id: row.get(0)?,
                    path: row.get(1)?,
                    track_count: row.get::<_, i64>(2)?.max(0) as u64,
                    missing_count: row.get::<_, i64>(3)?.max(0) as u64,
                })
            })
            .map_err(|error| format!("Could not read music folders: {error}"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Could not read a music folder: {error}"))?;
        Ok(folders)
    }

    pub fn list_collections(&self) -> Result<Vec<LibraryCollection>, String> {
        let connection = self.connection()?;
        let mut statement = connection
            .prepare(
                "SELECT c.id, c.name, c.kind, COUNT(ci.track_id)
                 FROM collections c LEFT JOIN collection_items ci ON ci.collection_id = c.id
                 GROUP BY c.id ORDER BY c.kind, c.name COLLATE NOCASE",
            )
            .map_err(|error| format!("Could not prepare the music collections: {error}"))?;
        let collections = statement
            .query_map([], |row| {
                Ok(LibraryCollection {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    kind: row.get(2)?,
                    item_count: row.get::<_, i64>(3)?.max(0) as u64,
                })
            })
            .map_err(|error| format!("Could not read music collections: {error}"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Could not read a music collection: {error}"))?;
        Ok(collections)
    }

    pub fn create_collection(&self, name: &str, kind: &str) -> Result<LibraryCollection, String> {
        let name = validate_collection_name(name)?;
        let kind = match kind {
            "crate" => CollectionKind::Crate,
            "playlist" => CollectionKind::Playlist,
            _ => return Err("Choose a crate or playlist collection type".to_string()),
        };
        let id = new_collection_id();
        let now = unix_time_millis();
        let connection = self.connection()?;
        connection
            .execute(
                "INSERT INTO collections(id, name, kind, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
                params![id, name, kind.as_str(), now],
            )
            .map_err(|error| collection_error("create", error))?;
        Ok(LibraryCollection {
            id,
            name,
            kind: kind.as_str().to_string(),
            item_count: 0,
        })
    }

    pub fn rename_collection(&self, id: &str, name: &str) -> Result<(), String> {
        let name = validate_collection_name(name)?;
        let connection = self.connection()?;
        let changed = connection
            .execute(
                "UPDATE collections SET name = ?2, updated_at = ?3 WHERE id = ?1",
                params![id, name, unix_time_millis()],
            )
            .map_err(|error| collection_error("rename", error))?;
        if changed == 0 {
            return Err(
                "That crate or playlist no longer exists. Refresh the library and retry."
                    .to_string(),
            );
        }
        Ok(())
    }

    pub fn delete_collection(&self, id: &str) -> Result<(), String> {
        let connection = self.connection()?;
        let changed = connection
            .execute("DELETE FROM collections WHERE id = ?1", [id])
            .map_err(|error| format!("Could not delete the collection: {error}"))?;
        if changed == 0 {
            return Err(
                "That crate or playlist no longer exists. Refresh the library and retry."
                    .to_string(),
            );
        }
        Ok(())
    }

    pub fn add_track_to_collection(
        &self,
        collection_id: &str,
        track_id: &str,
    ) -> Result<(), String> {
        let connection = self.connection()?;
        let transaction = connection
            .unchecked_transaction()
            .map_err(|error| format!("Could not add the track to the collection: {error}"))?;
        let exists = transaction
            .query_row("SELECT 1 FROM tracks WHERE id = ?1", [track_id], |_| Ok(()))
            .optional()
            .map_err(|error| format!("Could not find the selected track: {error}"))?
            .is_some();
        if !exists {
            return Err(
                "That track is no longer in the library. Refresh and select it again.".to_string(),
            );
        }
        let position = transaction
            .query_row(
                "SELECT COALESCE(MAX(position) + 1, 0) FROM collection_items WHERE collection_id = ?1",
                [collection_id],
                |row| row.get::<_, i64>(0),
            )
            .map_err(|error| format!("Could not find the collection: {error}"))?;
        transaction
            .execute(
                "INSERT OR IGNORE INTO collection_items(collection_id, track_id, position) VALUES (?1, ?2, ?3)",
                params![collection_id, track_id, position],
            )
            .map_err(|error| format!("Could not add the track to the collection: {error}"))?;
        transaction
            .execute(
                "UPDATE collections SET updated_at = ?2 WHERE id = ?1",
                params![collection_id, unix_time_millis()],
            )
            .map_err(|error| format!("Could not update the collection timestamp: {error}"))?;
        transaction
            .commit()
            .map_err(|error| format!("Could not save the collection item: {error}"))
    }

    pub fn remove_track_from_collection(
        &self,
        collection_id: &str,
        track_id: &str,
    ) -> Result<(), String> {
        let connection = self.connection()?;
        let transaction = connection
            .unchecked_transaction()
            .map_err(|error| format!("Could not remove the track from the collection: {error}"))?;
        transaction
            .execute(
                "DELETE FROM collection_items WHERE collection_id = ?1 AND track_id = ?2",
                params![collection_id, track_id],
            )
            .map_err(|error| format!("Could not remove the track from the collection: {error}"))?;
        normalize_collection_positions(&transaction, collection_id)?;
        transaction
            .execute(
                "UPDATE collections SET updated_at = ?2 WHERE id = ?1",
                params![collection_id, unix_time_millis()],
            )
            .map_err(|error| format!("Could not update the collection timestamp: {error}"))?;
        transaction
            .commit()
            .map_err(|error| format!("Could not save the collection change: {error}"))
    }

    pub fn move_collection_track(
        &self,
        collection_id: &str,
        track_id: &str,
        delta: i32,
    ) -> Result<(), String> {
        if !matches!(delta, -1 | 1) {
            return Err("Playlist movement must be one position up or down".to_string());
        }
        let connection = self.connection()?;
        let transaction = connection
            .unchecked_transaction()
            .map_err(|error| format!("Could not reorder the playlist: {error}"))?;
        let mut statement = transaction
            .prepare(
                "SELECT track_id FROM collection_items WHERE collection_id = ?1 ORDER BY position, track_id",
            )
            .map_err(|error| format!("Could not read playlist order: {error}"))?;
        let mut ids = statement
            .query_map([collection_id], |row| row.get::<_, String>(0))
            .map_err(|error| format!("Could not read playlist order: {error}"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Could not read a playlist item: {error}"))?;
        drop(statement);
        let index = ids
            .iter()
            .position(|item_id| item_id == track_id)
            .ok_or_else(|| "That track is not in this playlist".to_string())?;
        let target = index as i32 + delta;
        if target < 0 || target as usize >= ids.len() {
            return Err("The track is already at the end of the playlist".to_string());
        }
        ids.swap(index, target as usize);
        for (position, item_id) in ids.iter().enumerate() {
            transaction
                .execute(
                    "UPDATE collection_items SET position = ?3 WHERE collection_id = ?1 AND track_id = ?2",
                    params![collection_id, item_id, position as i64],
                )
                .map_err(|error| format!("Could not save playlist order: {error}"))?;
        }
        transaction
            .execute(
                "UPDATE collections SET updated_at = ?2 WHERE id = ?1",
                params![collection_id, unix_time_millis()],
            )
            .map_err(|error| format!("Could not update the playlist timestamp: {error}"))?;
        transaction
            .commit()
            .map_err(|error| format!("Could not save playlist order: {error}"))
    }

    pub fn set_favorite(&self, track_id: &str, favorite: bool) -> Result<(), String> {
        let connection = self.connection()?;
        let changed = connection
            .execute(
                "UPDATE tracks SET favorite = ?2 WHERE id = ?1",
                params![track_id, i64::from(favorite)],
            )
            .map_err(|error| format!("Could not update the track favorite: {error}"))?;
        if changed == 0 {
            return Err("That track is no longer in the library. Refresh and retry.".to_string());
        }
        Ok(())
    }

    pub fn update_user_metadata(
        &self,
        track_id: &str,
        title: &str,
        artist: &str,
        album: &str,
    ) -> Result<(), String> {
        let title = title.trim();
        if title.is_empty() {
            return Err("Track title cannot be empty".to_string());
        }
        if title.chars().count() > 200
            || artist.chars().count() > 200
            || album.chars().count() > 200
        {
            return Err(
                "Track title, artist, and album must each be 200 characters or fewer".to_string(),
            );
        }
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction()
            .map_err(|error| format!("Could not start the metadata update: {error}"))?;
        let changed = transaction
            .execute(
                "UPDATE tracks SET user_title = ?2, user_artist = ?3, user_album = ?4
                 WHERE id = ?1",
                params![track_id, title, nonempty(artist), nonempty(album)],
            )
            .map_err(|error| format!("Could not save track metadata: {error}"))?;
        if changed == 0 {
            return Err("That track is no longer in the library. Refresh and retry.".to_string());
        }
        let (title, artist, album, format, path) = transaction
            .query_row(
                "SELECT COALESCE(user_title, title), COALESCE(user_artist, artist),
                        COALESCE(user_album, album), format,
                        COALESCE((SELECT path FROM locations WHERE track_id = tracks.id
                                  ORDER BY missing ASC, last_seen_generation DESC, id LIMIT 1), '')
                 FROM tracks WHERE id = ?1",
                [track_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, Option<String>>(1)?,
                        row.get::<_, Option<String>>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                    ))
                },
            )
            .map_err(|error| format!("Could not refresh track search details: {error}"))?;
        let search_text = searchable_text(
            &title,
            artist.as_deref(),
            album.as_deref(),
            &format,
            Path::new(&path),
        );
        transaction
            .execute(
                "UPDATE tracks SET search_text = ?2 WHERE id = ?1",
                params![track_id, search_text],
            )
            .map_err(|error| format!("Could not update the track search index: {error}"))?;
        transaction
            .commit()
            .map_err(|error| format!("Could not save track metadata: {error}"))
    }

    pub fn resolve_track_path(&self, track_id: &str) -> Result<PathBuf, String> {
        let connection = self.connection()?;
        let result = connection
            .query_row(
                "SELECT t.load_supported, t.load_status, l.path, r.path
                 FROM tracks t JOIN locations l ON l.track_id = t.id JOIN roots r ON r.id = l.root_id
                 WHERE t.id = ?1 ORDER BY l.missing ASC, l.last_seen_generation DESC, l.id LIMIT 1",
                [track_id],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)? != 0,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                    ))
                },
            )
            .optional()
            .map_err(|error| format!("Could not resolve this library track: {error}"))?;
        let Some((load_supported, load_status, path, root)) = result else {
            return Err(
                "This track is missing from its saved location. Re-scan its folder to locate it."
                    .to_string(),
            );
        };
        if !load_supported {
            return Err(load_status);
        }
        let canonical_root = Path::new(&root).canonicalize().map_err(|_| {
            "The library folder is unavailable. Re-scan it after reconnecting the drive."
                .to_string()
        })?;
        let canonical_path = Path::new(&path).canonicalize().map_err(|_| {
            "The track file is missing or unreadable. Re-scan its folder to recover it.".to_string()
        })?;
        if !canonical_path.starts_with(&canonical_root) || !canonical_path.is_file() {
            return Err("The saved track location no longer matches its selected library folder. Re-scan the folder.".to_string());
        }
        Ok(canonical_path)
    }

    pub fn artwork_data_url(&self, track_id: &str) -> Result<Option<String>, String> {
        let connection = self.connection()?;
        let location = connection
            .query_row(
                "SELECT l.path, r.path FROM locations l
                 JOIN roots r ON r.id = l.root_id WHERE l.track_id = ?1
                 ORDER BY l.missing ASC, l.last_seen_generation DESC, l.id LIMIT 1",
                [track_id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(|error| format!("Could not find the selected track artwork: {error}"))?;
        let Some((path, root)) = location else {
            return Err("This track no longer has a saved music file location".to_string());
        };
        let canonical_root = Path::new(&root)
            .canonicalize()
            .map_err(|_| "The library folder is unavailable".to_string())?;
        let canonical_path = Path::new(&path)
            .canonicalize()
            .map_err(|_| "The track file is missing or unreadable".to_string())?;
        if !canonical_path.starts_with(&canonical_root) || !canonical_path.is_file() {
            return Err("The saved track location is outside its selected folder".to_string());
        }
        let size = fs::metadata(&canonical_path)
            .map_err(|_| "The track file could not be inspected".to_string())?
            .len();
        if size > MAX_ARTWORK_SOURCE_BYTES {
            return Ok(None);
        }

        let mut options = ParseOptions::new();
        options.read_cover_art(true);
        let probe = match Probe::open(&canonical_path) {
            Ok(probe) => probe.options(options),
            Err(_) => return Ok(None),
        };
        let probe = match probe.guess_file_type() {
            Ok(probe) => probe,
            Err(_) => return Ok(None),
        };
        let tagged_file = match probe.read() {
            Ok(file) => file,
            Err(_) => return Ok(None),
        };
        let picture = tagged_file
            .primary_tag()
            .or_else(|| tagged_file.first_tag())
            .and_then(|tag| tag.pictures().first());
        let Some(picture) = picture else {
            return Ok(None);
        };
        let data = picture.data();
        if data.is_empty() || data.len() > MAX_ARTWORK_BYTES {
            return Ok(None);
        }
        let detected_mime = image_mime_type(data);
        let tagged_mime = picture.mime_type().map(ToString::to_string);
        let mime = match (tagged_mime.as_deref(), detected_mime) {
            (Some("image/jpeg"), Some("image/jpeg")) => "image/jpeg",
            (Some("image/png"), Some("image/png")) => "image/png",
            (Some("image/webp"), Some("image/webp")) => "image/webp",
            (None, Some(mime)) => mime,
            _ => return Ok(None),
        };
        Ok(Some(format!(
            "data:{mime};base64,{}",
            BASE64_STANDARD.encode(data)
        )))
    }

    pub fn backup_to(&self, destination: impl AsRef<Path>) -> Result<(), String> {
        let source = self.connection()?;
        let destination_path = destination.as_ref();
        if destination_path == self.database_path {
            return Err("Choose a different location for the library backup".to_string());
        }
        if let Some(parent) = destination_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Could not create the backup folder: {error}"))?;
        }
        let mut target = Connection::open(destination_path)
            .map_err(|error| format!("Could not create the library backup: {error}"))?;
        let backup = Backup::new(&source, &mut target)
            .map_err(|error| format!("Could not start the library backup: {error}"))?;
        backup
            .run_to_completion(128, std::time::Duration::from_millis(10), None)
            .map_err(|error| format!("Could not finish the library backup: {error}"))?;
        drop(backup);
        target
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .map_err(|error| format!("Could not finalize the library backup: {error}"))?;
        Ok(())
    }

    pub fn scan_roots(
        &self,
        roots: &[PathBuf],
        cancellation: &AtomicBool,
        mut report: impl FnMut(ScanProgress),
    ) -> Result<ScanSummary, String> {
        let mut summary = ScanSummary {
            roots_scanned: 0,
            partial_roots: 0,
            files_seen: 0,
            tracks_indexed: 0,
            unsupported: 0,
            unreadable: 0,
            traversal_errors: 0,
            cancelled: false,
        };
        let mut database = self.connection()?;
        let roots_total = roots.len().min(u32::MAX as usize) as u32;

        for root_path in roots {
            if cancellation.load(Ordering::Relaxed) {
                summary.cancelled = true;
                break;
            }
            let root = root_path
                .canonicalize()
                .map_err(|error| format!("Could not access a selected music folder: {error}"))?;
            if !root.is_dir() {
                return Err("A selected library location is not a folder".to_string());
            }
            let root_string = root.to_string_lossy().into_owned();
            let root_id = database
                .query_row(
                    "INSERT INTO roots(path) VALUES (?1) ON CONFLICT(path) DO UPDATE SET path = excluded.path RETURNING id",
                    [&root_string],
                    |row| row.get::<_, i64>(0),
                )
                .map_err(|error| format!("Could not register a music folder: {error}"))?;
            database
                .execute(
                    "UPDATE roots SET scan_generation = scan_generation + 1, scan_state = 'scanning' WHERE id = ?1",
                    [root_id],
                )
                .map_err(|error| format!("Could not start a folder scan: {error}"))?;
            let generation = database
                .query_row(
                    "SELECT scan_generation FROM roots WHERE id = ?1",
                    [root_id],
                    |row| row.get::<_, i64>(0),
                )
                .map_err(|error| format!("Could not read folder scan state: {error}"))?;
            let mut root_had_incomplete_entries = false;

            for entry in WalkDir::new(&root).follow_links(false).into_iter() {
                if cancellation.load(Ordering::Relaxed) {
                    summary.cancelled = true;
                    break;
                }
                let entry = match entry {
                    Ok(entry) => entry,
                    Err(_error) => {
                        summary.traversal_errors += 1;
                        root_had_incomplete_entries = true;
                        report(progress(
                            "scanning",
                            roots_total,
                            summary.roots_scanned,
                            &summary,
                            None,
                            "Some folders could not be read; existing entries are being preserved.",
                        ));
                        continue;
                    }
                };
                if !entry.file_type().is_file() {
                    continue;
                }
                let path = entry.path();
                if !is_candidate_audio(path) {
                    continue;
                }
                summary.files_seen += 1;
                report(progress(
                    "scanning",
                    roots_total,
                    summary.roots_scanned,
                    &summary,
                    Some(path.to_string_lossy().into_owned()),
                    "Reading audio file metadata and identity…",
                ));

                let entry_result = match database.transaction() {
                    Ok(transaction) => match index_file(&transaction, root_id, generation, path) {
                        Ok(indexed) => transaction.commit().map(|()| indexed).map_err(|error| {
                            format!("Could not commit the indexed audio file: {error}")
                        }),
                        Err(error) => Err(error),
                    },
                    Err(error) => Err(format!("Could not start indexing this audio file: {error}")),
                };
                match entry_result {
                    Ok(indexed) => {
                        summary.tracks_indexed += 1;
                        if !indexed.load_supported {
                            summary.unsupported += 1;
                        }
                        if indexed.import_state != "metadata" {
                            summary.unreadable += 1;
                        }
                    }
                    Err(error) => {
                        root_had_incomplete_entries = true;
                        summary.unreadable += 1;
                        report(progress(
                            "scanning",
                            roots_total,
                            summary.roots_scanned,
                            &summary,
                            Some(path.to_string_lossy().into_owned()),
                            &error,
                        ));
                    }
                }
            }

            if cancellation.load(Ordering::Relaxed) {
                summary.cancelled = true;
            }
            if !summary.cancelled {
                if root_had_incomplete_entries {
                    summary.partial_roots += 1;
                    database
                        .execute(
                            "UPDATE roots SET scan_state = 'partial', last_scan_at = ?2 WHERE id = ?1",
                            params![root_id, unix_time_millis()],
                        )
                        .map_err(|error| format!("Could not save partial scan state: {error}"))?;
                } else {
                    let transaction = database
                        .transaction()
                        .map_err(|error| format!("Could not finish the folder scan: {error}"))?;
                    transaction
                        .execute(
                            "UPDATE locations SET missing = 1 WHERE root_id = ?1 AND last_seen_generation != ?2",
                            params![root_id, generation],
                        )
                        .map_err(|error| format!("Could not refresh moved or missing files: {error}"))?;
                    transaction
                        .execute(
                            "UPDATE roots SET scan_state = 'complete', last_scan_at = ?2 WHERE id = ?1",
                            params![root_id, unix_time_millis()],
                        )
                        .map_err(|error| format!("Could not save completed scan state: {error}"))?;
                    transaction
                        .execute(
                            "UPDATE tracks SET missing = NOT EXISTS (
                                SELECT 1 FROM locations WHERE locations.track_id = tracks.id AND locations.missing = 0
                            )",
                            [],
                        )
                        .map_err(|error| {
                            format!("Could not refresh missing track state: {error}")
                        })?;
                    transaction
                        .commit()
                        .map_err(|error| format!("Could not commit the folder scan: {error}"))?;
                    Self::refresh_missing_state_connection(&database)?;
                }
                summary.roots_scanned += 1;
            } else {
                database
                    .execute(
                        "UPDATE roots SET scan_state = 'cancelled' WHERE id = ?1",
                        [root_id],
                    )
                    .map_err(|error| format!("Could not save cancelled scan state: {error}"))?;
                break;
            }
        }

        report(progress(
            if summary.cancelled {
                "cancelled"
            } else if summary.partial_roots > 0 {
                "partial"
            } else {
                "complete"
            },
            roots_total,
            summary.roots_scanned,
            &summary,
            None,
            if summary.cancelled {
                "Scan cancelled. Tracks already indexed remain available."
            } else {
                "Folder scan finished."
            },
        ));
        Ok(summary)
    }
}

#[derive(Debug)]
struct IndexedFile {
    import_state: String,
    load_supported: bool,
}

fn index_file(
    database: &Connection,
    root_id: i64,
    generation: i64,
    path: &Path,
) -> Result<IndexedFile, String> {
    let file_metadata = fs::metadata(path)
        .map_err(|error| format!("Could not read audio file metadata ({})", error.kind()))?;
    let file_size = file_metadata.len();
    let modified_at = file_metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis().min(i64::MAX as u128) as i64)
        .unwrap_or_default();
    let digest = hash_file(path).map_err(|error| {
        format!(
            "Could not read this audio file for duplicate detection ({})",
            error.kind()
        )
    })?;
    let track_id = format!("sha256:{digest}");
    let details = extract_metadata(path);
    let title_fallback = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .filter(|stem| !stem.trim().is_empty())
        .unwrap_or_else(|| "Untitled track".to_string());
    let loadability = local_loadability(path, file_size);
    let now = unix_time_millis();
    let (title, artist, album, duration, format, bpm, key, import_state) = match details {
        Ok(details) => (
            details.title.unwrap_or(title_fallback),
            details.artist,
            details.album,
            details.duration_seconds,
            details.format,
            details.bpm,
            details.musical_key,
            "metadata",
        ),
        Err((format, _message)) => (
            title_fallback,
            None,
            None,
            None,
            format,
            None,
            None,
            "unreadable",
        ),
    };
    let search_text = searchable_text(&title, artist.as_deref(), album.as_deref(), &format, path);
    database
        .execute(
            "INSERT INTO tracks(
                id, content_sha256, title, artist, album, duration_seconds, format, bpm, musical_key,
                file_size, import_state, load_supported, load_status, missing, search_text, first_seen_at, last_seen_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 0, ?14, ?15, ?15)
             ON CONFLICT(id) DO UPDATE SET
                title = excluded.title, artist = excluded.artist, album = excluded.album,
                duration_seconds = excluded.duration_seconds, format = excluded.format,
                bpm = excluded.bpm, musical_key = excluded.musical_key,
                file_size = excluded.file_size, import_state = excluded.import_state,
                load_supported = excluded.load_supported, load_status = excluded.load_status,
                missing = 0, search_text = excluded.search_text, last_seen_at = excluded.last_seen_at",
            params![
                track_id,
                digest,
                title,
                artist,
                album,
                duration,
                format,
                bpm,
                key,
                file_size.min(i64::MAX as u64) as i64,
                import_state,
                i64::from(loadability.0),
                loadability.1,
                search_text,
                now
            ],
        )
        .map_err(|error| format!("Could not add the audio file to the catalog: {error}"))?;
    database
        .execute(
            "INSERT INTO locations(track_id, root_id, path, file_size, modified_at, last_seen_generation, missing)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)
             ON CONFLICT(root_id, path) DO UPDATE SET track_id = excluded.track_id,
                 file_size = excluded.file_size, modified_at = excluded.modified_at,
                 last_seen_generation = excluded.last_seen_generation, missing = 0",
            params![
                track_id,
                root_id,
                path.to_string_lossy(),
                file_size.min(i64::MAX as u64) as i64,
                modified_at,
                generation
            ],
        )
        .map_err(|error| format!("Could not save the audio file location: {error}"))?;
    database
        .execute("UPDATE tracks SET missing = 0 WHERE id = ?1", [&track_id])
        .map_err(|error| format!("Could not clear the track missing state: {error}"))?;
    Ok(IndexedFile {
        import_state: import_state.to_string(),
        load_supported: loadability.0,
    })
}

struct ExtractedMetadata {
    title: Option<String>,
    artist: Option<String>,
    album: Option<String>,
    duration_seconds: Option<f64>,
    format: String,
    bpm: Option<f64>,
    musical_key: Option<String>,
}

fn extract_metadata(path: &Path) -> Result<ExtractedMetadata, (String, String)> {
    let mut options = ParseOptions::new();
    options.read_cover_art(false);
    let tagged_file = Probe::open(path)
        .map_err(|error| (file_format(path), safe_parse_error(error)))?
        .options(options)
        .guess_file_type()
        .map_err(|error| (file_format(path), safe_parse_error(error)))?
        .read()
        .map_err(|error| (file_format(path), safe_parse_error(error)))?;
    let tag = tagged_file
        .primary_tag()
        .or_else(|| tagged_file.first_tag());
    let get = |key| {
        tag.and_then(|tag| tag.get_string(key))
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    };
    let bpm = get(ItemKey::Bpm)
        .or_else(|| get(ItemKey::IntegerBpm))
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|value| value.is_finite() && (1.0..=1000.0).contains(value));
    let duration = tagged_file.properties().duration().as_secs_f64();
    Ok(ExtractedMetadata {
        title: get(ItemKey::TrackTitle),
        artist: get(ItemKey::TrackArtist),
        album: get(ItemKey::AlbumTitle),
        duration_seconds: (duration > 0.0 && duration.is_finite()).then_some(duration),
        format: format!("{:?}", tagged_file.file_type()).to_ascii_uppercase(),
        bpm,
        musical_key: get(ItemKey::InitialKey),
    })
}

fn local_loadability(path: &Path, file_size: u64) -> (bool, String) {
    if file_format(path) == "MP3" {
        if file_size > MAX_PCM_FILE_BYTES {
            return (
                false,
                "This MP3 exceeds the local analysis size limit.".into(),
            );
        }
        let Ok(file) = File::open(path) else {
            return (false, "The MP3 could not be opened.".into());
        };
        let mut reader = sayt_decode::Mp3FrameReader::new(std::io::BufReader::new(file));
        return match reader.next_frame() {
            Ok(Some(frame))
                if (MIN_PCM_SAMPLE_RATE_HZ..=MAX_PCM_SAMPLE_RATE_HZ)
                    .contains(&frame.sample_rate) =>
            {
                (
                    true,
                    "MP3 candidate; the deck validates the decoded audio when loaded.".into(),
                )
            }
            _ => (false, "The MP3 contains no supported decoded audio.".into()),
        };
    }
    if file_format(path) != "WAV" {
        return (
            false,
            "This format is indexed, but the deck loads local PCM WAV and MP3 files.".to_string(),
        );
    }
    if file_size > MAX_PCM_FILE_BYTES {
        return (
            false,
            "This WAV exceeds the deck decoder's 512 MiB file-size limit.".to_string(),
        );
    }
    let reader = match WavReader::open(path) {
        Ok(reader) => reader,
        Err(_) => {
            return (
                false,
                "The deck decoder could not read this WAV header.".to_string(),
            )
        }
    };
    let spec = reader.spec();
    if spec.sample_format != SampleFormat::Int || !matches!(spec.bits_per_sample, 16 | 24 | 32) {
        return (
            false,
            "The deck decoder accepts only 16-, 24-, or 32-bit integer PCM WAV.".to_string(),
        );
    }
    if !matches!(spec.channels, 1 | 2) {
        return (
            false,
            "The deck decoder accepts only mono or stereo WAV.".to_string(),
        );
    }
    if !(MIN_PCM_SAMPLE_RATE_HZ..=MAX_PCM_SAMPLE_RATE_HZ).contains(&spec.sample_rate) {
        return (
            false,
            "The WAV sample rate is outside the deck decoder's supported range.".to_string(),
        );
    }
    let frames = u64::from(reader.duration());
    if frames == 0 || frames > MAX_PCM_FRAMES {
        return (
            false,
            "The WAV duration is empty or exceeds the deck decoder's frame limit.".to_string(),
        );
    }
    (
        true,
        "PCM WAV candidate; the deck validates every sample when loaded.".to_string(),
    )
}

fn hash_file(path: &Path) -> Result<String, std::io::Error> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; HASH_BUFFER_BYTES];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        write!(&mut hex, "{byte:02x}").expect("writing a digest byte into a String cannot fail");
    }
    Ok(hex)
}

fn hash_file_cancellable(path: &Path, cancellation: &AtomicBool) -> Result<Option<String>, String> {
    let metadata = fs::metadata(path)
        .map_err(|error| format!("Could not inspect the selected library file: {error}"))?;
    if metadata.len() > MAX_PCM_FILE_BYTES {
        return Err(format!(
            "This file is {} bytes; BPM analysis is limited to {} bytes",
            metadata.len(),
            MAX_PCM_FILE_BYTES
        ));
    }
    let mut file = File::open(path)
        .map_err(|error| format!("Could not read the selected library file: {error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; HASH_BUFFER_BYTES];
    let mut bytes_read = 0_u64;
    loop {
        if cancellation.load(Ordering::Acquire) {
            return Ok(None);
        }
        let count = file
            .read(&mut buffer)
            .map_err(|error| format!("Could not read the selected library file: {error}"))?;
        if count == 0 {
            break;
        }
        bytes_read += count as u64;
        if bytes_read > MAX_PCM_FILE_BYTES {
            return Err("The selected file grew beyond the analysis size limit.".into());
        }
        hasher.update(&buffer[..count]);
    }
    let mut hex = String::with_capacity(64);
    for byte in hasher.finalize() {
        use std::fmt::Write as _;
        write!(&mut hex, "{byte:02x}").expect("writing a digest byte into a String cannot fail");
    }
    Ok(Some(hex))
}

fn analysis_progress(
    track_id: &str,
    state: &str,
    processed_frames: u64,
    total_frames: Option<u64>,
    candidate_bpm: Option<f64>,
    confidence: Option<f64>,
    message: &str,
) -> BpmAnalysisProgress {
    BpmAnalysisProgress {
        track_id: track_id.to_string(),
        state: state.to_string(),
        processed_frames,
        total_frames,
        candidate_bpm,
        confidence,
        message: message.to_string(),
    }
}

fn read_bpm_analysis(
    connection: &Connection,
    track_id: &str,
) -> Result<Option<StoredBpmAnalysis>, String> {
    connection
        .query_row(
            "SELECT track_id, source_sha256, candidate_bpm, confidence, status, algorithm_version, analyzed_at
             FROM bpm_analysis WHERE track_id = ?1",
            [track_id],
            |row| {
                Ok(StoredBpmAnalysis {
                    record: BpmAnalysisRecord {
                        track_id: row.get(0)?,
                        candidate_bpm: row.get(2)?,
                        confidence: row.get(3)?,
                        status: row.get(4)?,
                        algorithm_version: row.get(5)?,
                        analyzed_at: row.get(6)?,
                    },
                    source_sha256: row.get(1)?,
                })
            },
        )
        .optional()
        .map_err(|error| format!("Could not read the saved BPM analysis: {error}"))
}

fn read_track_waveform(
    connection: &Connection,
    track_id: &str,
) -> Result<Option<StoredTrackWaveform>, String> {
    connection
        .query_row(
            "SELECT encoding_version, source_sha256, peaks
             FROM track_waveforms WHERE track_id = ?1",
            [track_id],
            |row| {
                Ok(StoredTrackWaveform {
                    encoding_version: row.get(0)?,
                    source_sha256: row.get(1)?,
                    peaks: row.get(2)?,
                })
            },
        )
        .optional()
        .map_err(|error| format!("Could not read the saved track waveform: {error}"))
}

fn is_candidate_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            SUPPORTED_AUDIO_EXTENSIONS
                .iter()
                .any(|known| extension.eq_ignore_ascii_case(known))
        })
        .unwrap_or(false)
}

fn file_format(path: &Path) -> String {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_uppercase)
        .unwrap_or_else(|| "AUDIO".to_string())
}

fn location_is_missing(path: &Path) -> bool {
    match fs::metadata(path) {
        Ok(metadata) => !metadata.is_file(),
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    }
}

fn image_mime_type(data: &[u8]) -> Option<&'static str> {
    if data.starts_with(b"\xFF\xD8\xFF") {
        Some("image/jpeg")
    } else if data.starts_with(b"\x89PNG\r\n\x1A\n") {
        Some("image/png")
    } else if data.len() >= 12 && &data[..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

fn safe_parse_error(error: impl std::fmt::Display) -> String {
    let _ = error;
    "Metadata could not be read. The file will remain visible and cannot load until the file itself is valid.".to_string()
}

fn searchable_text(
    title: &str,
    artist: Option<&str>,
    album: Option<&str>,
    format: &str,
    path: &Path,
) -> String {
    format!(
        "{} {} {} {} {}",
        title,
        artist.unwrap_or_default(),
        album.unwrap_or_default(),
        format,
        path.to_string_lossy()
    )
    .to_lowercase()
}

fn normalize_search_separators(search: &str) -> String {
    search
        .chars()
        .map(|character| match character {
            '_' | '-' => ' ',
            character => character,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn validate_collection_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    let length = name.chars().count();
    if length == 0 || length > MAX_COLLECTION_NAME_CHARS {
        return Err(format!(
            "Collection names must contain 1 to {MAX_COLLECTION_NAME_CHARS} characters"
        ));
    }
    if name.chars().any(char::is_control) {
        return Err("Collection names cannot contain control characters".to_string());
    }
    Ok(name.to_string())
}

fn collection_error(action: &str, error: rusqlite::Error) -> String {
    match error {
        rusqlite::Error::SqliteFailure(code, _)
            if code.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE =>
        {
            format!(
                "A crate or playlist named this already exists; choose another name to {action} it"
            )
        }
        other => format!("Could not {action} the music collection: {other}"),
    }
}

fn normalize_collection_positions(
    transaction: &Transaction<'_>,
    collection_id: &str,
) -> Result<(), String> {
    let mut statement = transaction
        .prepare("SELECT track_id FROM collection_items WHERE collection_id = ?1 ORDER BY position, track_id")
        .map_err(|error| format!("Could not read collection order: {error}"))?;
    let ids = statement
        .query_map([collection_id], |row| row.get::<_, String>(0))
        .map_err(|error| format!("Could not read collection order: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not read a collection item: {error}"))?;
    drop(statement);
    for (position, track_id) in ids.iter().enumerate() {
        transaction
            .execute(
                "UPDATE collection_items SET position = ?3 WHERE collection_id = ?1 AND track_id = ?2",
                params![collection_id, track_id, position as i64],
            )
            .map_err(|error| format!("Could not save collection order: {error}"))?;
    }
    Ok(())
}

fn progress(
    state: &str,
    roots_total: u32,
    roots_done: u32,
    summary: &ScanSummary,
    current_file: Option<String>,
    message: &str,
) -> ScanProgress {
    ScanProgress {
        state: state.to_string(),
        roots_total,
        roots_done,
        partial_roots: summary.partial_roots,
        files_seen: summary.files_seen,
        tracks_indexed: summary.tracks_indexed,
        unsupported: summary.unsupported,
        unreadable: summary.unreadable,
        traversal_errors: summary.traversal_errors,
        current_file,
        message: message.to_string(),
    }
}

fn unix_time_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis().min(i64::MAX as u128) as i64)
        .unwrap_or_default()
}

fn new_collection_id() -> String {
    let sequence = NEXT_COLLECTION_ID.fetch_add(1, Ordering::Relaxed);
    format!(
        "collection:{}:{}:{sequence}",
        unix_time_millis(),
        std::process::id()
    )
}

fn nonempty(value: &str) -> Option<&str> {
    let value = value.trim();
    (!value.is_empty()).then_some(value)
}

/// A clonable scan-control handle used by the Tauri command layer.
#[derive(Clone, Default)]
pub struct ScanCancellation(Arc<AtomicBool>);

impl ScanCancellation {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn reset(&self) {
        self.0.store(false, Ordering::Relaxed);
    }

    pub fn flag(&self) -> &AtomicBool {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        collections::HashMap,
        fs,
        io::Write,
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(1);

    struct FixtureDirectory(PathBuf);

    impl FixtureDirectory {
        fn new() -> Self {
            let id = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("sayt-library-test-{}-{id}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for FixtureDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn write_pcm_wav(path: &Path, sample: i16) {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(path, spec).unwrap();
        for _ in 0..4_800 {
            writer.write_sample(sample).unwrap();
        }
        writer.finalize().unwrap();
    }

    fn write_click_wav(path: &Path, bpm: f64, seconds: usize) {
        const SAMPLE_RATE: u32 = 48_000;
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: SAMPLE_RATE,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(path, spec).unwrap();
        let samples_per_beat = (f64::from(SAMPLE_RATE) * 60.0 / bpm).round() as usize;
        for sample_index in 0..SAMPLE_RATE as usize * seconds {
            let within_beat = sample_index % samples_per_beat;
            let sample = if within_beat < 240 {
                let envelope = 1.0 - within_beat as f64 / 240.0;
                (i16::MAX as f64 * envelope * (within_beat as f64 * 0.1).sin()) as i16
            } else {
                0_i16
            };
            writer.write_sample(sample).unwrap();
        }
        writer.finalize().unwrap();
    }

    fn insert_marker_review_fixture(
        connection: &Connection,
        analysis_id: i64,
        candidate_key: &str,
        marker_type: &str,
        position_ms: Option<i64>,
        start_ms: Option<i64>,
        end_ms: Option<i64>,
    ) -> i64 {
        let evidence = serde_json::json!({
            "transitionScore": if marker_type == "cue" { Some(0.72) } else { None::<f64> },
            "repetitionScore": if marker_type == "loop" { Some(0.84) } else { None::<f64> },
            "transientSimilarity": if marker_type == "loop" { Some(0.86) } else { None::<f64> },
            "spectralSimilarity": if marker_type == "loop" { Some(0.82) } else { None::<f64> },
            "energySimilarity": if marker_type == "loop" { Some(0.83) } else { None::<f64> },
        });
        let (suggested_position_ms, suggested_start_ms, suggested_end_ms) =
            (position_ms, start_ms, end_ms);
        connection
            .execute(
                "INSERT INTO automatic_marker_suggestions(
                analysis_id, candidate_key, suggestion_type, suggested_name,
                suggested_position_ms, suggested_start_ms, suggested_end_ms,
                name, position_ms, start_ms, end_ms, heuristic_score, confidence,
                evidence_json, explanation, alignment, source_section_id,
                source_phrase_proposal_id, source_section_kind, review_status,
                review_message, accepted_marker_id, modified_at
             ) VALUES (
                ?1, ?2, ?3, 'Fixture suggestion', ?4, ?5, ?6,
                'Fixture suggestion', ?4, ?5, ?6, 0.72, 'strong',
                ?7, 'Synthetic persistence fixture; not detector output.', 'elapsed_time',
                NULL, NULL, NULL, 'proposed', NULL, NULL, ?8
             )",
                params![
                    analysis_id,
                    candidate_key,
                    marker_type,
                    suggested_position_ms,
                    suggested_start_ms,
                    suggested_end_ms,
                    evidence.to_string(),
                    unix_time_millis()
                ],
            )
            .unwrap();
        connection.last_insert_rowid()
    }

    fn query_all() -> TrackQuery {
        TrackQuery {
            search: String::new(),
            filter: TrackFilter::All,
            collection_id: None,
            folder_id: None,
            sort: "title".to_string(),
            descending: false,
            offset: 0,
            limit: SEARCH_PAGE_SIZE,
        }
    }

    #[test]
    fn imports_real_file_metadata_and_keeps_source_unchanged() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        let wav = root.join("Night Drive.wav");
        write_pcm_wav(&wav, 4_000);
        let original_bytes = fs::read(&wav).unwrap();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let summary = catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        assert_eq!(summary.tracks_indexed, 1);
        let page = catalog.list_tracks(&query_all()).unwrap();
        assert_eq!(page.total, 1);
        assert_eq!(page.items[0].title, "Night Drive");
        assert!(page.items[0].load_supported);
        assert_eq!(fs::read(wav).unwrap(), original_bytes);
    }

    #[test]
    fn identical_content_is_one_track_with_two_locations_and_distinct_content_stays_separate() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("same-name.wav"), 4_000);
        fs::copy(root.join("same-name.wav"), root.join("duplicate.wav")).unwrap();
        write_pcm_wav(&root.join("same-name-copy.wav"), -4_000);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let page = catalog.list_tracks(&query_all()).unwrap();
        assert_eq!(page.total, 2);
        assert_eq!(
            page.items
                .iter()
                .map(|track| track.duplicate_locations)
                .max(),
            Some(2)
        );
    }

    #[test]
    fn rescanning_a_renamed_file_recovers_its_content_identity() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        let before = root.join("before.wav");
        let after = root.join("after.wav");
        write_pcm_wav(&before, 4_000);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let id_before = catalog.list_tracks(&query_all()).unwrap().items[0]
            .id
            .clone();
        fs::rename(&before, &after).unwrap();
        catalog
            .scan_roots(&[root], &AtomicBool::new(false), |_| {})
            .unwrap();
        let track = catalog.list_tracks(&query_all()).unwrap().items.remove(0);
        assert_eq!(track.id, id_before);
        assert!(Path::new(&track.path).ends_with("after.wav"));
        assert!(!track.missing);
    }

    #[test]
    fn unsupported_or_malformed_files_are_visible_but_cannot_load() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("song.mp3"), b"not an MP3").unwrap();
        let float_wav = root.join("float.wav");
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: 48_000,
            bits_per_sample: 32,
            sample_format: SampleFormat::Float,
        };
        let mut writer = hound::WavWriter::create(&float_wav, spec).unwrap();
        writer.write_sample(0.2_f32).unwrap();
        writer.write_sample(-0.2_f32).unwrap();
        writer.finalize().unwrap();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(&[root], &AtomicBool::new(false), |_| {})
            .unwrap();
        let page = catalog.list_tracks(&query_all()).unwrap();
        assert_eq!(page.total, 2);
        assert!(page.items.iter().all(|track| !track.load_supported));
        assert!(page
            .items
            .iter()
            .any(|track| track.import_state == "unreadable"));
    }

    #[test]
    fn bridge_marks_equivalent_local_matches_across_providers() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let connection = catalog.connection().unwrap();
        connection
            .execute(
                "INSERT INTO tracks(id, title, artist, album, duration_seconds, format, file_size,
             import_state, load_supported, load_status, search_text, first_seen_at, last_seen_at)
             VALUES ('shared-local', 'Same Track', 'Same Artist', 'Same Album', 120.0,
             'wav', 0, 'indexed', 1, 'ready', '', 0, 0)",
                [],
            )
            .unwrap();
        drop(connection);
        let apple = fixture.path().join("Apple Music.xml");
        fs::write(&apple, r#"<plist><dict>
            <key>Tracks</key><dict><key>1</key><dict><key>Name</key><string>Same Track</string>
            <key>Artist</key><string>Same Artist</string><key>Album</key><string>Same Album</string>
            <key>Persistent ID</key><string>APPLE-1</string><key>Total Time</key><integer>120000</integer>
            </dict></dict><key>Playlists</key><array><dict><key>Name</key><string>Apple Set</string>
            <key>Playlist Persistent ID</key><string>LIST-1</string><key>Playlist Items</key><array>
            <dict><key>Track ID</key><integer>1</integer></dict></array></dict></array>
            </dict></plist>"#).unwrap();
        let spotify = fixture.path().join("Spotify.json");
        fs::write(
            &spotify,
            r#"{"playlists":[{"name":"Spotify Set","items":[{"track":{
            "trackName":"Same Track","artistName":"Same Artist","albumName":"Same Album",
            "trackUri":"spotify:track:1"}}]}]}"#,
        )
        .unwrap();
        catalog.import_apple_music(&apple).unwrap();
        catalog.import_spotify(&spotify).unwrap();
        let lists = catalog.bridge_playlists().unwrap();
        for list in lists {
            let item = &catalog.bridge_playlist(&list.id, 0, 10).unwrap().items[0];
            assert_eq!(item.local_track_id.as_deref(), Some("shared-local"));
            assert!(item.load_supported);
            assert_eq!(item.other_provider_count, 1);
        }
    }

    #[test]
    fn bridge_requires_review_for_minimal_metadata_and_ambiguity() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let connection = catalog.connection().unwrap();
        connection.execute(
            "INSERT INTO tracks(id, title, artist, format, file_size, import_state, load_supported,
             load_status, search_text, first_seen_at, last_seen_at)
             VALUES ('local', 'Unique title', 'Unique artist', 'wav', 0, 'indexed', 0, 'Test only', '', 0, 0)",
            [],
        ).unwrap();
        drop(connection);
        let export = fixture.path().join("rekordbox.xml");
        let xml = r#"<DJ_PLAYLISTS><COLLECTION>
            <TRACK TrackID="1" Name="Unique title" Artist="Unique artist"/>
            </COLLECTION><PLAYLISTS><NODE Type="1" Name="Set"><TRACK Key="1"/></NODE></PLAYLISTS></DJ_PLAYLISTS>"#;
        fs::write(&export, xml).unwrap();
        catalog.import_rekordbox(&export).unwrap();
        let id = catalog.bridge_playlists().unwrap()[0].id.clone();
        let item = catalog.bridge_playlist(&id, 0, 10).unwrap().items.remove(0);
        assert!(item.local_track_id.is_none());
        assert_eq!(item.match_kind, "possible");
        let connection = catalog.connection().unwrap();
        connection.execute(
            "INSERT INTO tracks(id, title, artist, format, file_size, import_state, load_supported,
             load_status, search_text, first_seen_at, last_seen_at)
             VALUES ('duplicate', 'Unique title', 'Unique artist', 'wav', 0, 'indexed', 0, 'Test only', '', 0, 0)",
            [],
        ).unwrap();
        drop(connection);
        catalog.import_rekordbox(&export).unwrap();
        let item = catalog.bridge_playlist(&id, 0, 10).unwrap().items.remove(0);
        assert!(item.local_track_id.is_none());
        assert_eq!(item.match_kind, "ambiguous");
    }

    #[test]
    fn bridge_refresh_marks_removed_playlists_and_invalidates_reused_track_ids() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let connection = catalog.connection().unwrap();
        connection.execute(
            "INSERT INTO tracks(id, title, artist, format, file_size, import_state, load_supported,
             load_status, search_text, first_seen_at, last_seen_at)
             VALUES ('local', 'Local', 'Artist', 'wav', 0, 'indexed', 0, 'Test only', '', 0, 0)",
            [],
        ).unwrap();
        drop(connection);
        let export = fixture.path().join("rekordbox.xml");
        let xml = |title: &str, second: &str| {
            format!(
                r#"<DJ_PLAYLISTS><COLLECTION><TRACK TrackID="1" Name="{title}" Artist="Artist"/></COLLECTION>
            <PLAYLISTS><NODE Type="1" Name="A"><TRACK Key="1"/></NODE>{second}</PLAYLISTS></DJ_PLAYLISTS>"#
            )
        };
        fs::write(&export, xml("Original", r#"<NODE Type="1" Name="B"/>"#)).unwrap();
        catalog.import_rekordbox(&export).unwrap();
        let playlists = catalog.bridge_playlists().unwrap();
        let id = playlists
            .iter()
            .find(|playlist| playlist.name == "A")
            .unwrap()
            .id
            .clone();
        let key = catalog.bridge_playlist(&id, 0, 10).unwrap().items[0]
            .key
            .clone();
        catalog.set_bridge_match(&id, &key, Some("local")).unwrap();
        fs::write(&export, xml("Different recording", "")).unwrap();
        catalog.import_rekordbox(&export).unwrap();
        let playlists = catalog.bridge_playlists().unwrap();
        assert!(
            playlists
                .iter()
                .find(|playlist| playlist.name == "A")
                .unwrap()
                .source_present
        );
        assert!(
            !playlists
                .iter()
                .find(|playlist| playlist.name == "B")
                .unwrap()
                .source_present
        );
        let item = &catalog.bridge_playlist(&id, 0, 10).unwrap().items[0];
        assert_eq!(item.title, "Different recording");
        assert_eq!(item.match_kind, "unresolved");
        assert!(item.local_track_id.is_none());
    }

    #[test]
    fn bridge_refresh_follows_source_order_until_locally_reordered() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let export = fixture.path().join("rekordbox.xml");
        let xml = |entries: &str| {
            format!(
                r#"<DJ_PLAYLISTS><COLLECTION>
            <TRACK TrackID="1" Name="One"/><TRACK TrackID="2" Name="Two"/>
            <TRACK TrackID="3" Name="Three"/></COLLECTION>
            <PLAYLISTS><NODE Type="1" Name="Set" KeyType="0">{entries}</NODE></PLAYLISTS></DJ_PLAYLISTS>"#
            )
        };
        fs::write(&export, xml(r#"<TRACK Key="1"/><TRACK Key="2"/>"#)).unwrap();
        catalog.import_rekordbox(&export).unwrap();
        let id = catalog.bridge_playlists().unwrap()[0].id.clone();
        fs::write(
            &export,
            xml(r#"<TRACK Key="2"/><TRACK Key="3"/><TRACK Key="1"/>"#),
        )
        .unwrap();
        catalog.import_rekordbox(&export).unwrap();
        let items = catalog.bridge_playlist(&id, 0, 100).unwrap().items;
        assert_eq!(
            items
                .iter()
                .map(|item| item.title.as_str())
                .collect::<Vec<_>>(),
            ["Two", "Three", "One"]
        );
        catalog.move_bridge_item(&id, &items[2].key, -1).unwrap();
        fs::write(&export, xml(r#"<TRACK Key="1"/><TRACK Key="2"/>"#)).unwrap();
        catalog.import_rekordbox(&export).unwrap();
        let items = catalog.bridge_playlist(&id, 0, 100).unwrap().items;
        assert_eq!(
            items
                .iter()
                .map(|item| item.title.as_str())
                .collect::<Vec<_>>(),
            ["Two", "One", "Three"]
        );
        assert!(!items[2].source_present);
    }

    #[test]
    fn same_name_rekordbox_playlists_keep_local_state_after_reorder_and_content_edit() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let export = fixture.path().join("rekordbox.xml");
        let xml = |first: &str, second: &str| {
            format!(
                r#"<DJ_PLAYLISTS><COLLECTION>
                  <TRACK TrackID="1" Name="One"/><TRACK TrackID="2" Name="Two"/>
                  <TRACK TrackID="3" Name="Three"/>
                </COLLECTION><PLAYLISTS><NODE Type="0" Name="ROOT">
                  <NODE Type="0" Name="Folder">
                    <NODE Type="1" Name="Set">{first}</NODE>
                    <NODE Type="1" Name="Set">{second}</NODE>
                  </NODE>
                </NODE></PLAYLISTS></DJ_PLAYLISTS>"#
            )
        };
        fs::write(&export, xml(r#"<TRACK Key="1"/>"#, r#"<TRACK Key="2"/>"#)).unwrap();
        catalog.import_rekordbox(&export).unwrap();
        let initial = catalog.bridge_playlists().unwrap();
        assert_eq!(initial.len(), 2);
        let mut playlist_ids = HashMap::new();
        for playlist in initial {
            let detail = catalog.bridge_playlist(&playlist.id, 0, 10).unwrap();
            let track_id = detail.items[0].source_track_id.clone().unwrap();
            let local_name = format!("Local {track_id}");
            catalog
                .rename_bridge_playlist(&playlist.id, &local_name)
                .unwrap();
            catalog
                .update_bridge_item(
                    &playlist.id,
                    &detail.items[0].key,
                    false,
                    &format!("Note for {track_id}"),
                )
                .unwrap();
            playlist_ids.insert(track_id, playlist.id);
        }

        fs::write(
            &export,
            xml(r#"<TRACK Key="2"/>"#, r#"<TRACK Key="1"/><TRACK Key="3"/>"#),
        )
        .unwrap();
        let refreshed = catalog.import_rekordbox(&export).unwrap();
        assert_eq!((refreshed.playlists, refreshed.entries), (2, 3));
        let current = catalog.bridge_playlists().unwrap();
        assert_eq!(current.len(), 2);
        for (track_id, expected_note) in [("1", "Note for 1"), ("2", "Note for 2")] {
            let id = &playlist_ids[track_id];
            let playlist = current.iter().find(|playlist| &playlist.id == id).unwrap();
            assert_eq!(playlist.name, format!("Local {track_id}"));
            assert!(playlist.source_present);
            let detail = catalog.bridge_playlist(id, 0, 10).unwrap();
            assert!(detail.items.iter().any(|item| {
                item.source_track_id.as_deref() == Some(track_id) && item.note == expected_note
            }));
        }
    }

    #[test]
    fn unrelated_replacement_playlist_does_not_inherit_old_local_state() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let export = fixture.path().join("rekordbox.xml");
        let xml = |track_id: &str| {
            format!(
                r#"<DJ_PLAYLISTS><COLLECTION>
                  <TRACK TrackID="1" Name="One"/><TRACK TrackID="2" Name="Two"/>
                </COLLECTION><PLAYLISTS><NODE Type="0" Name="ROOT">
                  <NODE Type="1" Name="Set"><TRACK Key="{track_id}"/></NODE>
                </NODE></PLAYLISTS></DJ_PLAYLISTS>"#
            )
        };
        fs::write(&export, xml("1")).unwrap();
        catalog.import_rekordbox(&export).unwrap();
        let original = catalog.bridge_playlists().unwrap().remove(0);
        let original_item = catalog.bridge_playlist(&original.id, 0, 10).unwrap().items[0].clone();
        catalog
            .rename_bridge_playlist(&original.id, "My saved set")
            .unwrap();
        catalog
            .update_bridge_item(&original.id, &original_item.key, true, "Keep on old item")
            .unwrap();

        fs::write(&export, xml("2")).unwrap();
        catalog.import_rekordbox(&export).unwrap();
        let playlists = catalog.bridge_playlists().unwrap();
        assert_eq!(playlists.len(), 2);
        let old = playlists
            .iter()
            .find(|playlist| playlist.id == original.id)
            .unwrap();
        assert!(!old.source_present);
        assert_eq!(old.name, "My saved set");
        let replacement = playlists
            .iter()
            .find(|playlist| playlist.source_present)
            .unwrap();
        assert_ne!(replacement.id, original.id);
        assert_eq!(replacement.name, "Set");
        let replacement_item = catalog
            .bridge_playlist(&replacement.id, 0, 10)
            .unwrap()
            .items[0]
            .clone();
        assert!(!replacement_item.hidden);
        assert!(replacement_item.note.is_empty());
    }

    #[test]
    fn bridge_refresh_preserves_local_organization_and_ambiguous_matches() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let connection = catalog.connection().unwrap();
        for (id, title, duration) in [
            ("local-one", "One", 123.0),
            ("local-two", "Two", 100.0),
            ("local-two-alt", "Two", 100.0),
        ] {
            connection.execute(
                "INSERT INTO tracks(id, title, artist, album, duration_seconds, format,
                    file_size, import_state, load_supported, load_status, search_text, first_seen_at, last_seen_at)
                 VALUES (?1, ?2, 'Artist', 'Album', ?3, 'wav', 0, 'indexed', 0, 'Test only', '', 0, 0)",
                params![id, title, duration],
            ).unwrap();
        }
        drop(connection);
        let export = fixture.path().join("rekordbox.xml");
        let xml = |entries: &str| {
            format!(
                r#"<DJ_PLAYLISTS><COLLECTION>
            <TRACK TrackID="1" Name="One" Artist="Artist" Album="Album" TotalTime="123"/>
            <TRACK TrackID="2" Name="Two" Artist="Artist" Album="Album" TotalTime="100"/>
            </COLLECTION><PLAYLISTS><NODE Type="0" Name="ROOT">
            <NODE Type="1" Name="Set" KeyType="0">{entries}</NODE>
            </NODE></PLAYLISTS></DJ_PLAYLISTS>"#
            )
        };
        fs::write(
            &export,
            xml(r#"<TRACK Key="1"/><TRACK Key="2"/><TRACK Key="2"/>"#),
        )
        .unwrap();
        let first = catalog.import_rekordbox(&export).unwrap();
        assert_eq!((first.playlists, first.entries, first.resolved), (1, 3, 1));
        let id = catalog.bridge_playlists().unwrap()[0].id.clone();
        let items = catalog.bridge_playlist(&id, 0, 100).unwrap().items;
        assert_eq!(items[0].local_track_id.as_deref(), Some("local-one"));
        assert_eq!(items[1].match_kind, "ambiguous");
        assert_eq!(
            catalog
                .bridge_match_candidates(&id, &items[1].key)
                .unwrap()
                .len(),
            2
        );
        catalog
            .update_bridge_item(&id, &items[0].key, true, "Keep this note")
            .unwrap();
        catalog
            .set_bridge_match(&id, &items[1].key, Some("local-two-alt"))
            .unwrap();
        catalog.move_bridge_item(&id, &items[2].key, -1).unwrap();
        catalog.rename_bridge_playlist(&id, "My set").unwrap();
        catalog.add_bridge_local_track(&id, "local-two").unwrap();

        fs::write(&export, xml(r#"<TRACK Key="2"/><TRACK Key="1"/>"#)).unwrap();
        let second = catalog.import_rekordbox(&export).unwrap();
        assert_eq!(
            (second.playlists, second.entries, second.resolved),
            (1, 2, 2)
        );
        let refreshed = catalog.bridge_playlist(&id, 0, 100).unwrap();
        assert_eq!(refreshed.playlist.name, "My set");
        assert_eq!(refreshed.total, 4);
        assert_eq!(refreshed.playlist.item_count, refreshed.total);
        assert_eq!(refreshed.items[0].note, "Keep this note");
        assert!(refreshed.items[0].hidden);
        assert!(!refreshed.items[1].source_present);
        assert_eq!(
            refreshed.items[2].local_track_id.as_deref(),
            Some("local-two-alt")
        );
        assert_eq!(refreshed.items[2].match_kind, "manual");
        assert_eq!(refreshed.items[3].origin, "local");
        assert!(catalog.add_bridge_local_track(&id, "local-two").is_err());
        catalog.import_rekordbox(&export).unwrap();
        assert_eq!(catalog.bridge_playlist(&id, 0, 100).unwrap().total, 4);
    }

    #[test]
    fn collections_persist_membership_and_playlist_order_and_never_touch_audio() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("one.wav"), 100);
        write_pcm_wav(&root.join("two.wav"), 200);
        let audio_before = fs::read(root.join("one.wav")).unwrap();
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let mut tracks = catalog.list_tracks(&query_all()).unwrap().items;
        tracks.sort_by(|left, right| left.title.cmp(&right.title));
        let playlist = catalog.create_collection("Warmup", "playlist").unwrap();
        catalog
            .add_track_to_collection(&playlist.id, &tracks[0].id)
            .unwrap();
        catalog
            .add_track_to_collection(&playlist.id, &tracks[1].id)
            .unwrap();
        catalog
            .move_collection_track(&playlist.id, &tracks[1].id, -1)
            .unwrap();
        let mut list_query = query_all();
        list_query.collection_id = Some(playlist.id.clone());
        assert_eq!(
            catalog.list_tracks(&list_query).unwrap().items[0].id,
            tracks[1].id
        );
        drop(catalog);
        let reopened = LibraryCatalog::open(&data).unwrap();
        assert_eq!(reopened.list_collections().unwrap()[0].item_count, 2);
        reopened.delete_collection(&playlist.id).unwrap();
        assert!(reopened.list_collections().unwrap().is_empty());
        assert_eq!(fs::read(root.join("one.wav")).unwrap(), audio_before);
    }

    #[test]
    fn scan_cancellation_stops_before_visiting_a_root() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("one.wav"), 100);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let cancellation = AtomicBool::new(true);
        let summary = catalog.scan_roots(&[root], &cancellation, |_| {}).unwrap();
        assert!(summary.cancelled);
        assert_eq!(summary.files_seen, 0);
    }

    #[test]
    fn cancelled_partial_scan_keeps_old_files_present_until_a_complete_reconcile() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        let old_file = root.join("Old.wav");
        write_pcm_wav(&old_file, 100);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        fs::remove_file(&old_file).unwrap();
        write_pcm_wav(&root.join("One.wav"), 110);
        write_pcm_wav(&root.join("Two.wav"), 120);
        let cancellation = AtomicBool::new(false);
        let summary = catalog
            .scan_roots(std::slice::from_ref(&root), &cancellation, |progress| {
                if progress.current_file.is_some() && progress.tracks_indexed >= 1 {
                    cancellation.store(true, Ordering::Relaxed);
                }
            })
            .unwrap();

        assert!(summary.cancelled);
        assert_eq!(summary.tracks_indexed, 2);
        let mut old_query = query_all();
        old_query.search = "old".to_string();
        let old_track = catalog.list_tracks(&old_query).unwrap().items.remove(0);
        assert!(!old_track.missing);
        assert_eq!(catalog.list_tracks(&query_all()).unwrap().total, 3);
    }

    #[test]
    fn unreadable_candidate_makes_root_partial_and_does_not_mark_old_location_missing() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        let disappearing = root.join("Disappearing.wav");
        write_pcm_wav(&disappearing, 100);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();

        let mut removed = false;
        let mut final_state = None;
        let summary = catalog
            .scan_roots(
                std::slice::from_ref(&root),
                &AtomicBool::new(false),
                |progress| {
                    if progress.state != "scanning" {
                        final_state = Some(progress.state.clone());
                    }
                    if progress
                        .current_file
                        .as_deref()
                        .is_some_and(|path| path.ends_with("Disappearing.wav"))
                        && !removed
                    {
                        fs::remove_file(&disappearing).unwrap();
                        removed = true;
                    }
                },
            )
            .unwrap();

        assert_eq!(summary.unreadable, 1);
        assert_eq!(summary.roots_scanned, 1);
        assert_eq!(summary.partial_roots, 1);
        assert_eq!(final_state.as_deref(), Some("partial"));
        let connection = catalog.connection().unwrap();
        let scan_state: String = connection
            .query_row("SELECT scan_state FROM roots", [], |row| row.get(0))
            .unwrap();
        assert_eq!(scan_state, "partial");
        let mut query = query_all();
        query.search = "disappearing".to_string();
        assert!(!catalog.list_tracks(&query).unwrap().items[0].missing);
    }

    #[test]
    fn search_sort_filters_favorite_and_user_metadata_work_on_scanned_files() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("Alpha.wav"), 100);
        write_pcm_wav(&root.join("Zebra.wav"), 200);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();

        let mut descending = query_all();
        descending.sort = "title".to_string();
        descending.descending = true;
        assert_eq!(
            catalog.list_tracks(&descending).unwrap().items[0].title,
            "Zebra"
        );

        let mut search = query_all();
        search.search = "alpha".to_string();
        let alpha = catalog.list_tracks(&search).unwrap().items.remove(0);
        assert_eq!(alpha.title, "Alpha");
        catalog
            .update_user_metadata(&alpha.id, "After Hours", "Local Artist", "Test Album")
            .unwrap();
        let mut edited_search = query_all();
        edited_search.search = "after hours".to_string();
        assert_eq!(
            catalog.list_tracks(&edited_search).unwrap().items[0].id,
            alpha.id
        );

        catalog.set_favorite(&alpha.id, true).unwrap();
        let mut favorites = query_all();
        favorites.filter = TrackFilter::Favorites;
        assert_eq!(catalog.list_tracks(&favorites).unwrap().total, 1);
        let mut unanalyzed = query_all();
        unanalyzed.filter = TrackFilter::Unanalyzed;
        assert_eq!(catalog.list_tracks(&unanalyzed).unwrap().total, 2);
        let folder = catalog.list_folders().unwrap().remove(0);
        let mut folder_query = query_all();
        folder_query.folder_id = Some(folder.id);
        assert_eq!(catalog.list_tracks(&folder_query).unwrap().total, 2);
    }

    #[test]
    fn multi_term_search_matches_separated_filename_words_case_insensitively() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("eq_low_100hz.wav"), 100);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();

        let mut search = query_all();
        search.search = "  EQ   low  ".to_string();
        let matches = catalog.list_tracks(&search).unwrap();
        assert_eq!(matches.total, 1);
        assert_eq!(matches.items[0].title, "eq_low_100hz");

        search.search = "eq silent".to_string();
        assert_eq!(catalog.list_tracks(&search).unwrap().total, 0);

        search.search = "___".to_string();
        assert_eq!(catalog.list_tracks(&search).unwrap().total, 0);
    }

    #[test]
    fn bpm_analysis_and_manual_correction_persist_as_separate_values() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_click_wav(&root.join("Tempo test.wav"), 120.0, 16);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track = catalog.list_tracks(&query_all()).unwrap().items.remove(0);

        let mut progress = Vec::new();
        let analyzed = catalog
            .analyze_bpm(&track.id, &AtomicBool::new(false), |item| {
                progress.push(item.state);
            })
            .unwrap()
            .unwrap();
        let candidate = analyzed
            .candidate_bpm
            .expect("the fixture has a periodic pulse");
        assert!(
            (candidate - 60.0).abs() < 2.0 || (candidate - 120.0).abs() < 2.0,
            "candidate was {candidate}"
        );
        assert_eq!(analyzed.status, "uncertain");
        assert!(progress.iter().any(|state| state == "analyzing"));
        assert_eq!(progress.last().map(String::as_str), Some("uncertain"));

        catalog.set_bpm_correction(&track.id, Some(124.5)).unwrap();
        let saved = catalog.list_tracks(&query_all()).unwrap().items.remove(0);
        assert_eq!(saved.bpm, None, "analysis does not overwrite the file tag");
        assert_eq!(saved.bpm_analysis_candidate, analyzed.candidate_bpm);
        assert_eq!(saved.bpm_analysis_status.as_deref(), Some("uncertain"));
        assert_eq!(saved.bpm_correction, Some(124.5));
        assert_eq!(catalog.playback_bpm(&track.id).unwrap(), Some(124.5));
        let waveform = catalog.waveform_peaks(&track.id).unwrap().unwrap();
        assert_eq!(waveform.len(), bpm_analysis::WAVEFORM_PEAK_COUNT);
        assert!(waveform.iter().any(|peak| *peak > 0.9));

        drop(catalog);
        let reopened = LibraryCatalog::open(data).unwrap();
        let restored = reopened.list_tracks(&query_all()).unwrap().items.remove(0);
        assert_eq!(restored.bpm_analysis_candidate, analyzed.candidate_bpm);
        assert_eq!(restored.bpm_correction, Some(124.5));
        assert_eq!(reopened.waveform_peaks(&track.id).unwrap(), Some(waveform));
        let cached = reopened
            .analyze_bpm(&track.id, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        assert_eq!(cached, analyzed);
        reopened.set_bpm_correction(&track.id, None).unwrap();
        assert_eq!(
            reopened.list_tracks(&query_all()).unwrap().items[0].bpm_correction,
            None
        );
        assert_eq!(reopened.playback_bpm(&track.id).unwrap(), None);
    }

    #[test]
    fn automatic_grid_persists_without_overwriting_manual_annotations() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_click_wav(&root.join("Tempo.wav"), 120.0, 16);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        catalog.set_bpm_correction(&id, Some(123.0)).unwrap();
        catalog.set_beatgrid_anchor_ms(&id, Some(20)).unwrap();
        let result = catalog
            .analyze_beatgrid(&id, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        assert!(result.estimate.candidate_bpm.is_some());
        assert_eq!(catalog.playback_bpm(&id).unwrap(), Some(123.0));
        assert_eq!(catalog.beatgrid_anchor_ms(&id).unwrap(), Some(20));
        drop(catalog);
        let reopened = LibraryCatalog::open(&data).unwrap();
        assert_eq!(
            reopened.beatgrid_analysis(&id).unwrap().unwrap().estimate,
            result.estimate
        );
        reopened.clear_beatgrid_analysis(&id).unwrap();
        assert!(reopened.beatgrid_analysis(&id).unwrap().is_none());
        assert_eq!(reopened.beatgrid_anchor_ms(&id).unwrap(), Some(20));
        assert_eq!(reopened.playback_bpm(&id).unwrap(), Some(123.0));
    }

    #[test]
    fn automatic_grid_acceptance_and_v10_migration_preserve_manual_data() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_click_wav(&root.join("Tempo.wav"), 120.0, 16);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        catalog.set_bpm_correction(&id, Some(123.0)).unwrap();
        catalog.set_beatgrid_anchor_ms(&id, Some(20)).unwrap();
        catalog.connection().unwrap().execute_batch(
            "DROP TABLE IF EXISTS automatic_marker_suggestions; DROP TABLE IF EXISTS track_marker_analyses; DROP TABLE IF EXISTS automatic_phrase_proposals; DROP TABLE IF EXISTS track_phrase_analyses;
             DROP TABLE IF EXISTS track_key_corrections; DROP TABLE IF EXISTS track_key_analyses; DROP TABLE automatic_beatgrids; PRAGMA user_version = 10;"
        ).unwrap();
        drop(catalog);
        let migrated = LibraryCatalog::open(&data).unwrap();
        assert_eq!(migrated.playback_bpm(&id).unwrap(), Some(123.0));
        assert_eq!(migrated.beatgrid_anchor_ms(&id).unwrap(), Some(20));
        let estimate = GridEstimate {
            candidate_bpm: Some(120.0),
            interval_ms: Some(500.0),
            phase_ms: Some(125.0),
            downbeat_ms: Some(625.0),
            downbeat_evidence: None,
            confidence: 0.9,
            classification: GridConfidence::High,
            alternatives: Vec::new(),
            status: GridStatus::Candidate,
            reason: "Fixture".into(),
        };
        migrated.connection().unwrap().execute(
            "INSERT INTO automatic_beatgrids(track_id, source_sha256, algorithm_version, estimate_json, analyzed_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, id.strip_prefix("sha256:").unwrap(), beatgrid_analysis::VERSION,
                serde_json::to_string(&estimate).unwrap(), unix_time_millis()],
        ).unwrap();
        migrated.apply_beatgrid_tempo(&id).unwrap();
        assert_eq!(migrated.playback_bpm(&id).unwrap(), Some(120.0));
        assert_eq!(migrated.beatgrid_anchor_ms(&id).unwrap(), Some(20));
        migrated.apply_beatgrid_downbeat(&id, 626).unwrap();
        assert_eq!(migrated.beatgrid_anchor_ms(&id).unwrap(), Some(626));
        migrated.clear_beatgrid_analysis(&id).unwrap();
        assert_eq!(migrated.beatgrid_anchor_ms(&id).unwrap(), Some(626));
        assert!(migrated.apply_beatgrid_tempo(&id).is_err());
    }

    #[test]
    fn automatic_grid_cancellation_and_staleness_do_not_apply_candidates() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        let wav = root.join("Tempo.wav");
        write_click_wav(&wav, 120.0, 16);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        assert!(catalog
            .analyze_beatgrid(&id, &AtomicBool::new(true), |_| {})
            .unwrap()
            .is_none());
        assert!(catalog.beatgrid_analysis(&id).unwrap().is_none());
        let cancellation = AtomicBool::new(false);
        assert!(catalog
            .analyze_beatgrid(&id, &cancellation, |progress| {
                if progress.state == "analyzing" {
                    cancellation.store(true, Ordering::Release);
                }
            })
            .unwrap()
            .is_none());
        assert!(catalog.beatgrid_analysis(&id).unwrap().is_none());
        catalog
            .analyze_beatgrid(&id, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        catalog.connection().unwrap().execute(
            "UPDATE automatic_beatgrids SET algorithm_version = 'older-version' WHERE track_id = ?1", [&id],
        ).unwrap();
        assert_eq!(
            catalog
                .beatgrid_analysis(&id)
                .unwrap()
                .unwrap()
                .estimate
                .status,
            GridStatus::Stale
        );
        assert!(catalog.apply_beatgrid_tempo(&id).is_err());
        catalog
            .connection()
            .unwrap()
            .execute(
                "UPDATE automatic_beatgrids SET algorithm_version = ?2 WHERE track_id = ?1",
                params![id, beatgrid_analysis::VERSION],
            )
            .unwrap();
        write_pcm_wav(&wav, 2_000);
        assert_eq!(
            catalog
                .beatgrid_analysis(&id)
                .unwrap()
                .unwrap()
                .estimate
                .status,
            GridStatus::Stale
        );
        assert!(catalog
            .analyze_beatgrid(&id, &AtomicBool::new(false), |_| {})
            .is_err());
    }

    #[test]
    fn grid_reanalysis_reopens_without_changing_manual_preparation() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_click_wav(&root.join("Tempo.wav"), 120.0, 16);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        catalog.set_bpm_correction(&id, Some(123.0)).unwrap();
        catalog.set_beatgrid_anchor_ms(&id, Some(20)).unwrap();
        let phrase = catalog
            .add_phrase_section(&id, PhraseSectionKind::Intro, 0, 2000)
            .unwrap();
        let cue = catalog
            .add_preparation_cue_point(&id, "Intro", 1000)
            .unwrap();
        let region = catalog
            .add_preparation_loop_region(&id, "Loop", 2000, 4000)
            .unwrap();
        catalog
            .analyze_beatgrid(&id, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        catalog.connection().unwrap().execute(
            "UPDATE automatic_beatgrids SET algorithm_version = 'rms-onset-phase-v1', analyzed_at = 9223372036854775807 WHERE track_id = ?1",
            [&id],
        ).unwrap();
        let stale = catalog.beatgrid_analysis(&id).unwrap().unwrap();
        assert_eq!(stale.estimate.status, GridStatus::Stale);
        assert!(stale.estimate.downbeat_ms.is_none());
        let fresh = catalog
            .analyze_beatgrid(&id, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        drop(catalog);
        let reopened = LibraryCatalog::open(&data).unwrap();
        let restored = reopened.beatgrid_analysis(&id).unwrap().unwrap();
        assert_eq!(restored.algorithm_version, beatgrid_analysis::VERSION);
        assert_eq!(restored.estimate, fresh.estimate);
        assert_eq!(reopened.playback_bpm(&id).unwrap(), Some(123.0));
        assert_eq!(reopened.beatgrid_anchor_ms(&id).unwrap(), Some(20));
        assert_eq!(reopened.phrase_sections(&id).unwrap(), vec![phrase]);
        assert_eq!(reopened.preparation_cue_points(&id).unwrap(), vec![cue]);
        assert_eq!(
            reopened.preparation_loop_regions(&id).unwrap(),
            vec![region]
        );
        reopened.clear_beatgrid_analysis(&id).unwrap();
        assert!(reopened.beatgrid_analysis(&id).unwrap().is_none());
        assert_eq!(reopened.beatgrid_anchor_ms(&id).unwrap(), Some(20));
    }

    #[test]
    fn key_analysis_and_correction_remain_separate_on_reopen() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        let wav = root.join("Tempo.wav");
        write_click_wav(&wav, 120.0, 16);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        let correction = MusicalKey {
            tonic: 9,
            mode: KeyMode::Minor,
        };
        catalog.set_key_correction(&id, Some(correction)).unwrap();
        assert!(catalog
            .set_key_correction(
                &id,
                Some(MusicalKey {
                    tonic: 12,
                    mode: KeyMode::Major
                })
            )
            .is_err());
        assert!(catalog
            .analyze_key(&id, &AtomicBool::new(true), |_| {})
            .unwrap()
            .is_none());
        assert!(catalog.key_preparation(&id).unwrap().analysis.is_none());
        let estimate = catalog
            .analyze_key(&id, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        drop(catalog);
        let reopened = LibraryCatalog::open(&data).unwrap();
        let saved = reopened.key_preparation(&id).unwrap();
        assert_eq!(saved.correction, Some(correction));
        assert_eq!(saved.analysis.unwrap().estimate, Some(estimate));
        reopened
            .connection()
            .unwrap()
            .execute(
                "UPDATE track_key_analyses SET algorithm_version = 'older' WHERE track_id = ?1",
                [&id],
            )
            .unwrap();
        let stale = reopened.key_preparation(&id).unwrap();
        assert!(stale.analysis.unwrap().stale);
        assert_eq!(stale.correction, Some(correction));
        reopened
            .connection()
            .unwrap()
            .execute(
                "UPDATE track_key_analyses SET algorithm_version = ?1 WHERE track_id = ?2",
                params![key_analysis::VERSION, &id],
            )
            .unwrap();
        assert!(
            !reopened
                .key_preparation(&id)
                .unwrap()
                .analysis
                .unwrap()
                .stale
        );
        write_pcm_wav(&wav, 2000);
        let changed_source = reopened.key_preparation(&id).unwrap();
        assert!(changed_source.analysis.unwrap().stale);
        assert_eq!(changed_source.correction, Some(correction));
        assert!(reopened
            .analyze_key(&id, &AtomicBool::new(false), |_| {})
            .is_err());
        reopened.set_key_correction(&id, None).unwrap();
        assert!(reopened.key_preparation(&id).unwrap().correction.is_none());
    }

    #[test]
    fn phrase_proposals_persist_review_and_acceptance_without_merging_manual_annotations() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_click_wav(&root.join("Repeating groove.wav"), 120.0, 40);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track_id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        let manual = catalog
            .add_phrase_section(&track_id, PhraseSectionKind::Intro, 0, 5_000)
            .unwrap();
        let mut terminal_state = String::new();
        let generated = catalog
            .analyze_phrases(&track_id, &AtomicBool::new(false), |progress| {
                terminal_state = progress.state;
            })
            .unwrap()
            .unwrap();
        assert_eq!(terminal_state, "complete");
        assert_eq!(generated.algorithm_version, phrase_analysis::VERSION);
        assert_eq!(generated.coverage_ms, 40_000);
        assert!(
            !generated.proposals.is_empty(),
            "generated proposals: {:#?}",
            generated.proposals
        );

        let proposal = &generated.proposals[0];
        assert_eq!(proposal.status, PhraseProposalStatus::Conflict);
        let conflict = catalog
            .edit_phrase_proposal(
                &track_id,
                proposal.id,
                1_000,
                4_000,
                Some(PhraseSectionKind::Drop),
            )
            .unwrap();
        assert_eq!(conflict.status, PhraseProposalStatus::Conflict);
        assert!(catalog
            .accept_phrase_proposal(&track_id, proposal.id)
            .unwrap_err()
            .contains("overlaps"));
        let edited = catalog
            .edit_phrase_proposal(
                &track_id,
                proposal.id,
                5_000,
                25_000,
                Some(PhraseSectionKind::Drop),
            )
            .unwrap();
        assert_eq!(edited.status, PhraseProposalStatus::Proposed);
        let accepted = catalog
            .accept_phrase_proposal(&track_id, proposal.id)
            .unwrap();
        assert_eq!(accepted.kind, PhraseSectionKind::Drop);
        assert_eq!(
            catalog
                .accept_phrase_proposal(&track_id, proposal.id)
                .unwrap()
                .id,
            accepted.id
        );
        assert_eq!(
            catalog.phrase_sections(&track_id).unwrap(),
            vec![manual.clone(), accepted.clone()]
        );

        let edge_evidence = PhraseBoundaryEvidence {
            heuristic_score: 0.2,
            energy_change: 0.1,
            spectral_change: 0.1,
            transient_change: 0.1,
            flux_change: 0.1,
            alignment: PhraseAlignment::TrackEdge,
        };
        let evidence_json = serde_json::to_string(&(edge_evidence, edge_evidence)).unwrap();
        let connection = catalog.connection().unwrap();
        connection
            .execute(
                "INSERT INTO automatic_phrase_proposals(
               analysis_id, suggested_start_ms, suggested_end_ms, suggested_kind,
               start_ms, end_ms, kind, heuristic_score, confidence, evidence_json,
               explanation, review_status, modified_at
             ) VALUES (?1, 30_000, 35_000, NULL, 30_000, 35_000, NULL, 0.2, 'low', ?2,
                       'Synthetic rejection fixture', 'proposed', ?3)",
                params![generated.id, evidence_json, unix_time_millis()],
            )
            .unwrap();
        let rejected_id = connection.last_insert_rowid();
        drop(connection);
        assert_eq!(
            catalog
                .reject_phrase_proposal(&track_id, rejected_id)
                .unwrap()
                .status,
            PhraseProposalStatus::Rejected
        );

        drop(catalog);
        let reopened = LibraryCatalog::open(&data).unwrap();
        let restored = reopened
            .phrase_preparation(&track_id)
            .unwrap()
            .analysis
            .unwrap();
        assert!(!restored.stale);
        let restored_accepted = restored
            .proposals
            .iter()
            .find(|entry| entry.accepted_section_id == Some(accepted.id))
            .unwrap();
        assert_eq!(restored_accepted.status, PhraseProposalStatus::Accepted);
        assert_eq!(restored_accepted.start_ms, accepted.start_ms);
        assert_eq!(restored_accepted.kind, Some(accepted.kind));
        assert_eq!(
            restored
                .proposals
                .iter()
                .find(|entry| entry.id == rejected_id)
                .unwrap()
                .status,
            PhraseProposalStatus::Rejected
        );

        let refreshed = reopened
            .analyze_phrases(&track_id, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        assert_eq!(
            refreshed.proposals[0].status,
            PhraseProposalStatus::Accepted
        );
        assert_eq!(
            refreshed.proposals[0].accepted_section_id,
            Some(accepted.id)
        );
        assert_eq!(
            reopened.phrase_sections(&track_id).unwrap(),
            vec![manual, accepted]
        );
        reopened.connection().unwrap().execute(
            "UPDATE track_phrase_analyses SET algorithm_version = 'older-phrase-analyzer' WHERE track_id = ?1",
            [&track_id],
        ).unwrap();
        assert!(
            reopened
                .phrase_preparation(&track_id)
                .unwrap()
                .analysis
                .unwrap()
                .stale
        );
        assert!(reopened
            .edit_phrase_proposal(
                &track_id,
                refreshed.proposals[0].id,
                5_000,
                25_000,
                Some(PhraseSectionKind::Drop),
            )
            .unwrap_err()
            .contains("stale"));
    }

    #[test]
    fn cancelled_or_changed_phrase_analysis_does_not_persist_partial_proposals() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        let wav = root.join("Phrase source.wav");
        write_click_wav(&wav, 120.0, 40);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track_id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        let mut cancelled_state = String::new();
        assert!(catalog
            .analyze_phrases(&track_id, &AtomicBool::new(true), |progress| {
                cancelled_state = progress.state;
            })
            .unwrap()
            .is_none());
        assert_eq!(cancelled_state, "cancelled");
        assert!(catalog
            .phrase_preparation(&track_id)
            .unwrap()
            .analysis
            .is_none());

        write_pcm_wav(&wav, 2_000);
        assert!(catalog
            .analyze_phrases(&track_id, &AtomicBool::new(false), |_| {})
            .unwrap_err()
            .contains("file changed since import"));
        assert!(catalog
            .phrase_preparation(&track_id)
            .unwrap()
            .analysis
            .is_none());
    }

    #[test]
    fn schema_v12_to_v14_preserves_existing_track_and_bridge_data() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_click_wav(&root.join("Preparation.wav"), 120.0, 40);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track_id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        catalog.set_bpm_correction(&track_id, Some(123.0)).unwrap();
        catalog.set_beatgrid_anchor_ms(&track_id, Some(20)).unwrap();
        let manual = catalog
            .add_phrase_section(&track_id, PhraseSectionKind::Intro, 0, 2_000)
            .unwrap();
        let cue = catalog
            .add_preparation_cue_point(&track_id, "Intro", 1_000)
            .unwrap();
        let loop_region = catalog
            .add_preparation_loop_region(&track_id, "Loop", 2_000, 4_000)
            .unwrap();
        let grid = catalog
            .analyze_beatgrid(&track_id, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        let key = catalog
            .analyze_key(&track_id, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        let local_collection = catalog
            .create_collection("Preserved crate", "crate")
            .unwrap();
        catalog
            .add_track_to_collection(&local_collection.id, &track_id)
            .unwrap();

        let export = fixture.path().join("rekordbox.xml");
        fs::write(&export, r#"<DJ_PLAYLISTS><COLLECTION><TRACK TrackID="1" Name="Source" Artist="Artist" TotalTime="40"/></COLLECTION><PLAYLISTS><NODE Type="0" Name="ROOT"><NODE Type="1" Name="Preserved set"><TRACK Key="1"/></NODE></NODE></PLAYLISTS></DJ_PLAYLISTS>"#).unwrap();
        catalog.import_rekordbox(&export).unwrap();
        let bridge_before = catalog.bridge_playlists().unwrap();
        assert_eq!(bridge_before.len(), 1);
        drop(catalog);

        let database = Connection::open(data.join("music-library.sqlite3")).unwrap();
        database
            .execute_batch(
                "DROP TABLE automatic_marker_suggestions;
             DROP TABLE track_marker_analyses;
             DROP TABLE automatic_phrase_proposals;
             DROP TABLE track_phrase_analyses;
             PRAGMA user_version = 12;",
            )
            .unwrap();
        drop(database);

        let migrated = LibraryCatalog::open(&data).unwrap();
        let schema_version: i64 = migrated
            .connection()
            .unwrap()
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(schema_version, i64::from(SCHEMA_VERSION));
        assert_eq!(migrated.playback_bpm(&track_id).unwrap(), Some(123.0));
        assert_eq!(migrated.beatgrid_anchor_ms(&track_id).unwrap(), Some(20));
        assert_eq!(
            migrated
                .beatgrid_analysis(&track_id)
                .unwrap()
                .unwrap()
                .estimate,
            grid.estimate
        );
        assert_eq!(
            migrated
                .key_preparation(&track_id)
                .unwrap()
                .analysis
                .unwrap()
                .estimate,
            Some(key)
        );
        assert_eq!(migrated.phrase_sections(&track_id).unwrap(), vec![manual]);
        assert_eq!(
            migrated.preparation_cue_points(&track_id).unwrap(),
            vec![cue]
        );
        assert_eq!(
            migrated.preparation_loop_regions(&track_id).unwrap(),
            vec![loop_region]
        );
        assert_eq!(
            migrated
                .list_collections()
                .unwrap()
                .iter()
                .find(|entry| entry.id == local_collection.id)
                .unwrap()
                .item_count,
            1
        );
        let bridge_after = migrated.bridge_playlists().unwrap();
        assert_eq!(bridge_after.len(), bridge_before.len());
        assert_eq!(bridge_after[0].id, bridge_before[0].id);
        assert_eq!(bridge_after[0].name, bridge_before[0].name);
        assert_eq!(bridge_after[0].item_count, bridge_before[0].item_count);
    }

    #[test]
    fn schema_v13_to_v14_preserves_phrase_proposals_and_manual_markers() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        let wav = root.join("Schema source.wav");
        write_click_wav(&wav, 120.0, 40);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track_id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        let phrase = catalog
            .add_phrase_section(&track_id, PhraseSectionKind::Intro, 0, 4_000)
            .unwrap();
        let cue = catalog
            .add_preparation_cue_point(&track_id, "Saved cue", 5_000)
            .unwrap();
        let loop_region = catalog
            .add_preparation_loop_region(&track_id, "Saved loop", 8_000, 12_000)
            .unwrap();
        let connection = catalog.connection().unwrap();
        let source_sha256 = track_id.strip_prefix("sha256:").unwrap();
        connection
            .execute(
                "INSERT INTO track_phrase_analyses(
                    track_id, source_sha256, algorithm_version, coverage_ms, analyzed_at
                 ) VALUES (?1, ?2, ?3, 40_000, ?4)",
                params![
                    track_id,
                    source_sha256,
                    phrase_analysis::VERSION,
                    unix_time_millis()
                ],
            )
            .unwrap();
        let phrase_analysis_id = connection.last_insert_rowid();
        let evidence = PhraseBoundaryEvidence {
            heuristic_score: 0.5,
            energy_change: 0.4,
            spectral_change: 0.4,
            transient_change: 0.4,
            flux_change: 0.4,
            alignment: PhraseAlignment::ElapsedTime,
        };
        let evidence_json = serde_json::to_string(&(evidence, evidence)).unwrap();
        connection
            .execute(
                "INSERT INTO automatic_phrase_proposals(
                    analysis_id, suggested_start_ms, suggested_end_ms, suggested_kind,
                    start_ms, end_ms, kind, heuristic_score, confidence, evidence_json,
                    explanation, review_status, review_message, accepted_section_id, modified_at
                 ) VALUES (?1, 5_000, 10_000, 'build', 5_000, 10_000, 'build', 0.5,
                           'moderate', ?2, 'Preserve this reviewed proposal.', 'conflict',
                           'Existing overlap note', NULL, ?3)",
                params![phrase_analysis_id, evidence_json, unix_time_millis()],
            )
            .unwrap();
        drop(connection);
        drop(catalog);

        let database = Connection::open(data.join("music-library.sqlite3")).unwrap();
        database
            .execute_batch(
                "DROP TABLE automatic_marker_suggestions;
                 DROP TABLE track_marker_analyses;
                 PRAGMA user_version = 13;",
            )
            .unwrap();
        drop(database);

        let migrated = LibraryCatalog::open(&data).unwrap();
        let schema_version: i64 = migrated
            .connection()
            .unwrap()
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(schema_version, 14);
        assert_eq!(migrated.phrase_sections(&track_id).unwrap(), vec![phrase]);
        assert_eq!(
            migrated.preparation_cue_points(&track_id).unwrap(),
            vec![cue]
        );
        assert_eq!(
            migrated.preparation_loop_regions(&track_id).unwrap(),
            vec![loop_region]
        );
        let proposal = migrated
            .phrase_preparation(&track_id)
            .unwrap()
            .analysis
            .unwrap()
            .proposals
            .remove(0);
        assert_eq!(proposal.status, PhraseProposalStatus::Conflict);
        assert_eq!(
            proposal.review_message.as_deref(),
            Some("Existing overlap note")
        );
    }

    #[test]
    fn automatic_marker_suggestions_persist_edits_acceptance_conflicts_and_rejection() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_click_wav(&root.join("Marker review.wav"), 120.0, 40);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track_id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;

        let mut terminal_state = String::new();
        let generated = catalog
            .analyze_markers(&track_id, &AtomicBool::new(false), |progress| {
                terminal_state = progress.state;
            })
            .unwrap()
            .unwrap();
        assert_eq!(terminal_state, "complete");
        assert_eq!(generated.algorithm_version, marker_analysis::VERSION);
        assert_eq!(generated.coverage_ms, 40_000);
        assert!(!generated.stale);
        let detected_loop = generated
            .suggestions
            .iter()
            .find(|suggestion| suggestion.suggestion_type == MarkerSuggestionType::Loop)
            .expect("repeated click-pattern audio should produce a reviewable loop candidate")
            .clone();
        let edited_detected = catalog
            .edit_marker_suggestion(
                &track_id,
                detected_loop.id,
                "Reviewed repeated region",
                None,
                detected_loop.start_ms,
                detected_loop.end_ms,
            )
            .unwrap();
        assert_eq!(edited_detected.status, MarkerSuggestionStatus::Proposed);
        let rejected_detected = catalog
            .reject_marker_suggestion(&track_id, detected_loop.id)
            .unwrap();
        let refreshed = catalog
            .analyze_markers(&track_id, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        let retained_manual_cue = catalog
            .add_preparation_cue_point(&track_id, "Manual stays", 36_000)
            .unwrap();
        let retained_manual_loop = catalog
            .add_preparation_loop_region(&track_id, "Manual loop stays", 26_000, 30_000)
            .unwrap();
        let carried_review = refreshed
            .suggestions
            .iter()
            .find(|suggestion| suggestion.candidate_key == rejected_detected.candidate_key)
            .expect("same-content candidate should retain its review identity");
        assert_eq!(carried_review.status, MarkerSuggestionStatus::Rejected);
        assert_eq!(carried_review.name, "Reviewed repeated region");
        assert_eq!(carried_review.start_ms, edited_detected.start_ms);
        assert_eq!(carried_review.end_ms, edited_detected.end_ms);

        let connection = catalog.connection().unwrap();
        let cue_id = insert_marker_review_fixture(
            &connection,
            refreshed.id,
            "fixture-cue-edit",
            "cue",
            Some(8_000),
            None,
            None,
        );
        let loop_id = insert_marker_review_fixture(
            &connection,
            refreshed.id,
            "fixture-loop",
            "loop",
            None,
            Some(14_000),
            Some(18_000),
        );
        let conflict_id = insert_marker_review_fixture(
            &connection,
            refreshed.id,
            "fixture-cue-conflict",
            "cue",
            Some(22_000),
            None,
            None,
        );
        let rejected_id = insert_marker_review_fixture(
            &connection,
            refreshed.id,
            "fixture-cue-reject",
            "cue",
            Some(25_000),
            None,
            None,
        );
        drop(connection);

        let edited = catalog
            .edit_marker_suggestion(&track_id, cue_id, "Drop entry", Some(9_000), None, None)
            .unwrap();
        assert_eq!(edited.name, "Drop entry");
        assert_eq!(edited.position_ms, Some(9_000));
        assert_eq!(edited.status, MarkerSuggestionStatus::Proposed);
        let accepted_cue = catalog.accept_marker_suggestion(&track_id, cue_id).unwrap();
        let cue_point = accepted_cue.cue_point.unwrap();
        assert_eq!(cue_point.name, "Drop entry");
        assert_eq!(cue_point.position_ms, 9_000);
        assert_eq!(
            accepted_cue.suggestion.status,
            MarkerSuggestionStatus::Accepted
        );
        assert_eq!(
            catalog
                .accept_marker_suggestion(&track_id, cue_id)
                .unwrap()
                .cue_point
                .unwrap()
                .id,
            cue_point.id
        );

        let accepted_loop = catalog
            .accept_marker_suggestion(&track_id, loop_id)
            .unwrap();
        let loop_region = accepted_loop.loop_region.unwrap();
        assert_eq!((loop_region.start_ms, loop_region.end_ms), (14_000, 18_000));
        assert_eq!(
            accepted_loop.suggestion.status,
            MarkerSuggestionStatus::Accepted
        );

        let conflicting_manual = catalog
            .add_preparation_cue_point(&track_id, "Existing", 22_000)
            .unwrap();
        assert!(catalog
            .accept_marker_suggestion(&track_id, conflict_id)
            .unwrap_err()
            .contains("already exists"));
        let conflict = catalog
            .marker_preparation(&track_id)
            .unwrap()
            .analysis
            .unwrap()
            .suggestions
            .into_iter()
            .find(|entry| entry.id == conflict_id)
            .unwrap();
        assert_eq!(conflict.status, MarkerSuggestionStatus::Conflict);
        assert!(conflict.review_message.unwrap().contains("already exists"));
        catalog
            .remove_preparation_cue_point(&track_id, conflicting_manual.id)
            .unwrap();
        let accepted_conflict = catalog
            .accept_marker_suggestion(&track_id, conflict_id)
            .unwrap();
        assert_eq!(
            accepted_conflict.suggestion.status,
            MarkerSuggestionStatus::Accepted
        );

        assert_eq!(
            catalog
                .reject_marker_suggestion(&track_id, rejected_id)
                .unwrap()
                .status,
            MarkerSuggestionStatus::Rejected
        );
        assert!(catalog
            .preparation_cue_points(&track_id)
            .unwrap()
            .contains(&retained_manual_cue));
        assert!(catalog
            .preparation_loop_regions(&track_id)
            .unwrap()
            .contains(&retained_manual_loop));
        drop(catalog);
        let reopened = LibraryCatalog::open(&data).unwrap();
        let restored = reopened
            .marker_preparation(&track_id)
            .unwrap()
            .analysis
            .unwrap();
        assert!(!restored.stale);
        assert_eq!(
            restored
                .suggestions
                .iter()
                .find(|entry| entry.id == cue_id)
                .unwrap()
                .status,
            MarkerSuggestionStatus::Accepted
        );
        assert_eq!(
            restored
                .suggestions
                .iter()
                .find(|entry| entry.id == loop_id)
                .unwrap()
                .status,
            MarkerSuggestionStatus::Accepted
        );
        assert_eq!(
            restored
                .suggestions
                .iter()
                .find(|entry| entry.id == rejected_id)
                .unwrap()
                .status,
            MarkerSuggestionStatus::Rejected
        );
        assert_eq!(
            reopened.preparation_cue_points(&track_id).unwrap(),
            vec![
                cue_point.clone(),
                accepted_conflict.cue_point.clone().unwrap(),
                retained_manual_cue.clone()
            ]
        );
        assert_eq!(
            reopened.preparation_loop_regions(&track_id).unwrap(),
            vec![loop_region.clone(), retained_manual_loop.clone()]
        );

        reopened
            .remove_preparation_cue_point(&track_id, cue_point.id)
            .unwrap();
        reopened
            .remove_preparation_loop_region(&track_id, loop_region.id)
            .unwrap();
        let after_marker_removal = reopened
            .marker_preparation(&track_id)
            .unwrap()
            .analysis
            .unwrap();
        for removed_suggestion in [cue_id, loop_id] {
            let suggestion = after_marker_removal
                .suggestions
                .iter()
                .find(|entry| entry.id == removed_suggestion)
                .unwrap();
            assert_eq!(suggestion.status, MarkerSuggestionStatus::Conflict);
            assert_eq!(suggestion.accepted_marker_id, None);
            assert!(suggestion
                .review_message
                .as_deref()
                .unwrap()
                .contains("was removed"));
        }
        assert_eq!(
            reopened.preparation_cue_points(&track_id).unwrap(),
            vec![accepted_conflict.cue_point.unwrap(), retained_manual_cue]
        );
        assert_eq!(
            reopened.preparation_loop_regions(&track_id).unwrap(),
            vec![retained_manual_loop]
        );

        let connection = reopened.connection().unwrap();
        connection
            .execute(
                "UPDATE track_marker_analyses SET algorithm_version = 'prior-algorithm'
                 WHERE track_id = ?1",
                [&track_id],
            )
            .unwrap();
        drop(connection);
        assert!(
            reopened
                .marker_preparation(&track_id)
                .unwrap()
                .analysis
                .unwrap()
                .stale
        );
        let changed_algorithm = reopened
            .analyze_markers(&track_id, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        let reset_review = changed_algorithm
            .suggestions
            .iter()
            .find(|entry| entry.candidate_key == rejected_detected.candidate_key)
            .unwrap();
        assert_eq!(reset_review.status, MarkerSuggestionStatus::Proposed);
        assert_eq!(reset_review.name, detected_loop.suggested_name);
    }

    #[test]
    fn cancelled_or_changed_marker_analysis_does_not_persist_partial_suggestions() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        let wav = root.join("Marker source.wav");
        write_click_wav(&wav, 120.0, 40);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track_id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        let mut cancelled_state = String::new();
        assert!(catalog
            .analyze_markers(&track_id, &AtomicBool::new(true), |progress| {
                cancelled_state = progress.state;
            })
            .unwrap()
            .is_none());
        assert_eq!(cancelled_state, "cancelled");
        assert!(catalog
            .marker_preparation(&track_id)
            .unwrap()
            .analysis
            .is_none());

        catalog
            .analyze_markers(&track_id, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        write_pcm_wav(&wav, 2_000);
        assert!(catalog
            .analyze_markers(&track_id, &AtomicBool::new(false), |_| {})
            .unwrap_err()
            .contains("file changed since import"));
        assert!(
            catalog
                .marker_preparation(&track_id)
                .unwrap()
                .analysis
                .unwrap()
                .stale
        );
    }

    #[test]
    fn schema_v11_to_v12_preserves_existing_track_preparation() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_click_wav(&root.join("Tempo.wav"), 120.0, 16);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        catalog.set_bpm_correction(&id, Some(123.0)).unwrap();
        catalog.set_beatgrid_anchor_ms(&id, Some(20)).unwrap();
        let phrase = catalog
            .add_phrase_section(&id, PhraseSectionKind::Intro, 0, 2000)
            .unwrap();
        let cue = catalog
            .add_preparation_cue_point(&id, "Intro", 1000)
            .unwrap();
        let region = catalog
            .add_preparation_loop_region(&id, "Loop", 2000, 4000)
            .unwrap();
        drop(catalog);
        let database = Connection::open(data.join("music-library.sqlite3")).unwrap();
        database.execute_batch(
            "DROP TABLE IF EXISTS automatic_marker_suggestions; DROP TABLE IF EXISTS track_marker_analyses; DROP TABLE IF EXISTS automatic_phrase_proposals; DROP TABLE IF EXISTS track_phrase_analyses;
             DROP TABLE track_key_corrections; DROP TABLE track_key_analyses; PRAGMA user_version = 11;"
        ).unwrap();
        drop(database);
        let migrated = LibraryCatalog::open(&data).unwrap();
        assert_eq!(migrated.playback_bpm(&id).unwrap(), Some(123.0));
        assert_eq!(migrated.beatgrid_anchor_ms(&id).unwrap(), Some(20));
        assert_eq!(migrated.phrase_sections(&id).unwrap(), vec![phrase]);
        assert_eq!(migrated.preparation_cue_points(&id).unwrap(), vec![cue]);
        assert_eq!(
            migrated.preparation_loop_regions(&id).unwrap(),
            vec![region]
        );
        assert!(migrated.key_preparation(&id).unwrap().analysis.is_none());
    }

    #[test]
    fn mp3_preparation_is_persisted_for_each_encoding() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        for name in ["synthetic-cbr.mp3", "synthetic-vbr.mp3"] {
            fs::copy(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("tests/fixtures")
                    .join(name),
                root.join(name),
            )
            .unwrap();
        }
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let tracks = catalog.list_tracks(&query_all()).unwrap().items;
        assert_eq!(tracks.len(), 2);
        for track in &tracks {
            assert!(track.load_supported);
            assert!(catalog
                .analyze_bpm(&track.id, &AtomicBool::new(false), |_| {})
                .unwrap()
                .is_some());
            assert!(catalog
                .analyze_beatgrid(&track.id, &AtomicBool::new(false), |_| {})
                .unwrap()
                .is_some());
            assert!(catalog
                .analyze_key(&track.id, &AtomicBool::new(false), |_| {})
                .unwrap()
                .is_some());
            assert!(catalog
                .analyze_phrases(&track.id, &AtomicBool::new(false), |_| {})
                .unwrap()
                .is_some());
            assert!(catalog
                .analyze_markers(&track.id, &AtomicBool::new(false), |_| {})
                .unwrap()
                .is_some());
        }
        drop(catalog);
        let reopened = LibraryCatalog::open(&data).unwrap();
        for track in tracks {
            let peaks = reopened.waveform_peaks(&track.id).unwrap().unwrap();
            assert!(peaks.iter().any(|peak| *peak > 0.01));
            assert!(reopened.beatgrid_analysis(&track.id).unwrap().is_some());
            assert!(reopened
                .key_preparation(&track.id)
                .unwrap()
                .analysis
                .is_some());
            assert!(reopened
                .phrase_preparation(&track.id)
                .unwrap()
                .analysis
                .is_some());
            assert!(reopened
                .marker_preparation(&track.id)
                .unwrap()
                .analysis
                .is_some());
        }
    }

    #[test]
    fn bridge_preview_does_not_import_until_confirmed() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let export = fixture.path().join("set.csv");
        fs::write(
            &export,
            "playlist_name,title,artist\nSet,One,Artist\nSet,Two,Artist\n",
        )
        .unwrap();
        let prepared = catalog.prepare_bridge_import(&export, "tidal").unwrap();
        let preview = catalog.bridge_import_preview(&prepared).unwrap();
        assert_eq!(
            (
                preview.playlists,
                preview.entries,
                preview.existing_playlists
            ),
            (1, 2, 0)
        );
        assert!(catalog.bridge_playlists().unwrap().is_empty());
        catalog.commit_bridge_import(prepared).unwrap();
        let refreshed = catalog.prepare_bridge_import(&export, "tidal").unwrap();
        assert_eq!(
            catalog
                .bridge_import_preview(&refreshed)
                .unwrap()
                .existing_playlists,
            1
        );
        let playlist = catalog.bridge_playlists().unwrap().remove(0);
        let items = catalog.bridge_playlist(&playlist.id, 0, 100).unwrap().items;
        assert_eq!(
            items
                .iter()
                .map(|item| item.title.as_str())
                .collect::<Vec<_>>(),
            ["One", "Two"]
        );
    }

    #[test]
    fn soundiiz_playlist_preview_keeps_repeats_and_writes_only_after_commit() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let export = fixture.path().join("mix.json");
        fs::write(&export, r#"[{"platform":"tidal","type":"track","id":"x","title":"One","artist":"A"},{"platform":"tidal","type":"track","id":"x","title":"One","artist":"A"}]"#).unwrap();
        let prepared = catalog
            .prepare_bridge_import(&export, "soundiiz tidal")
            .unwrap();
        let preview = catalog.bridge_review_page(&prepared, 0, 50).unwrap();
        assert_eq!(preview.total, 2);
        assert!(preview.items[1].duplicate);
        assert!(catalog.bridge_playlists().unwrap().is_empty());
        let summary = catalog.commit_bridge_import(prepared).unwrap();
        assert_eq!(summary.entries, 2);
        assert_eq!(catalog.bridge_playlists().unwrap().len(), 1);
    }

    #[test]
    fn soundiiz_collection_preview_writes_only_after_confirmation() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let export = fixture.path().join("liked.json");
        fs::write(&export, r#"[{"platform":"tidal","type":"track","id":"x","title":"One","artist":"A"},{"platform":"tidal","type":"track","id":"x","title":"One","artist":"A"}]"#).unwrap();
        let prepared = catalog
            .prepare_soundiiz_collection(&export, "tracks")
            .unwrap();
        assert!(prepared.preview(0, 50).rows[1].duplicate);
        assert!(catalog.bridge_source_collections().unwrap().is_empty());
        assert_eq!(catalog.commit_soundiiz_collection(prepared).unwrap().1, 2);
        assert_eq!(catalog.bridge_source_collections().unwrap().len(), 1);
    }

    #[test]
    fn bridge_import_rejects_a_source_changed_after_preview() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let export = fixture.path().join("set.csv");
        fs::write(&export, "playlist_name,title,artist\nSet,One,Artist\n").unwrap();
        let prepared = catalog.prepare_bridge_import(&export, "tidal").unwrap();
        fs::write(&export, "playlist_name,title,artist\nSet,Changed,Artist\n").unwrap();
        assert!(catalog.commit_bridge_import(prepared).is_err());
        assert!(catalog.bridge_playlists().unwrap().is_empty());
    }

    #[test]
    fn soundiiz_import_rejects_a_source_changed_after_preview() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let export = fixture.path().join("liked.json");
        fs::write(
            &export,
            r#"[{"platform":"tidal","type":"track","id":"x","title":"One"}]"#,
        )
        .unwrap();
        let prepared = catalog
            .prepare_soundiiz_collection(&export, "tracks")
            .unwrap();
        fs::write(
            &export,
            r#"[{"platform":"tidal","type":"track","id":"y","title":"Two"}]"#,
        )
        .unwrap();
        assert!(catalog.commit_soundiiz_collection(prepared).is_err());
        assert!(catalog.bridge_source_collections().unwrap().is_empty());
    }

    #[test]
    fn offline_opensubsonic_import_rejects_a_source_changed_after_preview() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let export = fixture.path().join("playlist.json");
        fs::write(&export, r#"{"subsonic-response":{"status":"ok","playlist":{"id":"p","name":"Set","songCount":0,"entry":[]}}}"#).unwrap();
        let prepared = prepare_offline_opensubsonic(&export).unwrap();
        fs::write(&export, r#"{"subsonic-response":{"status":"ok","playlist":{"id":"p","name":"Changed","songCount":0,"entry":[]}}}"#).unwrap();
        assert!(catalog.commit_offline_opensubsonic(prepared, None).is_err());
        assert!(catalog.offline_opensubsonic_libraries().unwrap().is_empty());
    }

    #[test]
    fn offline_opensubsonic_preview_writes_only_after_commit() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let export = fixture.path().join("playlist.json");
        fs::write(&export, r#"{"subsonic-response":{"status":"ok","playlist":{"id":"p1","name":"Road set","songCount":1,"entry":[{"id":"s1","title":"One","artist":"A"}]}}}"#).unwrap();
        let prepared = prepare_offline_opensubsonic(&export).unwrap();
        let preview = prepared.preview(0, 50);
        assert_eq!(preview.total, 1);
        assert!(catalog.offline_opensubsonic_libraries().unwrap().is_empty());
        catalog.commit_offline_opensubsonic(prepared, None).unwrap();
        assert_eq!(catalog.offline_opensubsonic_libraries().unwrap().len(), 1);
        assert_eq!(
            catalog
                .offline_opensubsonic_playlists(
                    &catalog.offline_opensubsonic_libraries().unwrap()[0].id,
                    0,
                    10
                )
                .unwrap()
                .total,
            1
        );
    }

    #[test]
    fn confident_analysis_is_available_to_the_existing_deck_bpm_control() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_click_wav(&root.join("Slow pulse.wav"), 60.0, 16);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track = catalog.list_tracks(&query_all()).unwrap().items.remove(0);
        let result = catalog
            .analyze_bpm(&track.id, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        assert_eq!(result.status, "estimated");
        assert_eq!(
            catalog.playback_bpm(&track.id).unwrap(),
            result.candidate_bpm
        );
    }

    #[test]
    fn cancelled_and_changed_source_analysis_never_persist_a_false_result() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        let wav = root.join("Tempo test.wav");
        write_click_wav(&wav, 120.0, 16);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track = catalog.list_tracks(&query_all()).unwrap().items.remove(0);

        let cancelled = AtomicBool::new(true);
        let mut final_state = String::new();
        assert!(catalog
            .analyze_bpm(&track.id, &cancelled, |progress| {
                final_state = progress.state;
            })
            .unwrap()
            .is_none());
        assert_eq!(final_state, "cancelled");
        assert!(catalog.list_tracks(&query_all()).unwrap().items[0]
            .bpm_analysis_status
            .is_none());
        assert_eq!(catalog.waveform_peaks(&track.id).unwrap(), None);

        write_pcm_wav(&wav, 2_000);
        assert!(catalog
            .analyze_bpm(&track.id, &AtomicBool::new(false), |_| {})
            .unwrap_err()
            .contains("changed after it was added"));
        assert!(catalog.list_tracks(&query_all()).unwrap().items[0]
            .bpm_analysis_status
            .is_none());
        assert_eq!(catalog.waveform_peaks(&track.id).unwrap(), None);
    }

    #[test]
    fn bpm_correction_enforces_manual_range_and_requires_a_catalog_track() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("Track.wav"), 2_000);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track = catalog.list_tracks(&query_all()).unwrap().items.remove(0);

        catalog.set_bpm_correction(&track.id, Some(30.0)).unwrap();
        catalog.set_bpm_correction(&track.id, Some(300.0)).unwrap();
        assert!(catalog.set_bpm_correction(&track.id, Some(29.9)).is_err());
        assert!(catalog.set_bpm_correction(&track.id, Some(300.1)).is_err());
        assert!(catalog
            .set_bpm_correction(&track.id, Some(f64::NAN))
            .is_err());
        assert!(catalog.set_bpm_correction("missing", Some(120.0)).is_err());
    }

    #[test]
    fn manual_beatgrid_anchor_is_bounded_persistent_and_clearable() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("Track.wav"), 2_000);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track = catalog.list_tracks(&query_all()).unwrap().items.remove(0);

        catalog.set_beatgrid_anchor_ms(&track.id, Some(0)).unwrap();
        assert_eq!(catalog.beatgrid_anchor_ms(&track.id).unwrap(), Some(0));
        catalog.set_beatgrid_anchor_ms(&track.id, Some(99)).unwrap();
        assert_eq!(catalog.beatgrid_anchor_ms(&track.id).unwrap(), Some(99));
        assert!(catalog
            .set_beatgrid_anchor_ms(&track.id, Some(100))
            .unwrap_err()
            .contains("before the end"));
        assert!(catalog
            .set_beatgrid_anchor_ms("missing", Some(1))
            .unwrap_err()
            .contains("no longer in the library"));

        drop(catalog);
        let reopened = LibraryCatalog::open(&data).unwrap();
        assert_eq!(reopened.beatgrid_anchor_ms(&track.id).unwrap(), Some(99));
        reopened.set_beatgrid_anchor_ms(&track.id, None).unwrap();
        assert_eq!(reopened.beatgrid_anchor_ms(&track.id).unwrap(), None);
    }

    #[test]
    fn manual_phrase_sections_are_bounded_ordered_persistent_and_track_scoped() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("A.wav"), 2_000);
        write_pcm_wav(&root.join("B.wav"), 1_000);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let tracks = catalog.list_tracks(&query_all()).unwrap().items;
        let track_a = tracks.iter().find(|track| track.title == "A").unwrap();
        let track_b = tracks.iter().find(|track| track.title == "B").unwrap();

        let intro = catalog
            .add_phrase_section(&track_a.id, PhraseSectionKind::Intro, 0, 30)
            .unwrap();
        let build = catalog
            .add_phrase_section(&track_a.id, PhraseSectionKind::Build, 30, 60)
            .unwrap();
        let outro = catalog
            .add_phrase_section(&track_a.id, PhraseSectionKind::Outro, 60, 100)
            .unwrap();
        let other_track = catalog
            .add_phrase_section(&track_b.id, PhraseSectionKind::Groove, 0, 100)
            .unwrap();

        assert_eq!(
            catalog.phrase_sections(&track_a.id).unwrap(),
            vec![intro.clone(), build.clone(), outro]
        );
        assert_eq!(
            catalog.phrase_sections(&track_b.id).unwrap(),
            vec![other_track.clone()]
        );
        assert!(catalog
            .add_phrase_section(&track_a.id, PhraseSectionKind::Drop, 25, 40)
            .unwrap_err()
            .contains("cannot overlap"));
        assert!(catalog
            .add_phrase_section(&track_a.id, PhraseSectionKind::Drop, 100, 100)
            .unwrap_err()
            .contains("after its start"));
        assert!(catalog
            .add_phrase_section(&track_a.id, PhraseSectionKind::Drop, 90, 101)
            .unwrap_err()
            .contains("end of the track"));
        assert!(catalog
            .remove_phrase_section(&track_b.id, intro.id)
            .unwrap_err()
            .contains("no longer exists"));

        drop(catalog);
        let reopened = LibraryCatalog::open(&data).unwrap();
        assert_eq!(reopened.phrase_sections(&track_a.id).unwrap().len(), 3);
        reopened
            .remove_phrase_section(&track_a.id, build.id)
            .unwrap();
        assert_eq!(reopened.phrase_sections(&track_a.id).unwrap().len(), 2);
        assert!(reopened
            .phrase_sections("missing")
            .unwrap_err()
            .contains("no longer"));
    }

    #[test]
    fn manual_phrase_section_limit_is_enforced_without_partial_insert() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("Track.wav"), 2_000);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track = catalog.list_tracks(&query_all()).unwrap().items.remove(0);
        catalog
            .connection()
            .unwrap()
            .execute(
                "UPDATE tracks SET duration_seconds = 1.0 WHERE id = ?1",
                [&track.id],
            )
            .unwrap();

        for index in 0..MAX_PHRASE_SECTIONS_PER_TRACK {
            let start_ms = u64::from(index) * 10;
            catalog
                .add_phrase_section(&track.id, PhraseSectionKind::Groove, start_ms, start_ms + 5)
                .unwrap();
        }
        assert!(catalog
            .add_phrase_section(&track.id, PhraseSectionKind::Outro, 640, 645)
            .unwrap_err()
            .contains("at most 64"));
        assert_eq!(
            catalog.phrase_sections(&track.id).unwrap().len(),
            MAX_PHRASE_SECTIONS_PER_TRACK as usize
        );
    }

    #[test]
    fn manual_preparation_markers_are_track_scoped_and_persistent() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("A.wav"), 2_000);
        write_pcm_wav(&root.join("B.wav"), 1_000);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let tracks = catalog.list_tracks(&query_all()).unwrap().items;
        let track_a = tracks.iter().find(|track| track.title == "A").unwrap();
        let track_b = tracks.iter().find(|track| track.title == "B").unwrap();
        for track in [track_a, track_b] {
            catalog
                .connection()
                .unwrap()
                .execute(
                    "UPDATE tracks SET duration_seconds = 10.0 WHERE id = ?1",
                    [&track.id],
                )
                .unwrap();
        }

        let intro = catalog
            .add_preparation_cue_point(&track_a.id, "Intro", 0)
            .unwrap();
        let drop_cue = catalog
            .add_preparation_cue_point(&track_a.id, "Drop", 5_000)
            .unwrap();
        let other_cue = catalog
            .add_preparation_cue_point(&track_b.id, "Intro", 0)
            .unwrap();
        assert_eq!(
            catalog.preparation_cue_points(&track_a.id).unwrap(),
            vec![intro.clone(), drop_cue.clone()]
        );
        assert_eq!(
            catalog.preparation_cue_points(&track_b.id).unwrap(),
            vec![other_cue]
        );
        assert!(catalog
            .add_preparation_cue_point(&track_a.id, "Break", 5_000)
            .unwrap_err()
            .contains("already exists"));
        assert!(catalog
            .add_preparation_cue_point(&track_a.id, "", 2_000)
            .unwrap_err()
            .contains("Enter a name"));
        assert!(catalog
            .add_preparation_cue_point(&track_a.id, "Beyond", 10_001)
            .unwrap_err()
            .contains("track duration"));
        assert!(catalog
            .remove_preparation_cue_point(&track_b.id, intro.id)
            .unwrap_err()
            .contains("no longer exists"));

        let loop_region = catalog
            .add_preparation_loop_region(&track_a.id, "Break loop", 2_000, 4_000)
            .unwrap();
        let end_loop = catalog
            .add_preparation_loop_region(&track_a.id, "Outro loop", 8_000, 10_000)
            .unwrap();
        let other_loop = catalog
            .add_preparation_loop_region(&track_b.id, "Break loop", 0, 1_000)
            .unwrap();
        assert_eq!(
            catalog.preparation_loop_regions(&track_a.id).unwrap(),
            vec![loop_region.clone(), end_loop.clone()]
        );
        assert_eq!(
            catalog.preparation_loop_regions(&track_b.id).unwrap(),
            vec![other_loop]
        );
        assert!(catalog
            .add_preparation_loop_region(&track_a.id, "Reverse", 4_000, 4_000)
            .unwrap_err()
            .contains("later than"));
        assert!(catalog
            .add_preparation_loop_region(&track_a.id, "Too long", 8_000, 10_001)
            .unwrap_err()
            .contains("track duration"));
        assert!(catalog
            .add_preparation_loop_region(&track_a.id, "Other name", 2_000, 4_000)
            .unwrap_err()
            .contains("exact range"));
        assert!(catalog
            .remove_preparation_loop_region(&track_b.id, loop_region.id)
            .unwrap_err()
            .contains("no longer exists"));

        drop(catalog);
        let reopened = LibraryCatalog::open(&data).unwrap();
        assert_eq!(
            reopened.preparation_cue_points(&track_a.id).unwrap(),
            vec![intro.clone(), drop_cue]
        );
        assert_eq!(
            reopened.preparation_loop_regions(&track_a.id).unwrap(),
            vec![loop_region.clone(), end_loop.clone()]
        );
        reopened
            .remove_preparation_cue_point(&track_a.id, intro.id)
            .unwrap();
        reopened
            .remove_preparation_loop_region(&track_a.id, loop_region.id)
            .unwrap();
        assert_eq!(
            reopened.preparation_cue_points(&track_a.id).unwrap().len(),
            1
        );
        assert_eq!(
            reopened.preparation_loop_regions(&track_a.id).unwrap(),
            vec![end_loop]
        );
        assert!(reopened
            .preparation_cue_points("missing")
            .unwrap_err()
            .contains("no longer in the library"));
    }

    #[test]
    fn saved_preparation_markers_remain_readable_without_duration() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("Track.wav"), 2_000);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track = catalog.list_tracks(&query_all()).unwrap().items.remove(0);
        catalog
            .connection()
            .unwrap()
            .execute(
                "UPDATE tracks SET duration_seconds = NULL WHERE id = ?1",
                [&track.id],
            )
            .unwrap();
        catalog
            .connection()
            .unwrap()
            .execute(
                "INSERT INTO track_preparation_cue_points(track_id, name, position_ms)
                 VALUES (?1, 'Stored cue', 5000)",
                [&track.id],
            )
            .unwrap();
        catalog
            .connection()
            .unwrap()
            .execute(
                "INSERT INTO track_preparation_loop_regions(track_id, name, start_ms, end_ms)
                 VALUES (?1, 'Stored loop', 2000, 4000)",
                [&track.id],
            )
            .unwrap();

        assert_eq!(
            catalog.preparation_cue_points(&track.id).unwrap()[0].position_ms,
            5_000
        );
        assert_eq!(
            catalog.preparation_loop_regions(&track.id).unwrap()[0].end_ms,
            4_000
        );
        assert!(catalog
            .add_preparation_cue_point(&track.id, "New cue", 1_000)
            .unwrap_err()
            .contains("known duration"));
        assert!(catalog
            .add_preparation_loop_region(&track.id, "New loop", 1_000, 2_000)
            .unwrap_err()
            .contains("known duration"));
    }

    #[test]
    fn manual_preparation_marker_limits_and_names_are_enforced() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("Track.wav"), 2_000);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track = catalog.list_tracks(&query_all()).unwrap().items.remove(0);
        for index in 0..MAX_PREPARATION_CUE_POINTS_PER_TRACK {
            catalog
                .add_preparation_cue_point(&track.id, &format!("Cue {index}"), u64::from(index))
                .unwrap();
        }
        assert!(catalog
            .add_preparation_cue_point(&track.id, "Ninth", 8)
            .unwrap_err()
            .contains("at most 8"));
        assert_eq!(
            catalog.preparation_cue_points(&track.id).unwrap().len(),
            MAX_PREPARATION_CUE_POINTS_PER_TRACK as usize
        );
        for index in 0..MAX_PREPARATION_LOOP_REGIONS_PER_TRACK {
            let start_ms = u64::from(index) * 10;
            catalog
                .add_preparation_loop_region(
                    &track.id,
                    &format!("Loop {index}"),
                    start_ms,
                    start_ms + 5,
                )
                .unwrap();
        }
        assert!(catalog
            .add_preparation_loop_region(&track.id, "Ninth", 80, 85)
            .unwrap_err()
            .contains("at most 8"));
        assert_eq!(
            catalog.preparation_loop_regions(&track.id).unwrap().len(),
            MAX_PREPARATION_LOOP_REGIONS_PER_TRACK as usize
        );
        assert!(catalog
            .add_preparation_cue_point(
                &track.id,
                &"界".repeat(MAX_PREPARATION_MARKER_NAME_CHARS + 1),
                9,
            )
            .unwrap_err()
            .contains("32 characters or fewer"));
        assert!(catalog
            .add_preparation_loop_region(&track.id, "Bad\nName", 200, 205)
            .unwrap_err()
            .contains("control characters"));
    }

    #[test]
    fn schema_v5_migration_adds_preparation_markers_and_preserves_existing_annotations() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("Existing.wav"), 2_000);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track_id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        catalog.set_beatgrid_anchor_ms(&track_id, Some(20)).unwrap();
        let phrase = catalog
            .add_phrase_section(&track_id, PhraseSectionKind::Intro, 0, 20)
            .unwrap();
        drop(catalog);

        let database = Connection::open(data.join("music-library.sqlite3")).unwrap();
        database
            .execute_batch(
                "DROP TABLE IF EXISTS automatic_marker_suggestions; DROP TABLE IF EXISTS track_marker_analyses; DROP TABLE IF EXISTS automatic_phrase_proposals; DROP TABLE IF EXISTS track_phrase_analyses;
                 DROP TABLE IF EXISTS track_key_corrections; DROP TABLE IF EXISTS track_key_analyses;
                 DROP TABLE IF EXISTS automatic_beatgrids;
                 DROP TABLE IF EXISTS bridge_source_members;
                 DROP TABLE IF EXISTS bridge_source_relations;
                 DROP TABLE IF EXISTS bridge_source_collections;
                 DROP TABLE IF EXISTS bridge_source_entities;
                 DROP TABLE IF EXISTS offline_subsonic_entries;
                 DROP TABLE IF EXISTS offline_subsonic_playlists;
                 DROP TABLE IF EXISTS offline_subsonic_tracks;
                 DROP TABLE IF EXISTS offline_subsonic_libraries;
                 DROP TABLE IF EXISTS bridge_online_matches;
                 DROP TABLE IF EXISTS bridge_online_search_cache;
                 DROP TABLE bridge_items;
                 DROP TABLE bridge_playlists;
                 DROP TABLE track_preparation_cue_points;
                 DROP TABLE track_preparation_loop_regions;
                 PRAGMA user_version = 5;",
            )
            .unwrap();
        drop(database);

        let migrated = LibraryCatalog::open(&data).unwrap();
        assert_eq!(migrated.beatgrid_anchor_ms(&track_id).unwrap(), Some(20));
        assert_eq!(migrated.phrase_sections(&track_id).unwrap(), vec![phrase]);
        assert!(migrated
            .preparation_cue_points(&track_id)
            .unwrap()
            .is_empty());
        assert!(migrated
            .preparation_loop_regions(&track_id)
            .unwrap()
            .is_empty());
        let connection = migrated.connection().unwrap();
        assert_eq!(
            connection
                .pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))
                .unwrap(),
            SCHEMA_VERSION
        );
    }

    #[test]
    fn schema_v6_migration_adds_bridge_tables_and_preserves_preparation_markers() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("Existing.wav"), 2_000);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track_id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        let cue = catalog
            .add_preparation_cue_point(&track_id, "Intro", 10)
            .unwrap();
        let loop_region = catalog
            .add_preparation_loop_region(&track_id, "Break", 20, 50)
            .unwrap();
        drop(catalog);

        let database = Connection::open(data.join("music-library.sqlite3")).unwrap();
        database
            .execute_batch(
                "DROP TABLE IF EXISTS automatic_marker_suggestions; DROP TABLE IF EXISTS track_marker_analyses; DROP TABLE IF EXISTS automatic_phrase_proposals; DROP TABLE IF EXISTS track_phrase_analyses;
                 DROP TABLE IF EXISTS track_key_corrections; DROP TABLE IF EXISTS track_key_analyses;
                 DROP TABLE IF EXISTS automatic_beatgrids;
                 DROP TABLE IF EXISTS bridge_source_members;
                 DROP TABLE IF EXISTS bridge_source_relations;
                 DROP TABLE IF EXISTS bridge_source_collections;
                 DROP TABLE IF EXISTS bridge_source_entities;
                 DROP TABLE IF EXISTS offline_subsonic_entries;
                 DROP TABLE IF EXISTS offline_subsonic_playlists;
                 DROP TABLE IF EXISTS offline_subsonic_tracks;
                 DROP TABLE IF EXISTS offline_subsonic_libraries;
                 DROP TABLE IF EXISTS bridge_online_matches;
                 DROP TABLE IF EXISTS bridge_online_search_cache;
                 DROP TABLE bridge_items;
                 DROP TABLE bridge_playlists;
                 PRAGMA user_version = 6;",
            )
            .unwrap();
        drop(database);

        let migrated = LibraryCatalog::open(&data).unwrap();
        assert_eq!(
            migrated.preparation_cue_points(&track_id).unwrap(),
            vec![cue]
        );
        assert_eq!(
            migrated.preparation_loop_regions(&track_id).unwrap(),
            vec![loop_region]
        );
        let connection = migrated.connection().unwrap();
        assert_eq!(
            connection
                .pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))
                .unwrap(),
            SCHEMA_VERSION
        );
        for table in ["bridge_playlists", "bridge_items"] {
            let migrated_table: String = connection
                .query_row(
                    "SELECT name FROM sqlite_master WHERE type = 'table' AND name = ?1",
                    [table],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(migrated_table, table);
        }
    }

    #[test]
    fn schema_v4_migration_adds_manual_phrase_storage_and_preserves_beatgrid() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("Existing.wav"), 2_000);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track_id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        catalog.set_beatgrid_anchor_ms(&track_id, Some(20)).unwrap();
        drop(catalog);

        let database = Connection::open(data.join("music-library.sqlite3")).unwrap();
        database
            .execute_batch(
                "DROP TABLE IF EXISTS automatic_marker_suggestions; DROP TABLE IF EXISTS track_marker_analyses; DROP TABLE IF EXISTS automatic_phrase_proposals; DROP TABLE IF EXISTS track_phrase_analyses;
                 DROP TABLE IF EXISTS track_key_corrections; DROP TABLE IF EXISTS track_key_analyses;
                 DROP TABLE IF EXISTS automatic_beatgrids;
                 DROP TABLE IF EXISTS bridge_source_members;
                 DROP TABLE IF EXISTS bridge_source_relations;
                 DROP TABLE IF EXISTS bridge_source_collections;
                 DROP TABLE IF EXISTS bridge_source_entities;
                 DROP TABLE IF EXISTS offline_subsonic_entries;
                 DROP TABLE IF EXISTS offline_subsonic_playlists;
                 DROP TABLE IF EXISTS offline_subsonic_tracks;
                 DROP TABLE IF EXISTS offline_subsonic_libraries;
                 DROP TABLE IF EXISTS bridge_online_matches;
                 DROP TABLE IF EXISTS bridge_online_search_cache;
                 DROP TABLE bridge_items;
                 DROP TABLE bridge_playlists;
                 DROP TABLE track_preparation_cue_points;
                 DROP TABLE track_preparation_loop_regions;
                 DROP TABLE track_phrase_sections;
                 PRAGMA user_version = 4;",
            )
            .unwrap();
        drop(database);

        let migrated = LibraryCatalog::open(&data).unwrap();
        assert_eq!(migrated.beatgrid_anchor_ms(&track_id).unwrap(), Some(20));
        assert!(migrated.phrase_sections(&track_id).unwrap().is_empty());
        let connection = migrated.connection().unwrap();
        assert_eq!(
            connection
                .pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))
                .unwrap(),
            SCHEMA_VERSION
        );
        let phrase_table: String = connection
            .query_row(
                "SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'track_phrase_sections'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(phrase_table, "track_phrase_sections");
    }

    #[test]
    fn schema_v1_migration_preserves_tracks_and_adds_analysis_and_waveform_tables() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("Existing.wav"), 2_000);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track_id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        drop(catalog);

        let database = Connection::open(data.join("music-library.sqlite3")).unwrap();
        database
            .execute_batch(
                "DROP TABLE IF EXISTS automatic_marker_suggestions; DROP TABLE IF EXISTS track_marker_analyses; DROP TABLE IF EXISTS automatic_phrase_proposals; DROP TABLE IF EXISTS track_phrase_analyses;
                 DROP TABLE IF EXISTS track_key_corrections; DROP TABLE IF EXISTS track_key_analyses;
                 DROP TABLE IF EXISTS automatic_beatgrids;
                 DROP TABLE IF EXISTS bridge_source_members;
                 DROP TABLE IF EXISTS bridge_source_relations;
                 DROP TABLE IF EXISTS bridge_source_collections;
                 DROP TABLE IF EXISTS bridge_source_entities;
                 DROP TABLE IF EXISTS offline_subsonic_entries;
                 DROP TABLE IF EXISTS offline_subsonic_playlists;
                 DROP TABLE IF EXISTS offline_subsonic_tracks;
                 DROP TABLE IF EXISTS offline_subsonic_libraries;
                 DROP TABLE IF EXISTS bridge_online_matches;
                 DROP TABLE IF EXISTS bridge_online_search_cache;
                 DROP TABLE bridge_items;
                 DROP TABLE bridge_playlists;
                 DROP TABLE bpm_corrections;
                 DROP TABLE bpm_analysis;
                 DROP TABLE track_waveforms;
                 DROP TABLE track_preparation_cue_points;
                 DROP TABLE track_preparation_loop_regions;
                 DROP TABLE track_phrase_sections;
                 DROP TABLE manual_beatgrids;
                 PRAGMA user_version = 1;",
            )
            .unwrap();
        drop(database);

        let migrated = LibraryCatalog::open(&data).unwrap();
        assert_eq!(
            migrated.list_tracks(&query_all()).unwrap().items[0].id,
            track_id
        );
        let connection = migrated.connection().unwrap();
        assert_eq!(
            connection
                .pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))
                .unwrap(),
            SCHEMA_VERSION
        );
        let analysis_table: String = connection
            .query_row(
                "SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'bpm_analysis'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(analysis_table, "bpm_analysis");
        let waveform_table: String = connection
            .query_row(
                "SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'track_waveforms'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(waveform_table, "track_waveforms");
        let beatgrid_table: String = connection
            .query_row(
                "SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'manual_beatgrids'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(beatgrid_table, "manual_beatgrids");
    }

    #[test]
    fn schema_v2_migration_preserves_corrections_and_adds_waveform_storage() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("Existing.wav"), 2_000);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track_id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        catalog.set_bpm_correction(&track_id, Some(118.5)).unwrap();
        drop(catalog);

        let database = Connection::open(data.join("music-library.sqlite3")).unwrap();
        database
            .execute_batch(
                "DROP TABLE IF EXISTS automatic_marker_suggestions; DROP TABLE IF EXISTS track_marker_analyses; DROP TABLE IF EXISTS automatic_phrase_proposals; DROP TABLE IF EXISTS track_phrase_analyses;
                 DROP TABLE IF EXISTS track_key_corrections; DROP TABLE IF EXISTS track_key_analyses;
                 DROP TABLE IF EXISTS automatic_beatgrids;
                 DROP TABLE IF EXISTS bridge_source_members;
                 DROP TABLE IF EXISTS bridge_source_relations;
                 DROP TABLE IF EXISTS bridge_source_collections;
                 DROP TABLE IF EXISTS bridge_source_entities;
                 DROP TABLE IF EXISTS offline_subsonic_entries;
                 DROP TABLE IF EXISTS offline_subsonic_playlists;
                 DROP TABLE IF EXISTS offline_subsonic_tracks;
                 DROP TABLE IF EXISTS offline_subsonic_libraries;
                 DROP TABLE IF EXISTS bridge_online_matches;
                 DROP TABLE IF EXISTS bridge_online_search_cache;
                 DROP TABLE bridge_items;
                 DROP TABLE bridge_playlists;
                 DROP TABLE track_phrase_sections;
                 DROP TABLE track_preparation_cue_points;
                 DROP TABLE track_preparation_loop_regions;
                 DROP TABLE manual_beatgrids;
                 DROP TABLE track_waveforms;
                 PRAGMA user_version = 2;",
            )
            .unwrap();
        drop(database);

        let migrated = LibraryCatalog::open(&data).unwrap();
        let restored = migrated.list_tracks(&query_all()).unwrap().items.remove(0);
        assert_eq!(restored.id, track_id);
        assert_eq!(restored.bpm_correction, Some(118.5));
        assert_eq!(migrated.waveform_peaks(&track_id).unwrap(), None);
        let connection = migrated.connection().unwrap();
        assert_eq!(
            connection
                .pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))
                .unwrap(),
            SCHEMA_VERSION
        );
    }

    #[test]
    fn schema_v3_migration_adds_manual_beatgrid_storage_and_preserves_corrections() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("Existing.wav"), 2_000);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track_id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        catalog.set_bpm_correction(&track_id, Some(118.5)).unwrap();
        drop(catalog);

        let database = Connection::open(data.join("music-library.sqlite3")).unwrap();
        database
            .execute_batch(
                "DROP TABLE IF EXISTS automatic_marker_suggestions; DROP TABLE IF EXISTS track_marker_analyses; DROP TABLE IF EXISTS automatic_phrase_proposals; DROP TABLE IF EXISTS track_phrase_analyses;
                 DROP TABLE IF EXISTS track_key_corrections; DROP TABLE IF EXISTS track_key_analyses;
                 DROP TABLE IF EXISTS automatic_beatgrids;
                 DROP TABLE IF EXISTS bridge_source_members;
                 DROP TABLE IF EXISTS bridge_source_relations;
                 DROP TABLE IF EXISTS bridge_source_collections;
                 DROP TABLE IF EXISTS bridge_source_entities;
                 DROP TABLE IF EXISTS offline_subsonic_entries;
                 DROP TABLE IF EXISTS offline_subsonic_playlists;
                 DROP TABLE IF EXISTS offline_subsonic_tracks;
                 DROP TABLE IF EXISTS offline_subsonic_libraries;
                 DROP TABLE IF EXISTS bridge_online_matches;
                 DROP TABLE IF EXISTS bridge_online_search_cache;
                 DROP TABLE bridge_items;
                 DROP TABLE bridge_playlists;
                 DROP TABLE track_phrase_sections;
                 DROP TABLE track_preparation_cue_points;
                 DROP TABLE track_preparation_loop_regions;
                 DROP TABLE manual_beatgrids;
                 PRAGMA user_version = 3;",
            )
            .unwrap();
        drop(database);

        let migrated = LibraryCatalog::open(&data).unwrap();
        let restored = migrated.list_tracks(&query_all()).unwrap().items.remove(0);
        assert_eq!(restored.bpm_correction, Some(118.5));
        assert_eq!(migrated.beatgrid_anchor_ms(&track_id).unwrap(), None);
        let connection = migrated.connection().unwrap();
        assert_eq!(
            connection
                .pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))
                .unwrap(),
            SCHEMA_VERSION
        );
    }

    #[test]
    fn waveform_read_rejects_unsupported_and_corrupt_records_actionably() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        write_pcm_wav(&root.join("Waveform.wav"), 2_000);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track_id = catalog
            .list_tracks(&query_all())
            .unwrap()
            .items
            .remove(0)
            .id;
        catalog
            .analyze_bpm(&track_id, &AtomicBool::new(false), |_| {})
            .unwrap();

        let connection = catalog.connection().unwrap();
        connection
            .execute(
                "UPDATE track_waveforms SET encoding_version = 99 WHERE track_id = ?1",
                [&track_id],
            )
            .unwrap();
        let unsupported = catalog.waveform_peaks(&track_id).unwrap_err();
        assert!(unsupported.contains("unsupported format"));

        connection
            .execute(
                "UPDATE track_waveforms SET encoding_version = ?1 WHERE track_id = ?2",
                params![WAVEFORM_ENCODING_VERSION, track_id],
            )
            .unwrap();
        connection
            .pragma_update(None, "ignore_check_constraints", "ON")
            .unwrap();
        connection
            .execute(
                "UPDATE track_waveforms SET peaks = X'00' WHERE track_id = ?1",
                [&track_id],
            )
            .unwrap();
        connection
            .pragma_update(None, "ignore_check_constraints", "OFF")
            .unwrap();
        let corrupt = catalog.waveform_peaks(&track_id).unwrap_err();
        assert!(corrupt.contains("incomplete"));
    }

    #[test]
    fn search_accepts_the_character_limit_and_rejects_the_next_character() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let mut query = query_all();
        query.search = "x".repeat(MAX_SEARCH_CHARS);
        assert!(catalog.list_tracks(&query).is_ok());
        query.search.push('x');
        assert_eq!(
            catalog.list_tracks(&query).unwrap_err(),
            format!("Search is limited to {MAX_SEARCH_CHARS} characters")
        );
    }

    #[test]
    fn missing_files_persist_across_catalog_reopen() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        let wav = root.join("lost.wav");
        write_pcm_wav(&wav, 100);
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        fs::remove_file(wav).unwrap();
        drop(catalog);
        let reopened = LibraryCatalog::open(data).unwrap();
        reopened.refresh_missing_state().unwrap();
        let page = reopened.list_tracks(&query_all()).unwrap();
        assert!(page.items[0].missing);
        let mut missing = query_all();
        missing.filter = TrackFilter::Missing;
        assert_eq!(reopened.list_tracks(&missing).unwrap().total, 1);
    }

    #[test]
    fn paged_search_scales_to_ten_thousand_catalog_entries() {
        let fixture = FixtureDirectory::new();
        let data = fixture.path().join("app-data");
        let catalog = LibraryCatalog::open(&data).unwrap();
        let connection = catalog.connection().unwrap();
        let transaction = connection.unchecked_transaction().unwrap();
        for index in 0..10_000_u32 {
            let title = format!("Track {index:05}");
            let search_text = title.to_lowercase();
            transaction.execute(
                "INSERT INTO tracks(id, title, duration_seconds, format, file_size, import_state, load_supported, load_status, search_text, first_seen_at, last_seen_at)
                 VALUES (?1, ?2, 180.0, 'WAV', 1000, 'metadata', 0, 'unsupported fixture', ?3, 1, 1)",
                params![format!("fixture:{index}"), title, search_text],
            ).unwrap();
        }
        transaction.commit().unwrap();
        let mut query = query_all();
        query.search = "track 09".to_string();
        query.limit = 25;
        let result = catalog.list_tracks(&query).unwrap();
        assert_eq!(result.total, 1_000);
        assert_eq!(result.items.len(), 25);
        assert_eq!(result.items[0].title, "Track 09000");
    }

    #[test]
    fn backup_is_an_integrity_checked_independent_sqlite_copy() {
        let fixture = FixtureDirectory::new();
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        let backup_path = fixture.path().join("library-backup.sqlite3");
        catalog.backup_to(&backup_path).unwrap();
        let backup = Connection::open(backup_path).unwrap();
        let integrity = backup
            .query_row("PRAGMA quick_check", [], |row| row.get::<_, String>(0))
            .unwrap();
        assert_eq!(integrity, "ok");
        assert_eq!(
            backup
                .pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))
                .unwrap(),
            SCHEMA_VERSION
        );
    }

    #[test]
    fn corrupt_catalog_is_preserved_and_recreated_empty() {
        let fixture = FixtureDirectory::new();
        let data = fixture.path().join("app-data");
        fs::create_dir_all(&data).unwrap();
        let database = data.join("music-library.sqlite3");
        let mut file = File::create(&database).unwrap();
        file.write_all(b"not sqlite").unwrap();
        drop(file);
        let reopened = LibraryCatalog::open(&data).unwrap();
        assert!(reopened.list_tracks(&query_all()).unwrap().items.is_empty());
        let preserved = fs::read_dir(&data)
            .unwrap()
            .filter_map(Result::ok)
            .any(|entry| entry.file_name().to_string_lossy().contains(".corrupt-"));
        assert!(preserved);
    }

    #[test]
    fn catalog_resolves_indexed_file_path_within_the_selected_root() {
        let fixture = FixtureDirectory::new();
        let root = fixture.path().join("music");
        fs::create_dir(&root).unwrap();
        let wav = root.join("test.wav");
        write_pcm_wav(&wav, 300);
        let catalog = LibraryCatalog::open(fixture.path().join("app-data")).unwrap();
        catalog
            .scan_roots(std::slice::from_ref(&root), &AtomicBool::new(false), |_| {})
            .unwrap();
        let track = catalog.list_tracks(&query_all()).unwrap().items.remove(0);
        assert_eq!(
            catalog.resolve_track_path(&track.id).unwrap(),
            wav.canonicalize().unwrap()
        );
    }
}
