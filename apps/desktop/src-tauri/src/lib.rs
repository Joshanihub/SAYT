//! Tauri commands for device selection and the local two-deck workflow.

use std::{
    error::Error,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};

use crate::audio_service::{AudioService, PreparedPosition};
use sayt_engine::{
    render_studio_wav, DeviceInfo, HotCueColor, MixerSnapshot, StudioRenderClip, StudioRenderReport,
};
use sayt_library::{
    AudiusPlaylistInput, BeatgridAnalysisRecord, BpmAnalysisProgress, BpmAnalysisStart,
    BridgeCopySummary, BridgeImportPreview, BridgeImportSummary, BridgeMatchCandidate,
    BridgePlaylist, BridgePlaylistDetail, BridgeReviewPage, CollectionPage, KeyPreparation,
    LibraryCatalog, LibraryCollection, LibraryFolder, MarkerAcceptance, MarkerAnalysisProgress,
    MarkerPreparation, MarkerSuggestion, MusicalKey, OfflineImportPreview, OfflineLibrary,
    OfflinePage, OfflinePlaylist, OfflineTrack, OnlineMatch, OnlineTrackMetadata,
    PhrasePreparation, PhraseProposal, PhraseSection, PhraseSectionKind, PreparationCuePoint,
    PreparationLoopRegion, PreparedBridgeImport, PreparedOfflineImport, PreparedSoundiizCollection,
    ScanCancellation, ScanProgress, ScanStart, SoundiizCollectionPreview, SourceCollection,
    TrackPage, TrackQuery,
};
use tauri::{Emitter, Manager};
use tracing_subscriber::EnvFilter;

mod audio_service;
mod hot_cues;
mod soundiiz_handoff;

#[derive(Clone)]
struct LibraryService {
    data_directory: PathBuf,
    bridge_preview: Arc<Mutex<Option<(u64, PreparedBridgeImport)>>>,
    offline_preview: Arc<Mutex<Option<(u64, PreparedOfflineImport)>>>,
    soundiiz_preview: Arc<Mutex<Option<(u64, PreparedSoundiizCollection)>>>,
    bridge_preview_sequence: Arc<AtomicU64>,
    scan_active: Arc<AtomicBool>,
    scan_progress: Arc<Mutex<Option<ScanProgress>>>,
    cancellation: ScanCancellation,
    bpm_analysis_active: Arc<AtomicBool>,
    bpm_analysis_progress: Arc<Mutex<Option<BpmAnalysisProgress>>>,
    bpm_analysis_cancellation: Arc<AtomicBool>,
    beatgrid_job: Arc<Mutex<Option<String>>>,
    beatgrid_progress: Arc<Mutex<Option<BpmAnalysisProgress>>>,
    key_job: Arc<Mutex<Option<String>>>,
    phrase_job: Arc<Mutex<Option<String>>>,
    phrase_progress: Arc<Mutex<Option<BpmAnalysisProgress>>>,
    marker_job: Arc<Mutex<Option<String>>>,
    marker_progress: Arc<Mutex<Option<MarkerAnalysisProgress>>>,
    initialized: Arc<OnceLock<Result<(), String>>>,
}

impl LibraryService {
    fn new(data_directory: PathBuf) -> Self {
        Self {
            data_directory,
            bridge_preview: Arc::new(Mutex::new(None)),
            offline_preview: Arc::new(Mutex::new(None)),
            soundiiz_preview: Arc::new(Mutex::new(None)),
            bridge_preview_sequence: Arc::new(AtomicU64::new(0)),
            scan_active: Arc::new(AtomicBool::new(false)),
            scan_progress: Arc::new(Mutex::new(None)),
            cancellation: ScanCancellation::default(),
            bpm_analysis_active: Arc::new(AtomicBool::new(false)),
            bpm_analysis_progress: Arc::new(Mutex::new(None)),
            bpm_analysis_cancellation: Arc::new(AtomicBool::new(false)),
            beatgrid_job: Arc::new(Mutex::new(None)),
            beatgrid_progress: Arc::new(Mutex::new(None)),
            key_job: Arc::new(Mutex::new(None)),
            phrase_job: Arc::new(Mutex::new(None)),
            phrase_progress: Arc::new(Mutex::new(None)),
            marker_job: Arc::new(Mutex::new(None)),
            marker_progress: Arc::new(Mutex::new(None)),
            initialized: Arc::new(OnceLock::new()),
        }
    }

    fn initialize(&self) -> Result<(), String> {
        self.initialized
            .get_or_init(|| {
                let catalog = LibraryCatalog::open(&self.data_directory)?;
                catalog.refresh_missing_state()
            })
            .clone()
    }

    fn catalog(&self) -> Result<LibraryCatalog, String> {
        self.initialize()?;
        LibraryCatalog::open_for_commands(&self.data_directory)
    }

    fn begin_scan(&self) -> Result<(), String> {
        let mut progress = self
            .scan_progress
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.scan_active
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| "A library scan is already running".to_string())?;
        *progress = None;
        self.cancellation.reset();
        Ok(())
    }

    fn scan_status(&self) -> BackgroundProgress<ScanProgress> {
        BackgroundProgress {
            active: self.scan_active.load(Ordering::Acquire),
            progress: self
                .scan_progress
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone(),
        }
    }

    fn store_scan_progress(&self, progress: ScanProgress) {
        *self
            .scan_progress
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(progress);
    }

    fn bpm_analysis_status(&self) -> BackgroundProgress<BpmAnalysisProgress> {
        BackgroundProgress {
            active: self.bpm_analysis_active.load(Ordering::Acquire)
                && self
                    .beatgrid_job
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .is_none()
                && self
                    .key_job
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .is_none()
                && self
                    .phrase_job
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .is_none()
                && self
                    .marker_job
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .is_none(),
            progress: self
                .bpm_analysis_progress
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone(),
        }
    }

    fn store_bpm_analysis_progress(&self, progress: BpmAnalysisProgress) {
        *self
            .bpm_analysis_progress
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(progress);
    }

    fn end_scan(&self) {
        self.scan_active.store(false, Ordering::Release);
    }

    fn begin_bpm_analysis(&self) -> Result<(), String> {
        self.bpm_analysis_active
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| "A local track preparation analysis is already running. Wait for it to finish or cancel it.".to_string())?;
        self.bpm_analysis_cancellation
            .store(false, Ordering::Release);
        Ok(())
    }
}

#[cfg(test)]
mod background_progress_tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn phrase_section_serializes_to_the_frontend_contract() {
        let section = PhraseSection {
            id: 7,
            kind: PhraseSectionKind::Intro,
            start_ms: 0,
            end_ms: 2_500,
        };
        let payload = serde_json::to_value(section).unwrap();
        assert_eq!(payload["kind"], "intro");
        assert_eq!(payload["startMs"], 0);
        assert_eq!(payload["endMs"], 2_500);
        assert!(payload.get("start_ms").is_none());
        assert_eq!(
            serde_json::from_value::<PhraseSectionKind>(payload["kind"].clone()).unwrap(),
            PhraseSectionKind::Intro
        );
    }

    #[test]
    fn scan_status_retains_terminal_progress_for_ui_recovery() {
        let service = LibraryService::new(PathBuf::from("unused-test-data"));
        service.store_scan_progress(ScanProgress {
            state: "complete".to_string(),
            roots_total: 1,
            roots_done: 1,
            partial_roots: 0,
            files_seen: 3,
            tracks_indexed: 2,
            unsupported: 1,
            unreadable: 0,
            traversal_errors: 0,
            current_file: None,
            message: "Folder scan finished.".to_string(),
        });

        let status = service.scan_status();
        assert!(!status.active);
        let progress = status.progress.expect("terminal scan progress is retained");
        assert_eq!(progress.state, "complete");
        assert_eq!(progress.tracks_indexed, 2);

        let serialized = serde_json::to_value(BackgroundProgress {
            active: status.active,
            progress: Some(progress),
        })
        .unwrap();
        assert_eq!(serialized["active"], false);
        assert_eq!(serialized["progress"]["tracks_indexed"], 2);
    }

    #[test]
    fn starting_a_new_scan_clears_the_previous_terminal_snapshot() {
        let service = LibraryService::new(PathBuf::from("unused-test-data"));
        service.store_scan_progress(ScanProgress {
            state: "complete".to_string(),
            roots_total: 1,
            roots_done: 1,
            partial_roots: 0,
            files_seen: 3,
            tracks_indexed: 2,
            unsupported: 1,
            unreadable: 0,
            traversal_errors: 0,
            current_file: None,
            message: "Previous scan finished.".to_string(),
        });

        service.begin_scan().unwrap();
        let status = service.scan_status();
        assert!(status.active);
        assert!(status.progress.is_none());
        service.end_scan();
    }

    #[test]
    fn bpm_status_serializes_the_frontend_camel_case_contract() {
        let service = LibraryService::new(PathBuf::from("unused-test-data"));
        service.bpm_analysis_active.store(true, Ordering::Release);
        service.store_bpm_analysis_progress(BpmAnalysisProgress {
            track_id: "sha256:test".to_string(),
            state: "analyzing".to_string(),
            processed_frames: 48_000,
            total_frames: Some(96_000),
            candidate_bpm: None,
            confidence: None,
            message: "Analyzing local PCM audio".to_string(),
        });

        let status = service.bpm_analysis_status();
        assert!(status.active);
        let serialized = serde_json::to_value(status).unwrap();
        assert_eq!(serialized["active"], true);
        assert_eq!(serialized["progress"]["trackId"], "sha256:test");
        assert_eq!(serialized["progress"]["processedFrames"], 48_000);
        assert!(serialized["progress"].get("track_id").is_none());
    }

    #[test]
    fn bpm_load_uses_the_engine_track_identity_for_the_selected_deck() {
        let catalog_track_id = "sha256:file-bytes";
        let engine_track_id = "sha256:decoded-pcm";
        assert_ne!(catalog_track_id, engine_track_id);
        let snapshot = MixerSnapshot {
            deck_a: sayt_engine::DeckSnapshot {
                source_track_id: Some(engine_track_id.to_string()),
                ..sayt_engine::DeckSnapshot::default()
            },
            deck_b: sayt_engine::DeckSnapshot {
                source_track_id: Some("sha256:other-deck-pcm".to_string()),
                ..sayt_engine::DeckSnapshot::default()
            },
            ..MixerSnapshot::default()
        };

        assert_eq!(
            source_track_id_for_deck(&snapshot, 0).unwrap(),
            engine_track_id
        );
        assert_eq!(
            source_track_id_for_deck(&snapshot, 1).unwrap(),
            "sha256:other-deck-pcm"
        );
        assert!(source_track_id_for_deck(&snapshot, 2).is_err());
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct BackgroundProgress<T> {
    active: bool,
    progress: Option<T>,
}

struct LibraryScanGuard(Arc<AtomicBool>);

impl Drop for LibraryScanGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[tauri::command]
fn library_tracks(
    library: tauri::State<'_, LibraryService>,
    query: TrackQuery,
) -> Result<TrackPage, String> {
    library.catalog()?.list_tracks(&query)
}

#[tauri::command]
fn library_track_artwork(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<Option<String>, String> {
    library.catalog()?.artwork_data_url(&track_id)
}

#[tauri::command]
fn library_folders(
    library: tauri::State<'_, LibraryService>,
) -> Result<Vec<LibraryFolder>, String> {
    library.catalog()?.list_folders()
}

#[tauri::command]
fn library_collections(
    library: tauri::State<'_, LibraryService>,
) -> Result<Vec<LibraryCollection>, String> {
    library.catalog()?.list_collections()
}

#[tauri::command]
fn library_scan_status(
    library: tauri::State<'_, LibraryService>,
) -> BackgroundProgress<ScanProgress> {
    library.scan_status()
}

#[tauri::command]
fn library_bpm_analysis_status(
    library: tauri::State<'_, LibraryService>,
) -> BackgroundProgress<BpmAnalysisProgress> {
    library.bpm_analysis_status()
}

#[tauri::command]
fn library_reconcile_missing(library: tauri::State<'_, LibraryService>) -> Result<(), String> {
    library.catalog()?.refresh_missing_state()
}

#[tauri::command]
async fn library_start_scan(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
) -> Result<ScanStart, String> {
    use tauri_plugin_dialog::DialogExt;

    if library.scan_active.load(Ordering::Acquire) {
        return Err("A library scan is already running".to_string());
    }
    let (selection_sender, selection_receiver) = futures_channel::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Choose music folders for your SAYT library")
        .pick_folders(move |selection| {
            let _ = selection_sender.send(selection);
        });
    let selection = selection_receiver
        .await
        .map_err(|_| "The folder picker closed before returning a selection".to_string())?;
    let Some(selected_folders) = selection else {
        return Ok(ScanStart {
            started: false,
            message: "Folder selection cancelled".to_string(),
        });
    };
    let folders = selected_folders
        .into_iter()
        .map(|folder| {
            folder
                .into_path()
                .map_err(|_| "Choose folders stored on this computer".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    if folders.is_empty() {
        return Ok(ScanStart {
            started: false,
            message: "No music folders were selected".to_string(),
        });
    }

    library.begin_scan()?;
    let library_service = library.inner().clone();
    let scan_state = Arc::clone(&library.scan_active);
    let worker_app = app.clone();
    if let Err(error) = thread::Builder::new()
        .name("sayt-library-scan".to_string())
        .spawn(move || {
            let _guard = LibraryScanGuard(scan_state);
            let result = library_service.catalog().and_then(|catalog| {
                let mut last_progress_at = Instant::now() - Duration::from_secs(1);
                catalog.scan_roots(&folders, library_service.cancellation.flag(), |progress| {
                    library_service.store_scan_progress(progress.clone());
                    let is_terminal = progress.state != "scanning";
                    if !is_terminal && last_progress_at.elapsed() < Duration::from_millis(100) {
                        return;
                    }
                    last_progress_at = Instant::now();
                    if let Err(error) = worker_app.emit("library-scan-progress", progress) {
                        tracing::warn!(
                            component = "music-library",
                            check = "emit_scan_progress",
                            error = %error,
                            "Library scan progress could not reach the desktop window"
                        );
                    }
                })
            });
            match result {
                Ok(summary) => {
                    tracing::info!(
                        component = "music-library",
                        event = "scan_finished",
                        roots_scanned = summary.roots_scanned,
                        partial_roots = summary.partial_roots,
                        files_seen = summary.files_seen,
                        tracks_indexed = summary.tracks_indexed,
                        unsupported = summary.unsupported,
                        unreadable = summary.unreadable,
                        traversal_errors = summary.traversal_errors,
                        cancelled = summary.cancelled,
                        "Music folder scan finished"
                    );
                }
                Err(error) => {
                    tracing::error!(
                        component = "music-library",
                        check = "scan_selected_folders",
                        error = %error,
                        "Music folder scan failed"
                    );
                    let progress = ScanProgress {
                        state: "failed".to_string(),
                        roots_total: 0,
                        roots_done: 0,
                        partial_roots: 0,
                        files_seen: 0,
                        tracks_indexed: 0,
                        unsupported: 0,
                        unreadable: 0,
                        traversal_errors: 0,
                        current_file: None,
                        message: error,
                    };
                    library_service.store_scan_progress(progress.clone());
                    let _ = worker_app.emit("library-scan-progress", progress);
                }
            }
        })
    {
        library.end_scan();
        return Err(format!("Could not start the library scan worker: {error}"));
    }
    Ok(ScanStart {
        started: true,
        message: "Music folder scan started".to_string(),
    })
}

#[tauri::command]
fn library_cancel_scan(library: tauri::State<'_, LibraryService>) -> bool {
    if !library.scan_active.load(Ordering::Acquire) {
        return false;
    }
    library.cancellation.cancel();
    true
}

#[tauri::command]
fn library_start_bpm_analysis(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<BpmAnalysisStart, String> {
    library.begin_bpm_analysis()?;
    let library_service = library.inner().clone();
    let active = Arc::clone(&library.bpm_analysis_active);
    let cancellation = Arc::clone(&library.bpm_analysis_cancellation);
    let worker_app = app.clone();
    library.store_bpm_analysis_progress(BpmAnalysisProgress {
        track_id: track_id.clone(),
        state: "preparing".to_string(),
        processed_frames: 0,
        total_frames: None,
        candidate_bpm: None,
        confidence: None,
        message: "Preparing local analysis".to_string(),
    });
    if let Err(error) = thread::Builder::new()
        .name("sayt-bpm-analysis".to_string())
        .spawn(move || {
            let _guard = LibraryScanGuard(active);
            let result = library_service.catalog().and_then(|catalog| {
                catalog.analyze_bpm(&track_id, &cancellation, |progress| {
                    library_service.store_bpm_analysis_progress(progress.clone());
                    if let Err(error) = worker_app.emit("library-bpm-analysis-progress", &progress)
                    {
                        tracing::warn!(
                            component = "music-library",
                            check = "emit_bpm_analysis_progress",
                            error = %error,
                            "BPM analysis progress could not reach the desktop window"
                        );
                    }
                })
            });
            if let Err(error) = result {
                tracing::error!(
                    component = "music-analysis",
                    check = "analyze_catalog_track_bpm",
                    track_id = %track_id,
                    error = %error,
                    "Local BPM analysis failed"
                );
                let progress = BpmAnalysisProgress {
                    track_id,
                    state: "failed".to_string(),
                    processed_frames: 0,
                    total_frames: None,
                    candidate_bpm: None,
                    confidence: None,
                    message: error,
                };
                library_service.store_bpm_analysis_progress(progress.clone());
                if let Err(error) = worker_app.emit("library-bpm-analysis-progress", &progress) {
                    tracing::warn!(
                        component = "music-library",
                        check = "emit_bpm_analysis_failure",
                        error = %error,
                        "BPM analysis failure could not reach the desktop window"
                    );
                }
            }
        })
    {
        library.end_bpm_analysis();
        return Err(format!("Could not start the BPM analysis worker: {error}"));
    }
    Ok(BpmAnalysisStart {
        started: true,
        message: "Local BPM analysis started".to_string(),
    })
}

#[tauri::command]
fn library_cancel_bpm_analysis(library: tauri::State<'_, LibraryService>) -> bool {
    if library
        .beatgrid_job
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .is_some()
        || library
            .key_job
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_some()
        || library
            .phrase_job
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_some()
        || library
            .marker_job
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_some()
        || !library.bpm_analysis_active.load(Ordering::Acquire)
    {
        return false;
    }
    library
        .bpm_analysis_cancellation
        .store(true, Ordering::Release);
    true
}

struct BeatgridJobGuard {
    active: Arc<AtomicBool>,
    job: Arc<Mutex<Option<String>>>,
}

#[tauri::command]
async fn library_key_preparation(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<KeyPreparation, String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.catalog()?.key_preparation(&track_id))
        .await
        .map_err(|_| "Could not read key preparation.".to_string())?
}

#[tauri::command]
async fn library_analyze_key(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<bool, String> {
    library.begin_bpm_analysis()?;
    *library
        .key_job
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(track_id.clone());
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = BeatgridJobGuard {
            active: Arc::clone(&service.bpm_analysis_active), job: Arc::clone(&service.key_job),
        };
        let estimate = service.catalog()?.analyze_key(&track_id, &service.bpm_analysis_cancellation, |progress| {
            if let Err(error) = app.emit("library-key-progress", &progress) {
                tracing::warn!(component = "key-analysis", error = %error, "Could not publish key progress");
            }
        })?;
        Ok(estimate.is_some())
    }).await.map_err(|_| "Could not complete key analysis.".to_string())?
}

#[tauri::command]
fn library_cancel_key_analysis(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> bool {
    let job = library
        .key_job
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if job.as_deref() != Some(track_id.as_str()) {
        return false;
    }
    library
        .bpm_analysis_cancellation
        .store(true, Ordering::Release);
    true
}

#[tauri::command]
async fn library_set_key_correction(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    key: Option<MusicalKey>,
) -> Result<(), String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service.catalog()?.set_key_correction(&track_id, key)
    })
    .await
    .map_err(|_| "Could not save the key correction.".to_string())?
}

#[tauri::command]
async fn library_phrase_preparation(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<PhrasePreparation, String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.catalog()?.phrase_preparation(&track_id))
        .await
        .map_err(|_| "Could not read phrase proposals.".to_string())?
}

#[tauri::command]
fn library_start_phrase_analysis(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<BpmAnalysisStart, String> {
    library.begin_bpm_analysis()?;
    *library
        .phrase_job
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(track_id.clone());
    *library
        .phrase_progress
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(BpmAnalysisProgress {
        track_id: track_id.clone(),
        state: "preparing".into(),
        processed_frames: 0,
        total_frames: None,
        candidate_bpm: None,
        confidence: None,
        message: "Checking the selected library file".into(),
    });
    let service = library.inner().clone();
    let worker_app = app.clone();
    let worker_track_id = track_id.clone();
    let spawned = thread::Builder::new().name("sayt-phrase-analysis".into()).spawn(move || {
        let _guard = BeatgridJobGuard {
            active: Arc::clone(&service.bpm_analysis_active), job: Arc::clone(&service.phrase_job),
        };
        let publish = |progress: BpmAnalysisProgress| {
            *service.phrase_progress.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(progress.clone());
            if let Err(error) = worker_app.emit("library-phrase-progress", &progress) {
                tracing::warn!(component = "phrase-analysis", error = %error, "Could not publish phrase-analysis progress");
            }
        };
        if let Err(error) = service.catalog().and_then(|catalog| {
            catalog.analyze_phrases(&worker_track_id, &service.bpm_analysis_cancellation, &publish)
        }) {
            publish(BpmAnalysisProgress {
                track_id: worker_track_id, state: "failed".into(), processed_frames: 0, total_frames: None,
                candidate_bpm: None, confidence: None, message: error,
            });
        }
    });
    if let Err(error) = spawned {
        let progress = BpmAnalysisProgress {
            track_id: track_id.clone(),
            state: "failed".into(),
            processed_frames: 0,
            total_frames: None,
            candidate_bpm: None,
            confidence: None,
            message: format!("Could not start phrase analysis: {error}"),
        };
        *library
            .phrase_progress
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(progress.clone());
        if let Err(emit_error) = app.emit("library-phrase-progress", &progress) {
            tracing::warn!(component = "phrase-analysis", error = %emit_error, "Could not publish phrase-worker startup failure");
        }
        *library
            .phrase_job
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        library.end_bpm_analysis();
        return Err(format!("Could not start phrase analysis: {error}"));
    }
    Ok(BpmAnalysisStart {
        started: true,
        message: "Phrase analysis started".into(),
    })
}

#[tauri::command]
fn library_phrase_analysis_status(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Option<BpmAnalysisProgress> {
    let job = library
        .phrase_job
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let worker_active = job.as_deref() == Some(track_id.as_str())
        && library.bpm_analysis_active.load(Ordering::Acquire);
    let mut saved = library
        .phrase_progress
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let progress = saved
        .as_mut()
        .filter(|progress| progress.track_id == track_id)?;
    if !worker_active && matches!(progress.state.as_str(), "preparing" | "analyzing") {
        progress.state = "failed".into();
        progress.message =
            "Phrase analysis worker stopped before reporting completion. Retry the analysis."
                .into();
    }
    Some(progress.clone())
}

#[tauri::command]
fn library_cancel_phrase_analysis(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> bool {
    let job = library
        .phrase_job
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if job.as_deref() != Some(track_id.as_str()) {
        return false;
    }
    let active = library.bpm_analysis_active.load(Ordering::Acquire);
    if !active {
        return false;
    }
    library
        .bpm_analysis_cancellation
        .store(true, Ordering::Release);
    true
}

#[tauri::command]
async fn library_marker_preparation(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<MarkerPreparation, String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.catalog()?.marker_preparation(&track_id))
        .await
        .map_err(|_| "Could not read cue/loop suggestions.".to_string())?
}

#[tauri::command]
fn library_start_marker_analysis(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<BpmAnalysisStart, String> {
    library.begin_bpm_analysis()?;
    *library
        .marker_job
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(track_id.clone());
    *library
        .marker_progress
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(MarkerAnalysisProgress {
        track_id: track_id.clone(),
        state: "preparing".into(),
        processed_frames: 0,
        total_frames: None,
        message: "Checking the selected library file".into(),
    });
    let service = library.inner().clone();
    let worker_app = app.clone();
    let worker_track_id = track_id.clone();
    let spawned = thread::Builder::new().name("sayt-marker-analysis".into()).spawn(move || {
        let _guard = BeatgridJobGuard {
            active: Arc::clone(&service.bpm_analysis_active),
            job: Arc::clone(&service.marker_job),
        };
        let publish = |progress: MarkerAnalysisProgress| {
            *service.marker_progress.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(progress.clone());
            if let Err(error) = worker_app.emit("library-marker-progress", &progress) {
                tracing::warn!(component = "marker-analysis", error = %error, "Could not publish cue/loop analysis progress");
            }
        };
        if let Err(error) = service.catalog().and_then(|catalog| {
            catalog.analyze_markers(&worker_track_id, &service.bpm_analysis_cancellation, &publish).map(|_| ())
        }) {
            publish(MarkerAnalysisProgress {
                track_id: worker_track_id,
                state: "failed".into(),
                processed_frames: 0,
                total_frames: None,
                message: error,
            });
        }
    });
    if let Err(error) = spawned {
        let progress = MarkerAnalysisProgress {
            track_id: track_id.clone(),
            state: "failed".into(),
            processed_frames: 0,
            total_frames: None,
            message: format!("Could not start cue/loop analysis: {error}"),
        };
        *library
            .marker_progress
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(progress.clone());
        if let Err(emit_error) = app.emit("library-marker-progress", &progress) {
            tracing::warn!(component = "marker-analysis", error = %emit_error, "Could not publish marker-worker startup failure");
        }
        *library
            .marker_job
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        library.end_bpm_analysis();
        return Err(format!("Could not start cue/loop analysis: {error}"));
    }
    Ok(BpmAnalysisStart {
        started: true,
        message: "Cue and loop analysis started".into(),
    })
}

#[tauri::command]
fn library_marker_analysis_status(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Option<MarkerAnalysisProgress> {
    let job = library
        .marker_job
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let worker_active = job.as_deref() == Some(track_id.as_str())
        && library.bpm_analysis_active.load(Ordering::Acquire);
    let mut saved = library
        .marker_progress
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let progress = saved
        .as_mut()
        .filter(|progress| progress.track_id == track_id)?;
    if !worker_active && matches!(progress.state.as_str(), "preparing" | "analyzing") {
        progress.state = "failed".into();
        progress.message =
            "Cue/loop analysis stopped before reporting completion. Retry the analysis.".into();
    }
    Some(progress.clone())
}

#[tauri::command]
fn library_cancel_marker_analysis(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> bool {
    let job = library
        .marker_job
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if job.as_deref() != Some(track_id.as_str())
        || !library.bpm_analysis_active.load(Ordering::Acquire)
    {
        return false;
    }
    library
        .bpm_analysis_cancellation
        .store(true, Ordering::Release);
    true
}

#[tauri::command]
async fn library_edit_marker_suggestion(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    suggestion_id: i64,
    name: String,
    position_ms: Option<u64>,
    start_ms: Option<u64>,
    end_ms: Option<u64>,
) -> Result<MarkerSuggestion, String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service.catalog()?.edit_marker_suggestion(
            &track_id,
            suggestion_id,
            &name,
            position_ms,
            start_ms,
            end_ms,
        )
    })
    .await
    .map_err(|_| "Could not edit the cue/loop suggestion.".to_string())?
}

#[tauri::command]
async fn library_accept_marker_suggestion(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    suggestion_id: i64,
) -> Result<MarkerAcceptance, String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service
            .catalog()?
            .accept_marker_suggestion(&track_id, suggestion_id)
    })
    .await
    .map_err(|_| "Could not accept the cue/loop suggestion.".to_string())?
}

#[tauri::command]
async fn library_reject_marker_suggestion(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    suggestion_id: i64,
) -> Result<MarkerSuggestion, String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service
            .catalog()?
            .reject_marker_suggestion(&track_id, suggestion_id)
    })
    .await
    .map_err(|_| "Could not reject the cue/loop suggestion.".to_string())?
}

#[tauri::command]
async fn library_edit_phrase_proposal(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    proposal_id: i64,
    start_ms: u64,
    end_ms: u64,
    kind: Option<PhraseSectionKind>,
) -> Result<PhraseProposal, String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service
            .catalog()?
            .edit_phrase_proposal(&track_id, proposal_id, start_ms, end_ms, kind)
    })
    .await
    .map_err(|_| "Could not edit the phrase proposal.".to_string())?
}

#[tauri::command]
async fn library_accept_phrase_proposal(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    proposal_id: i64,
) -> Result<PhraseSection, String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service
            .catalog()?
            .accept_phrase_proposal(&track_id, proposal_id)
    })
    .await
    .map_err(|_| "Could not accept the phrase proposal.".to_string())?
}

#[tauri::command]
async fn library_reject_phrase_proposal(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    proposal_id: i64,
) -> Result<PhraseProposal, String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service
            .catalog()?
            .reject_phrase_proposal(&track_id, proposal_id)
    })
    .await
    .map_err(|_| "Could not reject the phrase proposal.".to_string())?
}

impl Drop for BeatgridJobGuard {
    fn drop(&mut self) {
        *self
            .job
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.active.store(false, Ordering::Release);
    }
}

#[tauri::command]
fn library_start_beatgrid_analysis(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<BpmAnalysisStart, String> {
    library.begin_bpm_analysis()?;
    *library
        .beatgrid_job
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(track_id.clone());
    let initial = BpmAnalysisProgress {
        track_id: track_id.clone(),
        state: "preparing".into(),
        processed_frames: 0,
        total_frames: None,
        candidate_bpm: None,
        confidence: None,
        message: "Checking the selected library file".into(),
    };
    *library
        .beatgrid_progress
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(initial);
    let service = library.inner().clone();
    let spawned = thread::Builder::new().name("sayt-beatgrid-analysis".into()).spawn(move || {
        let _guard = BeatgridJobGuard {
            active: Arc::clone(&service.bpm_analysis_active), job: Arc::clone(&service.beatgrid_job),
        };
        let publish = |progress: BpmAnalysisProgress| {
            *service.beatgrid_progress.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(progress.clone());
            if let Err(error) = app.emit("library-beatgrid-progress", &progress) {
                tracing::warn!(component = "beatgrid", error = %error, "Could not publish beatgrid progress");
            }
        };
        if let Err(error) = service.catalog().and_then(|catalog| {
            catalog.analyze_beatgrid(&track_id, &service.bpm_analysis_cancellation, &publish)
        }) {
            publish(BpmAnalysisProgress {
                track_id, state: "failed".into(), processed_frames: 0, total_frames: None,
                candidate_bpm: None, confidence: None, message: error,
            });
        }
    });
    if let Err(error) = spawned {
        *library
            .beatgrid_job
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        library.end_bpm_analysis();
        return Err(format!("Could not start beatgrid analysis: {error}"));
    }
    Ok(BpmAnalysisStart {
        started: true,
        message: "Beatgrid analysis started".into(),
    })
}

#[tauri::command]
fn library_beatgrid_status(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Option<BpmAnalysisProgress> {
    let job = library
        .beatgrid_job
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if job.as_deref() != Some(track_id.as_str()) {
        return None;
    }
    let progress = library
        .beatgrid_progress
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    progress
}

#[tauri::command]
fn library_cancel_beatgrid_analysis(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> bool {
    let job = library
        .beatgrid_job
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if job.as_deref() != Some(track_id.as_str()) {
        return false;
    }
    library
        .bpm_analysis_cancellation
        .store(true, Ordering::Release);
    true
}

#[tauri::command]
async fn library_beatgrid_result(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<Option<BeatgridAnalysisRecord>, String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.catalog()?.beatgrid_analysis(&track_id))
        .await
        .map_err(|_| "Could not read the beatgrid candidate.".to_string())?
}

#[tauri::command]
async fn library_apply_beatgrid_tempo(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<(), String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.catalog()?.apply_beatgrid_tempo(&track_id))
        .await
        .map_err(|_| "Could not apply the beatgrid tempo.".to_string())?
}

#[tauri::command]
async fn library_apply_beatgrid_downbeat(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    position_ms: u64,
) -> Result<(), String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service
            .catalog()?
            .apply_beatgrid_downbeat(&track_id, position_ms)
    })
    .await
    .map_err(|_| "Could not apply the manual downbeat.".to_string())?
}

#[tauri::command]
fn library_clear_beatgrid_candidate(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<(), String> {
    if library
        .beatgrid_job
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .as_deref()
        == Some(track_id.as_str())
    {
        return Err("Cancel the active beatgrid analysis first.".into());
    }
    library.catalog()?.clear_beatgrid_analysis(&track_id)
}

#[tauri::command]
fn library_set_bpm_correction(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    bpm: Option<f64>,
) -> Result<(), String> {
    library.catalog()?.set_bpm_correction(&track_id, bpm)
}

#[tauri::command]
fn library_track_waveform(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<Option<Vec<f32>>, String> {
    library.catalog()?.waveform_peaks(&track_id)
}

#[tauri::command]
fn library_beatgrid_anchor(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<Option<u64>, String> {
    library.catalog()?.beatgrid_anchor_ms(&track_id)
}

#[tauri::command]
fn library_set_beatgrid_anchor(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    first_downbeat_ms: Option<u64>,
) -> Result<(), String> {
    library
        .catalog()?
        .set_beatgrid_anchor_ms(&track_id, first_downbeat_ms)
}

#[tauri::command]
fn library_phrase_sections(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<Vec<PhraseSection>, String> {
    library.catalog()?.phrase_sections(&track_id)
}

#[tauri::command]
fn library_add_phrase_section(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    kind: PhraseSectionKind,
    start_ms: u64,
    end_ms: u64,
) -> Result<PhraseSection, String> {
    library
        .catalog()?
        .add_phrase_section(&track_id, kind, start_ms, end_ms)
}

#[tauri::command]
fn library_remove_phrase_section(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    section_id: i64,
) -> Result<(), String> {
    library
        .catalog()?
        .remove_phrase_section(&track_id, section_id)
}

#[tauri::command]
fn library_preparation_cue_points(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<Vec<PreparationCuePoint>, String> {
    library.catalog()?.preparation_cue_points(&track_id)
}

#[tauri::command]
fn library_add_preparation_cue_point(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    name: String,
    position_ms: u64,
) -> Result<PreparationCuePoint, String> {
    library
        .catalog()?
        .add_preparation_cue_point(&track_id, &name, position_ms)
}

#[tauri::command]
fn library_remove_preparation_cue_point(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    cue_point_id: i64,
) -> Result<(), String> {
    library
        .catalog()?
        .remove_preparation_cue_point(&track_id, cue_point_id)
}

#[tauri::command]
fn library_preparation_loop_regions(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
) -> Result<Vec<PreparationLoopRegion>, String> {
    library.catalog()?.preparation_loop_regions(&track_id)
}

#[tauri::command]
fn library_add_preparation_loop_region(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    name: String,
    start_ms: u64,
    end_ms: u64,
) -> Result<PreparationLoopRegion, String> {
    library
        .catalog()?
        .add_preparation_loop_region(&track_id, &name, start_ms, end_ms)
}

#[tauri::command]
fn library_remove_preparation_loop_region(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    loop_region_id: i64,
) -> Result<(), String> {
    library
        .catalog()?
        .remove_preparation_loop_region(&track_id, loop_region_id)
}

impl LibraryService {
    fn end_bpm_analysis(&self) {
        self.bpm_analysis_active.store(false, Ordering::Release);
    }
}

#[tauri::command]
fn library_create_collection(
    library: tauri::State<'_, LibraryService>,
    name: String,
    kind: String,
) -> Result<LibraryCollection, String> {
    library.catalog()?.create_collection(&name, &kind)
}

#[tauri::command]
fn library_rename_collection(
    library: tauri::State<'_, LibraryService>,
    collection_id: String,
    name: String,
) -> Result<(), String> {
    library.catalog()?.rename_collection(&collection_id, &name)
}

#[tauri::command]
fn library_delete_collection(
    library: tauri::State<'_, LibraryService>,
    collection_id: String,
) -> Result<(), String> {
    library.catalog()?.delete_collection(&collection_id)
}

#[tauri::command]
fn library_add_track_to_collection(
    library: tauri::State<'_, LibraryService>,
    collection_id: String,
    track_id: String,
) -> Result<(), String> {
    library
        .catalog()?
        .add_track_to_collection(&collection_id, &track_id)
}

#[tauri::command]
fn library_remove_track_from_collection(
    library: tauri::State<'_, LibraryService>,
    collection_id: String,
    track_id: String,
) -> Result<(), String> {
    library
        .catalog()?
        .remove_track_from_collection(&collection_id, &track_id)
}

#[tauri::command]
fn library_move_playlist_track(
    library: tauri::State<'_, LibraryService>,
    collection_id: String,
    track_id: String,
    delta: i32,
) -> Result<(), String> {
    library
        .catalog()?
        .move_collection_track(&collection_id, &track_id, delta)
}

#[tauri::command]
async fn bridge_import_rekordbox(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
) -> Result<Option<BridgeImportSummary>, String> {
    bridge_pick_export(app, library.inner().clone(), "rekordbox").await
}

#[tauri::command]
async fn bridge_import_traktor(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
) -> Result<Option<BridgeImportSummary>, String> {
    bridge_pick_export(app, library.inner().clone(), "traktor").await
}

#[tauri::command]
async fn bridge_import_serato(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
) -> Result<Option<BridgeImportSummary>, String> {
    bridge_pick_export(app, library.inner().clone(), "serato").await
}

#[tauri::command]
async fn bridge_import_soundiiz_tidal(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
    kind: String,
) -> Result<Option<(u32, u32)>, String> {
    use tauri_plugin_dialog::DialogExt;
    let (sender, receiver) = futures_channel::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Choose a Soundiiz TIDAL JSON or CSV export")
        .add_filter("Soundiiz JSON or CSV", &["json", "csv"])
        .pick_file(move |selection| {
            let _ = sender.send(selection);
        });
    let selection = receiver
        .await
        .map_err(|_| "The file picker closed unexpectedly.")?;
    let Some(file) = selection else {
        return Ok(None);
    };
    let path = file
        .as_path()
        .ok_or("Choose a file stored on this computer.")?
        .to_path_buf();
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service
            .catalog()?
            .import_soundiiz_tidal(&path, &kind)
            .map(Some)
    })
    .await
    .map_err(|_| "The Soundiiz import could not finish.")?
}

#[derive(serde::Serialize)]
struct PendingSoundiizPreview {
    id: u64,
    preview: SoundiizCollectionPreview,
}

#[tauri::command]
async fn soundiiz_collection_preview(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
    kind: String,
) -> Result<Option<PendingSoundiizPreview>, String> {
    let Some(path) = select_bridge_export(app, "soundiiz tidal").await? else {
        return Ok(None);
    };
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let prepared = service
            .catalog()?
            .prepare_soundiiz_collection(&path, &kind)?;
        let preview = prepared.preview(0, 50);
        let id = service
            .bridge_preview_sequence
            .fetch_add(1, Ordering::AcqRel)
            + 1;
        *service
            .soundiiz_preview
            .lock()
            .map_err(|_| "Could not hold the Soundiiz preview.")? = Some((id, prepared));
        Ok(Some(PendingSoundiizPreview { id, preview }))
    })
    .await
    .map_err(|_| "The Soundiiz preview could not finish.")?
}

#[tauri::command]
fn soundiiz_collection_preview_page(
    library: tauri::State<'_, LibraryService>,
    id: u64,
    offset: usize,
) -> Result<SoundiizCollectionPreview, String> {
    let pending = library
        .soundiiz_preview
        .lock()
        .map_err(|_| "Could not read the Soundiiz preview.")?;
    let prepared = &pending
        .as_ref()
        .filter(|(current, _)| *current == id)
        .ok_or("The Soundiiz preview expired. Select the file again.")?
        .1;
    Ok(prepared.preview(offset, 50))
}

#[tauri::command]
async fn soundiiz_collection_confirm(
    library: tauri::State<'_, LibraryService>,
    id: u64,
) -> Result<(u32, u32), String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let prepared = {
            let mut pending = service
                .soundiiz_preview
                .lock()
                .map_err(|_| "Could not read the Soundiiz preview.")?;
            if !pending.as_ref().is_some_and(|(current, _)| *current == id) {
                return Err("The Soundiiz preview expired. Select the file again.".into());
            }
            pending.take().expect("matching preview exists").1
        };
        service.catalog()?.commit_soundiiz_collection(prepared)
    })
    .await
    .map_err(|_| "The Soundiiz import could not finish.")?
}

#[tauri::command]
fn soundiiz_collection_cancel(
    library: tauri::State<'_, LibraryService>,
    id: u64,
) -> Result<(), String> {
    let mut pending = library
        .soundiiz_preview
        .lock()
        .map_err(|_| "Could not close the Soundiiz preview.")?;
    if pending.as_ref().is_some_and(|(current, _)| *current == id) {
        *pending = None;
    }
    Ok(())
}

#[tauri::command]
fn bridge_source_collections(
    library: tauri::State<'_, LibraryService>,
) -> Result<Vec<SourceCollection>, String> {
    library.catalog()?.bridge_source_collections()
}

#[tauri::command]
fn bridge_source_members(
    library: tauri::State<'_, LibraryService>,
    id: String,
    search: String,
    offset: u32,
    limit: u32,
) -> Result<CollectionPage, String> {
    library
        .catalog()?
        .bridge_source_members(&id, &search, offset, limit)
}

#[tauri::command]
fn bridge_source_collection_rename(
    library: tauri::State<'_, LibraryService>,
    id: String,
    name: String,
) -> Result<(), String> {
    library
        .catalog()?
        .rename_bridge_source_collection(&id, &name)
}

#[tauri::command]
async fn bridge_import_apple_music(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
) -> Result<Option<BridgeImportSummary>, String> {
    bridge_pick_export(app, library.inner().clone(), "apple music").await
}

#[tauri::command]
async fn bridge_import_opensubsonic(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
) -> Result<Option<BridgeImportSummary>, String> {
    bridge_pick_export(app, library.inner().clone(), "opensubsonic").await
}

#[tauri::command]
async fn offline_opensubsonic_import(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
    library_id: Option<String>,
) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let (sender, receiver) = futures_channel::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Choose an OpenSubsonic JSON response")
        .add_filter("OpenSubsonic JSON", &["json"])
        .pick_file(move |selection| {
            let _ = sender.send(selection);
        });
    let selection = receiver
        .await
        .map_err(|_| "The file picker closed unexpectedly.")?;
    let Some(file) = selection else {
        return Ok(None);
    };
    let path = file
        .as_path()
        .ok_or("Choose a JSON file stored on this computer.")?
        .to_path_buf();
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service
            .catalog()?
            .import_offline_opensubsonic(&path, library_id.as_deref())
            .map(Some)
    })
    .await
    .map_err(|_| "The offline import could not finish.")?
}

#[derive(serde::Serialize)]
struct PendingOfflinePreview {
    id: u64,
    preview: OfflineImportPreview,
}

#[tauri::command]
async fn offline_opensubsonic_preview(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
) -> Result<Option<PendingOfflinePreview>, String> {
    let Some(path) = select_bridge_export(app, "opensubsonic").await? else {
        return Ok(None);
    };
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let prepared = sayt_library::prepare_offline_opensubsonic(&path)?;
        let preview = prepared.preview(0, 50);
        let id = service
            .bridge_preview_sequence
            .fetch_add(1, Ordering::AcqRel)
            + 1;
        *service
            .offline_preview
            .lock()
            .map_err(|_| "Could not hold the offline preview.")? = Some((id, prepared));
        Ok(Some(PendingOfflinePreview { id, preview }))
    })
    .await
    .map_err(|_| "The offline preview could not finish.")?
}

#[tauri::command]
fn offline_opensubsonic_preview_page(
    library: tauri::State<'_, LibraryService>,
    id: u64,
    offset: usize,
) -> Result<OfflineImportPreview, String> {
    let pending = library
        .offline_preview
        .lock()
        .map_err(|_| "Could not read the offline preview.")?;
    let prepared = &pending
        .as_ref()
        .filter(|(current, _)| *current == id)
        .ok_or("The offline preview expired. Select the file again.")?
        .1;
    Ok(prepared.preview(offset, 50))
}

#[tauri::command]
async fn offline_opensubsonic_confirm(
    library: tauri::State<'_, LibraryService>,
    id: u64,
    library_id: Option<String>,
) -> Result<String, String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let prepared = {
            let mut pending = service
                .offline_preview
                .lock()
                .map_err(|_| "Could not read the offline preview.")?;
            if !pending.as_ref().is_some_and(|(current, _)| *current == id) {
                return Err("The offline preview expired. Select the file again.".into());
            }
            pending.take().expect("matching preview exists").1
        };
        service
            .catalog()?
            .commit_offline_opensubsonic(prepared, library_id.as_deref())
    })
    .await
    .map_err(|_| "The offline import could not finish.")?
}

#[tauri::command]
fn offline_opensubsonic_cancel(
    library: tauri::State<'_, LibraryService>,
    id: u64,
) -> Result<(), String> {
    let mut pending = library
        .offline_preview
        .lock()
        .map_err(|_| "Could not close the offline preview.")?;
    if pending.as_ref().is_some_and(|(current, _)| *current == id) {
        *pending = None;
    }
    Ok(())
}

#[tauri::command]
fn offline_opensubsonic_libraries(
    library: tauri::State<'_, LibraryService>,
) -> Result<Vec<OfflineLibrary>, String> {
    library.catalog()?.offline_opensubsonic_libraries()
}

#[tauri::command]
fn offline_opensubsonic_playlists(
    library: tauri::State<'_, LibraryService>,
    library_id: String,
    offset: u32,
    limit: u32,
) -> Result<OfflinePage<OfflinePlaylist>, String> {
    library
        .catalog()?
        .offline_opensubsonic_playlists(&library_id, offset, limit)
}

#[tauri::command]
fn offline_opensubsonic_tracks(
    library: tauri::State<'_, LibraryService>,
    library_id: Option<String>,
    playlist_id: Option<String>,
    search: String,
    offset: u32,
    limit: u32,
) -> Result<OfflinePage<OfflineTrack>, String> {
    library.catalog()?.offline_opensubsonic_tracks(
        library_id.as_deref(),
        playlist_id.as_deref(),
        &search,
        offset,
        limit,
    )
}

#[tauri::command]
fn offline_opensubsonic_remove(
    library: tauri::State<'_, LibraryService>,
    id: String,
) -> Result<(), String> {
    library.catalog()?.remove_offline_opensubsonic_library(&id)
}

#[tauri::command]
async fn bridge_import_spotify(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
) -> Result<Option<BridgeImportSummary>, String> {
    bridge_pick_export(app, library.inner().clone(), "spotify").await
}

#[tauri::command]
async fn bridge_import_youtube_music(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
) -> Result<Option<BridgeImportSummary>, String> {
    bridge_pick_export(app, library.inner().clone(), "youtube music").await
}

#[tauri::command]
async fn bridge_import_tidal_csv(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
) -> Result<Option<BridgeImportSummary>, String> {
    bridge_pick_export(app, library.inner().clone(), "tidal").await
}

#[tauri::command]
async fn bridge_import_custom_csv(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
) -> Result<Option<BridgeImportSummary>, String> {
    bridge_pick_export(app, library.inner().clone(), "custom csv").await
}

async fn bridge_pick_export(
    app: tauri::AppHandle,
    library: LibraryService,
    provider: &str,
) -> Result<Option<BridgeImportSummary>, String> {
    let Some(path) = select_bridge_export(app, provider).await? else {
        return Ok(None);
    };
    let provider = provider.to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        let catalog = library.catalog()?;
        let prepared = catalog.prepare_bridge_import(&path, &provider)?;
        catalog.commit_bridge_import(prepared)
    })
    .await
    .map_err(|_| "The playlist import could not finish. Try again.".to_string())?
    .map(Some)
}

async fn select_bridge_export(
    app: tauri::AppHandle,
    provider: &str,
) -> Result<Option<PathBuf>, String> {
    use tauri_plugin_dialog::DialogExt;

    let (title, filter, extension) = match provider {
        "serato" => ("Choose a Serato crate", "Serato crate", "crate"),
        "traktor" => ("Choose a Traktor NML export", "Traktor NML", "nml"),
        "apple music" => (
            "Choose an Apple Music library or playlist XML",
            "Apple Music XML",
            "xml",
        ),
        "opensubsonic" => (
            "Choose an OpenSubsonic JSON response",
            "OpenSubsonic JSON",
            "json",
        ),
        "soundiiz tidal" => (
            "Choose a Soundiiz TIDAL playlist export",
            "Soundiiz export",
            "json",
        ),
        "spotify" => (
            "Choose Spotify Playlist or YourLibrary JSON",
            "Spotify JSON",
            "json",
        ),
        "youtube music" => (
            "Choose a Google Takeout Music CSV",
            "Google Takeout CSV",
            "csv",
        ),
        "tidal" => (
            "Choose a Tidal playlist in SAYT CSV format",
            "Playlist CSV",
            "csv",
        ),
        "custom csv" => (
            "Choose a SAYT playlist interchange CSV",
            "Playlist CSV",
            "csv",
        ),
        _ => (
            "Choose a rekordbox playlist XML export",
            "rekordbox XML",
            "xml",
        ),
    };
    let (sender, receiver) = futures_channel::oneshot::channel();
    let extensions: &[&str] = if provider == "soundiiz tidal" {
        &["json", "csv"]
    } else {
        std::slice::from_ref(&extension)
    };
    app.dialog()
        .file()
        .set_title(title)
        .add_filter(filter, extensions)
        .pick_file(move |selection| {
            let _ = sender.send(selection);
        });
    let selection = receiver
        .await
        .map_err(|_| "The file picker closed before returning a selection".to_string())?;
    let Some(file) = selection else {
        return Ok(None);
    };
    let path = file
        .as_path()
        .ok_or_else(|| "Choose a playlist export stored on this computer.".to_string())?
        .to_path_buf();
    Ok(Some(path))
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct PendingBridgePreview {
    id: u64,
    preview: BridgeImportPreview,
}

#[tauri::command]
fn bridge_review_page(
    library: tauri::State<'_, LibraryService>,
    id: u64,
    offset: u32,
    limit: u32,
) -> Result<BridgeReviewPage, String> {
    let pending = library
        .bridge_preview
        .lock()
        .map_err(|_| "Could not read the import preview.")?;
    let prepared = &pending
        .as_ref()
        .filter(|(current, _)| *current == id)
        .ok_or("This import preview has expired. Select the export again.")?
        .1;
    library
        .catalog()?
        .bridge_review_page(prepared, offset, limit)
}

#[tauri::command]
fn bridge_review_match(
    library: tauri::State<'_, LibraryService>,
    id: u64,
    playlist_key: String,
    item_key: String,
    track_id: Option<String>,
) -> Result<(), String> {
    let mut pending = library
        .bridge_preview
        .lock()
        .map_err(|_| "Could not read the import preview.")?;
    let prepared = &mut pending
        .as_mut()
        .filter(|(current, _)| *current == id)
        .ok_or("This import preview has expired. Select the export again.")?
        .1;
    library
        .catalog()?
        .bridge_review_match(prepared, &playlist_key, &item_key, track_id.as_deref())
}

#[tauri::command]
async fn bridge_preview_export(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
    provider: String,
) -> Result<Option<PendingBridgePreview>, String> {
    let Some(path) = select_bridge_export(app, &provider).await? else {
        return Ok(None);
    };
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let catalog = service.catalog()?;
        let prepared = catalog.prepare_bridge_import(&path, &provider)?;
        let preview = catalog.bridge_import_preview(&prepared)?;
        let id = service
            .bridge_preview_sequence
            .fetch_add(1, Ordering::AcqRel)
            + 1;
        *service
            .bridge_preview
            .lock()
            .map_err(|_| "Could not hold the import preview.")? = Some((id, prepared));
        Ok(Some(PendingBridgePreview { id, preview }))
    })
    .await
    .map_err(|_| "The playlist preview could not finish. Try again.".to_string())?
}

#[tauri::command]
async fn bridge_confirm_export(
    library: tauri::State<'_, LibraryService>,
    id: u64,
) -> Result<BridgeImportSummary, String> {
    let service = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let prepared = {
            let mut pending = service
                .bridge_preview
                .lock()
                .map_err(|_| "Could not read the import preview.")?;
            if !pending.as_ref().is_some_and(|(current, _)| *current == id) {
                return Err("This import preview has expired. Select the export again.".into());
            }
            pending.take().expect("matching preview exists").1
        };
        service.catalog()?.commit_bridge_import(prepared)
    })
    .await
    .map_err(|_| "The playlist import could not finish. Try again.".to_string())?
}

#[tauri::command]
fn bridge_cancel_export(library: tauri::State<'_, LibraryService>, id: u64) -> Result<(), String> {
    let mut pending = library
        .bridge_preview
        .lock()
        .map_err(|_| "Could not close the import preview.")?;
    if pending.as_ref().is_some_and(|(current, _)| *current == id) {
        *pending = None;
    }
    Ok(())
}

#[tauri::command]
fn bridge_playlists(
    library: tauri::State<'_, LibraryService>,
) -> Result<Vec<BridgePlaylist>, String> {
    library.catalog()?.bridge_playlists()
}

#[tauri::command]
fn bridge_playlist(
    library: tauri::State<'_, LibraryService>,
    id: String,
    offset: u32,
    limit: u32,
) -> Result<BridgePlaylistDetail, String> {
    library.catalog()?.bridge_playlist(&id, offset, limit)
}

#[tauri::command]
fn bridge_rename_playlist(
    library: tauri::State<'_, LibraryService>,
    id: String,
    name: String,
) -> Result<(), String> {
    library.catalog()?.rename_bridge_playlist(&id, &name)
}

#[tauri::command]
fn bridge_import_audius(
    library: tauri::State<'_, LibraryService>,
    playlist: AudiusPlaylistInput,
) -> Result<BridgeImportSummary, String> {
    library.catalog()?.import_audius_playlist(playlist)
}

#[tauri::command]
fn bridge_cached_online_candidates(
    library: tauri::State<'_, LibraryService>,
    id: String,
    key: String,
) -> Result<Option<Vec<OnlineMatch>>, String> {
    library.catalog()?.cached_online_candidates(&id, &key)
}

#[tauri::command]
fn bridge_save_online_candidates(
    library: tauri::State<'_, LibraryService>,
    id: String,
    key: String,
    tracks: Vec<OnlineTrackMetadata>,
) -> Result<Vec<OnlineMatch>, String> {
    library.catalog()?.save_online_candidates(&id, &key, tracks)
}

#[tauri::command]
fn bridge_select_online_match(
    library: tauri::State<'_, LibraryService>,
    id: String,
    key: String,
    track_id: String,
) -> Result<(), String> {
    library.catalog()?.select_online_match(&id, &key, &track_id)
}

#[tauri::command]
fn bridge_copy_to_library(
    library: tauri::State<'_, LibraryService>,
    id: String,
    collection_id: Option<String>,
    new_name: Option<String>,
) -> Result<BridgeCopySummary, String> {
    library
        .catalog()?
        .copy_bridge_to_collection(&id, collection_id.as_deref(), new_name.as_deref())
}

#[tauri::command]
fn bridge_update_item(
    library: tauri::State<'_, LibraryService>,
    id: String,
    key: String,
    hidden: bool,
    note: String,
) -> Result<(), String> {
    library
        .catalog()?
        .update_bridge_item(&id, &key, hidden, &note)
}

#[tauri::command]
fn bridge_move_item(
    library: tauri::State<'_, LibraryService>,
    id: String,
    key: String,
    delta: i32,
) -> Result<(), String> {
    library.catalog()?.move_bridge_item(&id, &key, delta)
}

#[tauri::command]
fn bridge_match_candidates(
    library: tauri::State<'_, LibraryService>,
    id: String,
    key: String,
) -> Result<Vec<BridgeMatchCandidate>, String> {
    library.catalog()?.bridge_match_candidates(&id, &key)
}

#[tauri::command]
fn bridge_set_match(
    library: tauri::State<'_, LibraryService>,
    id: String,
    key: String,
    track_id: Option<String>,
) -> Result<(), String> {
    library
        .catalog()?
        .set_bridge_match(&id, &key, track_id.as_deref())
}

#[tauri::command]
fn bridge_retry_match(
    library: tauri::State<'_, LibraryService>,
    id: String,
    key: String,
) -> Result<(), String> {
    library.catalog()?.retry_bridge_match(&id, &key)
}

#[tauri::command]
fn bridge_add_local_track(
    library: tauri::State<'_, LibraryService>,
    id: String,
    track_id: String,
) -> Result<(), String> {
    library.catalog()?.add_bridge_local_track(&id, &track_id)
}

#[tauri::command]
fn library_set_favorite(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    favorite: bool,
) -> Result<(), String> {
    library.catalog()?.set_favorite(&track_id, favorite)
}

#[tauri::command]
fn library_update_track_metadata(
    library: tauri::State<'_, LibraryService>,
    track_id: String,
    title: String,
    artist: String,
    album: String,
) -> Result<(), String> {
    library
        .catalog()?
        .update_user_metadata(&track_id, &title, &artist, &album)
}

#[tauri::command]
async fn library_export_backup(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;

    let (selection_sender, selection_receiver) = futures_channel::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Export SAYT library backup")
        .set_file_name("sayt-music-library.sqlite3")
        .add_filter("SQLite catalog backup", &["sqlite3"])
        .save_file(move |selection| {
            let _ = selection_sender.send(selection);
        });
    let selection = selection_receiver
        .await
        .map_err(|_| "The save dialog closed before returning a location".to_string())?;
    let Some(destination) = selection else {
        return Ok(None);
    };
    let path = destination
        .as_path()
        .ok_or_else(|| "Choose a backup location stored on this computer".to_string())?;
    library.catalog()?.backup_to(path)?;
    Ok(Some(path.to_string_lossy().into_owned()))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct StudioClipRequest {
    track_id: String,
    start_ms: u64,
    source_offset_ms: u64,
    duration_ms: u64,
    gain: f32,
}

#[tauri::command]
async fn studio_export_wav(
    app: tauri::AppHandle,
    library: tauri::State<'_, LibraryService>,
    clips: Vec<StudioClipRequest>,
) -> Result<Option<StudioRenderReport>, String> {
    use tauri_plugin_dialog::DialogExt;

    if clips.is_empty() || clips.len() > 64 {
        return Err("Choose between 1 and 64 unmuted clips to export.".to_string());
    }
    let (sender, receiver) = futures_channel::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Export Studio arrangement")
        .set_file_name("sayt-arrangement.wav")
        .add_filter("PCM WAV audio", &["wav"])
        .save_file(move |selection| {
            let _ = sender.send(selection);
        });
    let selection = receiver
        .await
        .map_err(|_| "The export dialog closed unexpectedly.".to_string())?;
    let Some(destination) = selection else {
        return Ok(None);
    };
    let path = destination
        .as_path()
        .ok_or_else(|| "Choose a WAV location on this computer.".to_string())?
        .to_path_buf();
    let catalog = library.catalog()?;
    let render_clips = clips
        .into_iter()
        .map(|clip| {
            Ok(StudioRenderClip {
                path: catalog.resolve_track_path(&clip.track_id)?,
                start_ms: clip.start_ms,
                source_offset_ms: clip.source_offset_ms,
                duration_ms: clip.duration_ms,
                gain: clip.gain,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    drop(catalog);
    let report =
        tauri::async_runtime::spawn_blocking(move || render_studio_wav(&render_clips, path))
            .await
            .map_err(|_| "The Studio export worker stopped unexpectedly.".to_string())??;
    Ok(Some(report))
}

#[tauri::command]
async fn load_library_track(
    app: tauri::AppHandle,
    track_id: String,
    deck: usize,
) -> Result<MixerSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let library = app.state::<LibraryService>();
        let audio = app.state::<AudioService>();
        load_catalog_track(&library, &audio, &track_id, deck)
    })
    .await
    .map_err(|_| "The track loading worker stopped unexpectedly.".to_string())?
}

#[tauri::command]
async fn load_prepared_marker(
    app: tauri::AppHandle,
    track_id: String,
    deck: usize,
    marker_kind: String,
    marker_id: i64,
) -> Result<MixerSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let library = app.state::<LibraryService>();
        let audio = app.state::<AudioService>();
        let catalog = library.catalog()?;
        let position = match marker_kind.as_str() {
            "cue" => {
                let cue = catalog
                    .preparation_cue_points(&track_id)?
                    .into_iter()
                    .find(|cue| cue.id == marker_id)
                    .ok_or_else(|| "This preparation cue is no longer available.".to_string())?;
                PreparedPosition::Cue(cue.position_ms as f64 / 1_000.0)
            }
            "loop" => {
                let region = catalog
                    .preparation_loop_regions(&track_id)?
                    .into_iter()
                    .find(|region| region.id == marker_id)
                    .ok_or_else(|| "This preparation loop is no longer available.".to_string())?;
                if region.end_ms.saturating_sub(region.start_ms) < 50 {
                    return Err("A deck loop must be at least 50 ms long.".to_string());
                }
                PreparedPosition::Loop {
                    start: region.start_ms as f64 / 1_000.0,
                    end: region.end_ms as f64 / 1_000.0,
                }
            }
            _ => return Err("Choose a preparation cue or loop.".to_string()),
        };
        let path = catalog.resolve_track_path(&track_id)?;
        let bpm = catalog.playback_bpm(&track_id)?;
        drop(catalog);
        let snapshot = audio.load_prepared_track(deck, &path, position)?;
        if let Some(bpm) = bpm {
            audio.set_manual_bpm(deck, source_track_id_for_deck(&snapshot, deck)?, bpm)
        } else {
            Ok(snapshot)
        }
    })
    .await
    .map_err(|_| "The track loading worker stopped unexpectedly.".to_string())?
}

fn load_catalog_track(
    library: &LibraryService,
    audio: &AudioService,
    track_id: &str,
    deck: usize,
) -> Result<MixerSnapshot, String> {
    let (path, bpm) = {
        let catalog = library.catalog()?;
        (
            catalog.resolve_track_path(track_id)?,
            catalog.playback_bpm(track_id)?,
        )
    };
    let snapshot = audio.load_track(deck, &path)?;
    if let Some(bpm) = bpm {
        let engine_track_id = source_track_id_for_deck(&snapshot, deck)?;
        audio.set_manual_bpm(deck, engine_track_id, bpm)
    } else {
        Ok(snapshot)
    }
}

fn source_track_id_for_deck(snapshot: &MixerSnapshot, deck: usize) -> Result<&str, String> {
    let deck_snapshot = match deck {
        0 => &snapshot.deck_a,
        1 => &snapshot.deck_b,
        _ => return Err("Deck must be A or B".to_string()),
    };
    deck_snapshot
        .source_track_id
        .as_deref()
        .ok_or_else(|| "Audio engine did not return the loaded track identity".to_string())
}

#[tauri::command]
fn list_devices(audio: tauri::State<'_, AudioService>) -> Result<Vec<DeviceInfo>, String> {
    audio.list_devices()
}

#[tauri::command]
fn select_device(
    audio: tauri::State<'_, AudioService>,
    device_id: Option<String>,
) -> Result<MixerSnapshot, String> {
    audio.select_device(device_id.as_deref())
}

#[tauri::command]
fn set_playing(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    playing: bool,
) -> Result<MixerSnapshot, String> {
    audio.set_playing(deck, playing)
}

#[tauri::command]
fn update_deck_jog(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    source_track_id: String,
    update: sayt_engine::JogUpdate,
) -> Result<(), String> {
    audio.update_jog(deck, &source_track_id, update)
}

#[tauri::command]
fn stop_track(audio: tauri::State<'_, AudioService>, deck: usize) -> Result<MixerSnapshot, String> {
    audio.stop_track(deck)
}

#[tauri::command]
fn stop_all(audio: tauri::State<'_, AudioService>) -> Result<MixerSnapshot, String> {
    audio.stop_all()
}

#[tauri::command]
fn seek_track(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    position: f64,
) -> Result<MixerSnapshot, String> {
    audio.seek_track(deck, position)
}

#[tauri::command]
fn set_deck_pitch(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    source_track_id: String,
    percent: f32,
) -> Result<MixerSnapshot, String> {
    audio.set_pitch(deck, &source_track_id, percent)
}

#[tauri::command]
fn sync_deck(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    source_track_id: String,
    reference_track_id: String,
) -> Result<MixerSnapshot, String> {
    audio.sync_deck(deck, &source_track_id, &reference_track_id)
}

#[tauri::command]
fn set_deck_color_filter(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    amount: f32,
) -> Result<MixerSnapshot, String> {
    audio.set_color_filter(deck, amount)
}

#[tauri::command]
fn set_deck_control(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    gain: Option<f32>,
    low: Option<f32>,
    mid: Option<f32>,
    high: Option<f32>,
) -> Result<MixerSnapshot, String> {
    audio.set_deck_control(deck, gain, low, mid, high)
}

#[tauri::command]
fn set_mixer(
    audio: tauri::State<'_, AudioService>,
    master: Option<f32>,
    crossfader: Option<f32>,
) -> Result<MixerSnapshot, String> {
    audio.set_mixer(master, crossfader)
}

#[tauri::command]
async fn pick_track(app: tauri::AppHandle, deck: usize) -> Result<MixerSnapshot, String> {
    use tauri_plugin_dialog::DialogExt;

    let (selection_sender, selection_receiver) = futures_channel::oneshot::channel();
    app.dialog()
        .file()
        .add_filter("Local audio", &["wav", "mp3"])
        .pick_file(move |selection| {
            let _ = selection_sender.send(selection);
        });
    let selection = selection_receiver
        .await
        .map_err(|_| "The file picker closed before returning a selection".to_string())?;
    let Some(file) = selection else {
        return app.state::<AudioService>().snapshot();
    };
    let path = file.as_path().ok_or_else(|| {
        "The selected audio file does not have a local filesystem path".to_string()
    })?;
    let path = path.to_path_buf();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<AudioService>().load_track(deck, &path)
    })
    .await
    .map_err(|_| "The track loading worker stopped unexpectedly.".to_string())?
}

#[tauri::command]
fn deck_load_progress(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
) -> Result<Option<sayt_engine::DecodeProgressSnapshot>, String> {
    audio.load_progress(deck)
}

#[tauri::command]
fn cancel_deck_load(audio: tauri::State<'_, AudioService>, deck: usize) -> Result<(), String> {
    audio.cancel_load(deck)
}

#[tauri::command]
fn list_audio_providers() -> Vec<sayt_engine::ProviderDescriptor> {
    sayt_engine::audio_providers()
}

#[tauri::command]
fn load_provider_track(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    provider_id: String,
    track_id: String,
    title: String,
    creator: String,
    duration_ms: Option<u64>,
) -> Result<MixerSnapshot, String> {
    audio.load_provider_track(deck, &provider_id, &track_id, &title, &creator, duration_ms)
}

#[tauri::command]
fn engine_snapshot(audio: tauri::State<'_, AudioService>) -> Result<MixerSnapshot, String> {
    audio.snapshot()
}

#[tauri::command]
fn set_hot_cue(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    slot: usize,
    source_track_id: String,
) -> Result<MixerSnapshot, String> {
    audio.set_hot_cue(deck, slot, &source_track_id)
}

#[tauri::command]
fn trigger_hot_cue(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    slot: usize,
    source_track_id: String,
) -> Result<MixerSnapshot, String> {
    audio.trigger_hot_cue(deck, slot, &source_track_id)
}

#[tauri::command]
fn clear_hot_cue(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    slot: usize,
    source_track_id: String,
) -> Result<MixerSnapshot, String> {
    audio.clear_hot_cue(deck, slot, &source_track_id)
}

#[tauri::command]
fn rename_hot_cue(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    slot: usize,
    source_track_id: String,
    name: String,
) -> Result<MixerSnapshot, String> {
    audio.rename_hot_cue(deck, slot, &source_track_id, name)
}

#[tauri::command]
fn set_hot_cue_color(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    slot: usize,
    source_track_id: String,
    color: HotCueColor,
) -> Result<MixerSnapshot, String> {
    audio.set_hot_cue_color(deck, slot, &source_track_id, color)
}

#[tauri::command]
fn set_loop_in(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    source_track_id: String,
) -> Result<MixerSnapshot, String> {
    audio.set_loop_in(deck, &source_track_id)
}

#[tauri::command]
fn set_loop_out(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    source_track_id: String,
) -> Result<MixerSnapshot, String> {
    audio.set_loop_out(deck, &source_track_id)
}

#[tauri::command]
fn set_loop_size(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    source_track_id: String,
    size_seconds: f64,
) -> Result<MixerSnapshot, String> {
    audio.set_loop_size(deck, &source_track_id, size_seconds)
}

#[tauri::command]
fn release_loop(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    source_track_id: String,
) -> Result<MixerSnapshot, String> {
    audio.release_loop(deck, &source_track_id)
}

#[tauri::command]
fn set_manual_bpm(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    source_track_id: String,
    bpm: f64,
) -> Result<MixerSnapshot, String> {
    audio.set_manual_bpm(deck, &source_track_id, bpm)
}

#[tauri::command]
fn beat_jump(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    source_track_id: String,
    beats: f64,
) -> Result<MixerSnapshot, String> {
    audio.beat_jump(deck, &source_track_id, beats)
}

#[tauri::command]
fn begin_loop_roll(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    source_track_id: String,
    beats: f64,
) -> Result<MixerSnapshot, String> {
    audio.begin_loop_roll(deck, &source_track_id, beats)
}

#[tauri::command]
fn end_loop_roll(
    audio: tauri::State<'_, AudioService>,
    deck: usize,
    source_track_id: String,
) -> Result<MixerSnapshot, String> {
    audio.end_loop_roll(deck, &source_track_id)
}

/// Starts the desktop shell and reports startup or runtime failures.
pub fn run() -> Result<(), Box<dyn Error>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .try_init()
        .map_err(|error| std::io::Error::other(error.to_string()))?;

    tracing::info!(component = "desktop-shell", event = "startup");
    if let Err(error) = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let local_data_directory = app
                .path()
                .app_local_data_dir()
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            let cue_directory = local_data_directory.join("hot-cues-v1");
            let audio = AudioService::new(cue_directory).map_err(std::io::Error::other)?;
            app.manage(audio);
            let library = LibraryService::new(local_data_directory.join("music-library-v1"));
            match library.initialize() {
                Ok(()) => tracing::info!(
                    component = "music-library",
                    event = "catalog_ready",
                    "Local music catalog initialized"
                ),
                Err(error) => tracing::error!(
                    component = "music-library",
                    check = "initialize_catalog",
                    error = %error,
                    "Music catalog could not be initialized; audio playback remains available"
                ),
            }
            app.manage(library);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler!(
            list_devices,
            select_device,
            set_playing,
            update_deck_jog,
            stop_track,
            stop_all,
            seek_track,
            set_deck_pitch,
            sync_deck,
            set_deck_color_filter,
            set_deck_control,
            set_mixer,
            pick_track,
            deck_load_progress,
            cancel_deck_load,
            load_provider_track,
            list_audio_providers,
            engine_snapshot,
            set_hot_cue,
            trigger_hot_cue,
            clear_hot_cue,
            rename_hot_cue,
            set_hot_cue_color,
            set_loop_in,
            set_loop_out,
            set_loop_size,
            release_loop,
            set_manual_bpm,
            beat_jump,
            begin_loop_roll,
            end_loop_roll,
            library_tracks,
            library_track_artwork,
            library_folders,
            library_collections,
            library_reconcile_missing,
            library_start_scan,
            library_cancel_scan,
            library_scan_status,
            library_bpm_analysis_status,
            library_start_bpm_analysis,
            library_cancel_bpm_analysis,
            library_key_preparation,
            library_analyze_key,
            library_cancel_key_analysis,
            library_set_key_correction,
            library_phrase_preparation,
            library_start_phrase_analysis,
            library_phrase_analysis_status,
            library_cancel_phrase_analysis,
            library_marker_preparation,
            library_start_marker_analysis,
            library_marker_analysis_status,
            library_cancel_marker_analysis,
            library_edit_marker_suggestion,
            library_accept_marker_suggestion,
            library_reject_marker_suggestion,
            library_edit_phrase_proposal,
            library_accept_phrase_proposal,
            library_reject_phrase_proposal,
            library_start_beatgrid_analysis,
            library_beatgrid_status,
            library_cancel_beatgrid_analysis,
            library_beatgrid_result,
            library_apply_beatgrid_tempo,
            library_apply_beatgrid_downbeat,
            library_clear_beatgrid_candidate,
            library_set_bpm_correction,
            library_track_waveform,
            library_beatgrid_anchor,
            library_set_beatgrid_anchor,
            library_phrase_sections,
            library_add_phrase_section,
            library_remove_phrase_section,
            library_preparation_cue_points,
            library_add_preparation_cue_point,
            library_remove_preparation_cue_point,
            library_preparation_loop_regions,
            library_add_preparation_loop_region,
            library_remove_preparation_loop_region,
            library_create_collection,
            library_rename_collection,
            library_delete_collection,
            library_add_track_to_collection,
            library_remove_track_from_collection,
            library_move_playlist_track,
            bridge_import_rekordbox,
            bridge_preview_export,
            bridge_review_page,
            bridge_review_match,
            bridge_confirm_export,
            bridge_cancel_export,
            bridge_import_traktor,
            bridge_import_serato,
            bridge_import_soundiiz_tidal,
            soundiiz_handoff::soundiiz_create_import_link,
            soundiiz_collection_preview,
            soundiiz_collection_preview_page,
            soundiiz_collection_confirm,
            soundiiz_collection_cancel,
            bridge_source_collections,
            bridge_source_members,
            bridge_source_collection_rename,
            bridge_import_apple_music,
            bridge_import_opensubsonic,
            offline_opensubsonic_import,
            offline_opensubsonic_preview,
            offline_opensubsonic_preview_page,
            offline_opensubsonic_confirm,
            offline_opensubsonic_cancel,
            offline_opensubsonic_libraries,
            offline_opensubsonic_playlists,
            offline_opensubsonic_tracks,
            offline_opensubsonic_remove,
            bridge_import_spotify,
            bridge_import_youtube_music,
            bridge_import_tidal_csv,
            bridge_import_custom_csv,
            bridge_playlists,
            bridge_playlist,
            bridge_rename_playlist,
            bridge_import_audius,
            bridge_cached_online_candidates,
            bridge_save_online_candidates,
            bridge_select_online_match,
            bridge_copy_to_library,
            bridge_update_item,
            bridge_move_item,
            bridge_match_candidates,
            bridge_set_match,
            bridge_retry_match,
            bridge_add_local_track,
            library_set_favorite,
            library_update_track_metadata,
            library_export_backup,
            studio_export_wav,
            load_library_track,
            load_prepared_marker
        ))
        .run(tauri::generate_context!())
    {
        tracing::error!(
            component = "desktop-shell",
            error = %error,
            "Tauri runtime exited with an error"
        );
        return Err(Box::new(error));
    }

    Ok(())
}
