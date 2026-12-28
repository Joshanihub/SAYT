//! Owns the non-Send CPAL engine on a dedicated control thread.

use std::{
    path::{Path, PathBuf},
    sync::{
        mpsc::{self, Receiver, SyncSender, TrySendError},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
};

use sayt_engine::{
    default_hot_cue, empty_hot_cue_slots, validate_hot_cue, validate_hot_cue_slots, DecodeProgress,
    DecodeProgressSnapshot, DeviceInfo, Engine, HotCueColor, HotCueSlots, JogUpdate, MixerSnapshot,
    PreparedLocalTrack, HOT_CUE_SLOT_COUNT,
};

use crate::hot_cues::{HotCueLoad, HotCueStore};

const CONTROL_QUEUE_CAPACITY: usize = 64;
const REPLY_QUEUE_CAPACITY: usize = 1;

type EngineReply<T> = SyncSender<Result<T, String>>;

pub enum PreparedPosition {
    Cue(f64),
    Loop { start: f64, end: f64 },
}

enum ServiceCommand {
    ListDevices(EngineReply<Vec<DeviceInfo>>),
    SelectDevice(Option<String>, EngineReply<MixerSnapshot>),
    SetPlaying(usize, bool, EngineReply<MixerSnapshot>),
    UpdateJog(usize, String, JogUpdate, EngineReply<()>),
    StopTrack(usize, EngineReply<MixerSnapshot>),
    StopAll(EngineReply<MixerSnapshot>),
    SeekTrack(usize, f64, EngineReply<MixerSnapshot>),
    SetPitch(usize, String, f32, EngineReply<MixerSnapshot>),
    SetColorFilter(usize, f32, EngineReply<MixerSnapshot>),
    SyncDeck(usize, String, String, EngineReply<MixerSnapshot>),
    SetDeckControl(
        usize,
        Option<f32>,
        Option<f32>,
        Option<f32>,
        Option<f32>,
        EngineReply<MixerSnapshot>,
    ),
    SetMixer(Option<f32>, Option<f32>, EngineReply<MixerSnapshot>),
    InstallLocal(
        usize,
        PreparedLocalTrack,
        Arc<DecodeProgress>,
        Option<PreparedPosition>,
        EngineReply<MixerSnapshot>,
    ),
    LoadProviderTrack(
        usize,
        String,
        String,
        String,
        String,
        Option<u64>,
        EngineReply<MixerSnapshot>,
    ),
    SetHotCue(usize, usize, String, EngineReply<MixerSnapshot>),
    TriggerHotCue(usize, usize, String, EngineReply<MixerSnapshot>),
    ClearHotCue(usize, usize, String, EngineReply<MixerSnapshot>),
    RenameHotCue(usize, usize, String, String, EngineReply<MixerSnapshot>),
    SetHotCueColor(
        usize,
        usize,
        String,
        HotCueColor,
        EngineReply<MixerSnapshot>,
    ),
    SetLoopIn(usize, String, EngineReply<MixerSnapshot>),
    SetLoopOut(usize, String, EngineReply<MixerSnapshot>),
    SetLoopSize(usize, String, f64, EngineReply<MixerSnapshot>),
    ReleaseLoop(usize, String, EngineReply<MixerSnapshot>),
    SetManualBpm(usize, String, f64, EngineReply<MixerSnapshot>),
    BeatJump(usize, String, f64, EngineReply<MixerSnapshot>),
    BeginLoopRoll(usize, String, f64, EngineReply<MixerSnapshot>),
    EndLoopRoll(usize, String, EngineReply<MixerSnapshot>),
    Snapshot(EngineReply<MixerSnapshot>),
    Shutdown,
}

/// Thread-safe Tauri state that forwards bounded requests to the engine owner.
pub struct AudioService {
    commands: SyncSender<ServiceCommand>,
    actor: Mutex<Option<JoinHandle<()>>>,
    loads: [Mutex<Option<Arc<DecodeProgress>>>; 2],
}

impl AudioService {
    pub fn new(hot_cue_directory: PathBuf) -> Result<Self, String> {
        let (commands, receiver) = mpsc::sync_channel(CONTROL_QUEUE_CAPACITY);
        let (startup_sender, startup_receiver) = mpsc::sync_channel(REPLY_QUEUE_CAPACITY);
        let actor = thread::Builder::new()
            .name("sayt-audio-control".to_string())
            .spawn(move || match Engine::new() {
                Ok(engine) => {
                    let _ = startup_sender.send(Ok(()));
                    run_engine_actor(engine, HotCueStore::new(hot_cue_directory), receiver);
                }
                Err(error) => {
                    let _ = startup_sender.send(Err(error));
                }
            })
            .map_err(|error| format!("Could not start the audio control thread: {error}"))?;

        match startup_receiver.recv() {
            Ok(Ok(())) => Ok(Self {
                commands,
                actor: Mutex::new(Some(actor)),
                loads: [Mutex::new(None), Mutex::new(None)],
            }),
            Ok(Err(error)) => {
                let _ = actor.join();
                Err(error)
            }
            Err(_) => {
                let _ = actor.join();
                Err("Audio control thread stopped during initialization".to_string())
            }
        }
    }

    pub fn list_devices(&self) -> Result<Vec<DeviceInfo>, String> {
        self.request(ServiceCommand::ListDevices)
    }

    pub fn select_device(&self, device_id: Option<&str>) -> Result<MixerSnapshot, String> {
        let device_id = device_id.map(str::to_owned);
        self.request(|reply| ServiceCommand::SelectDevice(device_id, reply))
    }

    pub fn set_playing(&self, deck: usize, playing: bool) -> Result<MixerSnapshot, String> {
        self.request(|reply| ServiceCommand::SetPlaying(deck, playing, reply))
    }

    pub fn update_jog(&self, deck: usize, source: &str, update: JogUpdate) -> Result<(), String> {
        self.request(|reply| ServiceCommand::UpdateJog(deck, source.to_owned(), update, reply))
    }

    pub fn stop_track(&self, deck: usize) -> Result<MixerSnapshot, String> {
        self.request(|reply| ServiceCommand::StopTrack(deck, reply))
    }

    pub fn stop_all(&self) -> Result<MixerSnapshot, String> {
        self.request(ServiceCommand::StopAll)
    }

    pub fn seek_track(&self, deck: usize, position: f64) -> Result<MixerSnapshot, String> {
        self.request(|reply| ServiceCommand::SeekTrack(deck, position, reply))
    }

    pub fn set_pitch(
        &self,
        deck: usize,
        source_track_id: &str,
        percent: f32,
    ) -> Result<MixerSnapshot, String> {
        self.request(|reply| {
            ServiceCommand::SetPitch(deck, source_track_id.to_owned(), percent, reply)
        })
    }

    pub fn set_color_filter(&self, deck: usize, amount: f32) -> Result<MixerSnapshot, String> {
        self.request(|reply| ServiceCommand::SetColorFilter(deck, amount, reply))
    }

    pub fn sync_deck(
        &self,
        deck: usize,
        source: &str,
        reference: &str,
    ) -> Result<MixerSnapshot, String> {
        self.request(|reply| {
            ServiceCommand::SyncDeck(deck, source.to_owned(), reference.to_owned(), reply)
        })
    }

    pub fn set_deck_control(
        &self,
        deck: usize,
        gain: Option<f32>,
        low: Option<f32>,
        mid: Option<f32>,
        high: Option<f32>,
    ) -> Result<MixerSnapshot, String> {
        self.request(|reply| ServiceCommand::SetDeckControl(deck, gain, low, mid, high, reply))
    }

    pub fn set_mixer(
        &self,
        master: Option<f32>,
        crossfader: Option<f32>,
    ) -> Result<MixerSnapshot, String> {
        self.request(|reply| ServiceCommand::SetMixer(master, crossfader, reply))
    }

    pub fn load_track(&self, deck: usize, path: &Path) -> Result<MixerSnapshot, String> {
        self.load_local(deck, path, None)
    }

    fn load_local(
        &self,
        deck: usize,
        path: &Path,
        position: Option<PreparedPosition>,
    ) -> Result<MixerSnapshot, String> {
        let slot = self
            .loads
            .get(deck)
            .ok_or_else(|| "Invalid deck".to_string())?;
        let progress = Arc::new(DecodeProgress::default());
        {
            let mut current = slot
                .lock()
                .map_err(|_| "Could not access track loading".to_string())?;
            if current.is_some() {
                return Err("This deck is already loading a track".to_string());
            }
            *current = Some(Arc::clone(&progress));
        }
        let result = Engine::prepare_local_track(path, &progress).and_then(|track| {
            self.request(|reply| {
                ServiceCommand::InstallLocal(deck, track, Arc::clone(&progress), position, reply)
            })
        });
        if let Ok(mut current) = slot.lock() {
            *current = None;
        }
        result
    }

    pub fn load_progress(&self, deck: usize) -> Result<Option<DecodeProgressSnapshot>, String> {
        let slot = self
            .loads
            .get(deck)
            .ok_or_else(|| "Invalid deck".to_string())?;
        let current = slot
            .lock()
            .map_err(|_| "Could not access track loading".to_string())?;
        Ok(current.as_ref().map(|progress| progress.snapshot()))
    }

    pub fn cancel_load(&self, deck: usize) -> Result<(), String> {
        let slot = self
            .loads
            .get(deck)
            .ok_or_else(|| "Invalid deck".to_string())?;
        let current = slot
            .lock()
            .map_err(|_| "Could not access track loading".to_string())?;
        if let Some(progress) = current.as_ref() {
            progress.cancel();
        }
        Ok(())
    }

    pub fn load_provider_track(
        &self,
        deck: usize,
        provider_id: &str,
        track_id: &str,
        title: &str,
        creator: &str,
        duration_ms: Option<u64>,
    ) -> Result<MixerSnapshot, String> {
        let provider_id = provider_id.to_owned();
        let track_id = track_id.to_owned();
        let title = title.to_owned();
        let creator = creator.to_owned();
        self.request(|reply| {
            ServiceCommand::LoadProviderTrack(
                deck,
                provider_id,
                track_id,
                title,
                creator,
                duration_ms,
                reply,
            )
        })
    }

    pub fn load_prepared_track(
        &self,
        deck: usize,
        path: &Path,
        position: PreparedPosition,
    ) -> Result<MixerSnapshot, String> {
        self.load_local(deck, path, Some(position))
    }

    pub fn set_hot_cue(
        &self,
        deck: usize,
        slot: usize,
        source_track_id: &str,
    ) -> Result<MixerSnapshot, String> {
        let source_track_id = source_track_id.to_string();
        self.request(|reply| ServiceCommand::SetHotCue(deck, slot, source_track_id, reply))
    }

    pub fn trigger_hot_cue(
        &self,
        deck: usize,
        slot: usize,
        source_track_id: &str,
    ) -> Result<MixerSnapshot, String> {
        let source_track_id = source_track_id.to_string();
        self.request(|reply| ServiceCommand::TriggerHotCue(deck, slot, source_track_id, reply))
    }

    pub fn clear_hot_cue(
        &self,
        deck: usize,
        slot: usize,
        source_track_id: &str,
    ) -> Result<MixerSnapshot, String> {
        let source_track_id = source_track_id.to_string();
        self.request(|reply| ServiceCommand::ClearHotCue(deck, slot, source_track_id, reply))
    }

    pub fn rename_hot_cue(
        &self,
        deck: usize,
        slot: usize,
        source_track_id: &str,
        name: String,
    ) -> Result<MixerSnapshot, String> {
        let source_track_id = source_track_id.to_string();
        self.request(|reply| ServiceCommand::RenameHotCue(deck, slot, source_track_id, name, reply))
    }

    pub fn set_hot_cue_color(
        &self,
        deck: usize,
        slot: usize,
        source_track_id: &str,
        color: HotCueColor,
    ) -> Result<MixerSnapshot, String> {
        let source_track_id = source_track_id.to_string();
        self.request(|reply| {
            ServiceCommand::SetHotCueColor(deck, slot, source_track_id, color, reply)
        })
    }

    pub fn set_loop_in(&self, deck: usize, source_track_id: &str) -> Result<MixerSnapshot, String> {
        let source_track_id = source_track_id.to_string();
        self.request(|reply| ServiceCommand::SetLoopIn(deck, source_track_id, reply))
    }

    pub fn set_loop_out(
        &self,
        deck: usize,
        source_track_id: &str,
    ) -> Result<MixerSnapshot, String> {
        let source_track_id = source_track_id.to_string();
        self.request(|reply| ServiceCommand::SetLoopOut(deck, source_track_id, reply))
    }

    pub fn set_loop_size(
        &self,
        deck: usize,
        source_track_id: &str,
        size_seconds: f64,
    ) -> Result<MixerSnapshot, String> {
        let source_track_id = source_track_id.to_string();
        self.request(|reply| {
            ServiceCommand::SetLoopSize(deck, source_track_id, size_seconds, reply)
        })
    }

    pub fn release_loop(
        &self,
        deck: usize,
        source_track_id: &str,
    ) -> Result<MixerSnapshot, String> {
        let source_track_id = source_track_id.to_string();
        self.request(|reply| ServiceCommand::ReleaseLoop(deck, source_track_id, reply))
    }

    pub fn set_manual_bpm(
        &self,
        deck: usize,
        source_track_id: &str,
        bpm: f64,
    ) -> Result<MixerSnapshot, String> {
        let source_track_id = source_track_id.to_string();
        self.request(|reply| ServiceCommand::SetManualBpm(deck, source_track_id, bpm, reply))
    }

    pub fn beat_jump(
        &self,
        deck: usize,
        source_track_id: &str,
        beats: f64,
    ) -> Result<MixerSnapshot, String> {
        let source_track_id = source_track_id.to_string();
        self.request(|reply| ServiceCommand::BeatJump(deck, source_track_id, beats, reply))
    }

    pub fn begin_loop_roll(
        &self,
        deck: usize,
        source_track_id: &str,
        beats: f64,
    ) -> Result<MixerSnapshot, String> {
        let source_track_id = source_track_id.to_string();
        self.request(|reply| ServiceCommand::BeginLoopRoll(deck, source_track_id, beats, reply))
    }

    pub fn end_loop_roll(
        &self,
        deck: usize,
        source_track_id: &str,
    ) -> Result<MixerSnapshot, String> {
        let source_track_id = source_track_id.to_string();
        self.request(|reply| ServiceCommand::EndLoopRoll(deck, source_track_id, reply))
    }

    pub fn snapshot(&self) -> Result<MixerSnapshot, String> {
        self.request(ServiceCommand::Snapshot)
    }

    fn request<T>(
        &self,
        create_command: impl FnOnce(EngineReply<T>) -> ServiceCommand,
    ) -> Result<T, String>
    where
        T: Send + 'static,
    {
        let (reply_sender, reply_receiver) = mpsc::sync_channel(REPLY_QUEUE_CAPACITY);
        match self.commands.try_send(create_command(reply_sender)) {
            Ok(()) => {}
            Err(TrySendError::Full(_)) => {
                return Err(
                    "Audio engine command queue is busy; try the control again shortly".to_string(),
                );
            }
            Err(TrySendError::Disconnected(_)) => {
                return Err("Audio engine control thread is unavailable".to_string());
            }
        }
        reply_receiver
            .recv()
            .map_err(|_| "Audio engine stopped before completing the command".to_string())?
    }
}

impl Drop for AudioService {
    fn drop(&mut self) {
        let _ = self.commands.send(ServiceCommand::Shutdown);
        let actor = match self.actor.get_mut() {
            Ok(actor) => actor.take(),
            Err(poisoned) => poisoned.into_inner().take(),
        };
        if let Some(actor) = actor {
            let _ = actor.join();
        }
    }
}

fn run_engine_actor(
    mut engine: Engine,
    hot_cue_store: HotCueStore,
    commands: Receiver<ServiceCommand>,
) {
    while let Ok(command) = commands.recv() {
        match command {
            ServiceCommand::ListDevices(reply) => reply_with(reply, engine.devices()),
            ServiceCommand::SelectDevice(device_id, reply) => {
                reply_with(reply, engine.select_device(device_id.as_deref()));
            }
            ServiceCommand::SetPlaying(deck, playing, reply) => {
                reply_with(reply, engine.set_playing(deck, playing));
            }
            ServiceCommand::UpdateJog(deck, source, update, reply) => {
                reply_with(reply, engine.update_jog(deck, &source, update));
            }
            ServiceCommand::StopTrack(deck, reply) => reply_with(reply, engine.stop(deck)),
            ServiceCommand::StopAll(reply) => {
                let first = engine.stop(0);
                let second = engine.stop(1);
                let stopped = match (first, second) {
                    (Ok(_), Ok(snapshot)) => Ok(snapshot),
                    (Err(error), Ok(_)) => Err(format!("Deck A could not stop: {error}")),
                    (Ok(_), Err(error)) => Err(format!("Deck B could not stop: {error}")),
                    (Err(first), Err(second)) => Err(format!(
                        "Neither deck could stop. Deck A: {first}. Deck B: {second}"
                    )),
                };
                reply_with(reply, stopped);
            }
            ServiceCommand::SeekTrack(deck, position, reply) => {
                reply_with(reply, engine.seek(deck, position));
            }
            ServiceCommand::SetPitch(deck, source_track_id, percent, reply) => {
                reply_with(reply, engine.set_pitch(deck, &source_track_id, percent));
            }
            ServiceCommand::SetColorFilter(deck, amount, reply) => {
                reply_with(reply, engine.set_color_filter(deck, amount));
            }
            ServiceCommand::SyncDeck(deck, source, reference, reply) => {
                reply_with(reply, engine.sync_deck(deck, &source, &reference));
            }
            ServiceCommand::SetDeckControl(deck, gain, low, mid, high, reply) => {
                reply_with(reply, engine.set_control(deck, gain, low, mid, high));
            }
            ServiceCommand::SetMixer(master, crossfader, reply) => {
                reply_with(reply, engine.set_mixer(master, crossfader));
            }
            ServiceCommand::InstallLocal(deck, track, progress, position, reply) => {
                let loaded = engine
                    .install_local_track(deck, track, &progress)
                    .and_then(|snapshot| {
                        apply_loaded_cues(&mut engine, &hot_cue_store, deck, snapshot)
                    })
                    .and_then(|snapshot| match position {
                        Some(position) => {
                            apply_prepared_position(&mut engine, deck, snapshot, position)
                        }
                        None => Ok(snapshot),
                    });
                reply_with(reply, loaded);
            }
            ServiceCommand::LoadProviderTrack(
                deck,
                provider_id,
                track_id,
                title,
                creator,
                duration_ms,
                reply,
            ) => {
                reply_with(
                    reply,
                    engine.load_provider_track(
                        deck,
                        &provider_id,
                        &track_id,
                        &title,
                        &creator,
                        duration_ms,
                    ),
                );
            }
            ServiceCommand::SetHotCue(deck, slot, source_track_id, reply) => {
                reply_with(
                    reply,
                    mutate_hot_cues(
                        &mut engine,
                        &hot_cue_store,
                        deck,
                        slot,
                        &source_track_id,
                        |slots, cue_position, duration| {
                            let existing = slots[slot].clone();
                            let mut cue =
                                existing.unwrap_or_else(|| default_hot_cue(slot, cue_position));
                            cue.position_seconds = cue_position;
                            validate_hot_cue(slot, &cue, duration)?;
                            slots[slot] = Some(cue);
                            Ok(())
                        },
                    ),
                );
            }
            ServiceCommand::TriggerHotCue(deck, slot, source_track_id, reply) => {
                reply_with(reply, engine.trigger_hot_cue(deck, slot, &source_track_id));
            }
            ServiceCommand::ClearHotCue(deck, slot, source_track_id, reply) => {
                reply_with(
                    reply,
                    mutate_hot_cues(
                        &mut engine,
                        &hot_cue_store,
                        deck,
                        slot,
                        &source_track_id,
                        |slots, _, _| {
                            slots[slot] = None;
                            Ok(())
                        },
                    ),
                );
            }
            ServiceCommand::RenameHotCue(deck, slot, source_track_id, name, reply) => {
                reply_with(
                    reply,
                    mutate_hot_cues(
                        &mut engine,
                        &hot_cue_store,
                        deck,
                        slot,
                        &source_track_id,
                        |slots, _, duration| {
                            let Some(cue) = slots[slot].as_mut() else {
                                return Err("Set this hot cue before editing its name".to_string());
                            };
                            cue.name = name.trim().to_string();
                            validate_hot_cue(slot, cue, duration)
                        },
                    ),
                );
            }
            ServiceCommand::SetHotCueColor(deck, slot, source_track_id, color, reply) => {
                reply_with(
                    reply,
                    mutate_hot_cues(
                        &mut engine,
                        &hot_cue_store,
                        deck,
                        slot,
                        &source_track_id,
                        |slots, _, duration| {
                            let Some(cue) = slots[slot].as_mut() else {
                                return Err(
                                    "Set this hot cue before changing its color".to_string()
                                );
                            };
                            cue.color = color;
                            validate_hot_cue(slot, cue, duration)
                        },
                    ),
                );
            }
            ServiceCommand::SetLoopIn(deck, source_track_id, reply) => {
                reply_with(reply, engine.set_loop_in(deck, &source_track_id));
            }
            ServiceCommand::SetLoopOut(deck, source_track_id, reply) => {
                reply_with(reply, engine.set_loop_out(deck, &source_track_id));
            }
            ServiceCommand::SetLoopSize(deck, source_track_id, size_seconds, reply) => {
                reply_with(
                    reply,
                    engine.set_loop_size(deck, &source_track_id, size_seconds),
                );
            }
            ServiceCommand::ReleaseLoop(deck, source_track_id, reply) => {
                reply_with(reply, engine.release_loop(deck, &source_track_id));
            }
            ServiceCommand::SetManualBpm(deck, source_track_id, bpm, reply) => {
                reply_with(reply, engine.set_manual_bpm(deck, &source_track_id, bpm));
            }
            ServiceCommand::BeatJump(deck, source_track_id, beats, reply) => {
                reply_with(reply, engine.beat_jump(deck, &source_track_id, beats));
            }
            ServiceCommand::BeginLoopRoll(deck, source_track_id, beats, reply) => {
                reply_with(reply, engine.begin_loop_roll(deck, &source_track_id, beats));
            }
            ServiceCommand::EndLoopRoll(deck, source_track_id, reply) => {
                reply_with(reply, engine.end_loop_roll(deck, &source_track_id));
            }
            ServiceCommand::Snapshot(reply) => reply_with(reply, Ok(engine.snapshot())),
            ServiceCommand::Shutdown => break,
        }
    }
}

fn apply_loaded_cues(
    engine: &mut Engine,
    store: &HotCueStore,
    deck: usize,
    loaded_snapshot: MixerSnapshot,
) -> Result<MixerSnapshot, String> {
    let loaded_deck = deck_snapshot(&loaded_snapshot, deck)?;
    if loaded_deck
        .capabilities
        .as_ref()
        .is_some_and(|capabilities| !capabilities.can_cue)
    {
        return Ok(loaded_snapshot);
    }
    let source_track_id = loaded_deck
        .source_track_id
        .as_deref()
        .ok_or_else(|| "The loaded WAV has no source identity for hot cues".to_string())?;
    let cues = match store.load(source_track_id, loaded_deck.duration_seconds) {
        Ok(cues) => cues,
        Err(warning) => {
            tracing::warn!(
                component = "hot-cue-store",
                check = "load_source_cues",
                source_track_id,
                "Saved hot cues could not be loaded; starting this deck with empty cue slots"
            );
            HotCueLoad {
                slots: empty_hot_cue_slots(),
                warning: Some(warning),
            }
        }
    };

    let deck_ids = [
        loaded_snapshot.deck_a.source_track_id.as_deref(),
        loaded_snapshot.deck_b.source_track_id.as_deref(),
    ];
    for (target_deck, target_id) in deck_ids.into_iter().enumerate() {
        if target_id == Some(source_track_id) {
            engine.set_hot_cues(
                target_deck,
                source_track_id,
                cues.slots.clone(),
                cues.warning.clone(),
            )?;
        }
    }
    Ok(engine.snapshot())
}

fn apply_prepared_position(
    engine: &mut Engine,
    deck: usize,
    loaded: MixerSnapshot,
    position: PreparedPosition,
) -> Result<MixerSnapshot, String> {
    let loaded_deck = deck_snapshot(&loaded, deck)?;
    let source_id = loaded_deck
        .source_track_id
        .as_deref()
        .ok_or_else(|| "The loaded track has no source identity.".to_string())?;
    let duration = loaded_deck.duration_seconds;
    match position {
        PreparedPosition::Cue(seconds) => {
            if !seconds.is_finite() || seconds < 0.0 || seconds > duration {
                return Err("The saved cue is outside the loaded track.".to_string());
            }
            engine.seek(deck, seconds)
        }
        PreparedPosition::Loop { start, end } => {
            sayt_engine::validate_manual_loop(start, end, duration)?;
            engine.seek(deck, start)?;
            engine.set_loop_region(deck, source_id, start, end)
        }
    }
}

fn mutate_hot_cues(
    engine: &mut Engine,
    store: &HotCueStore,
    deck: usize,
    slot: usize,
    expected_source_track_id: &str,
    mutation: impl FnOnce(&mut HotCueSlots, f64, f64) -> Result<(), String>,
) -> Result<MixerSnapshot, String> {
    if slot >= HOT_CUE_SLOT_COUNT {
        return Err(format!(
            "Hot cue slot must be between 1 and {HOT_CUE_SLOT_COUNT}"
        ));
    }
    let snapshot = engine.snapshot();
    let deck_state = deck_snapshot(&snapshot, deck)?;
    let source_track_id = deck_state
        .source_track_id
        .as_deref()
        .ok_or_else(|| "Load audio into this deck before editing hot cues".to_string())?;
    if source_track_id != expected_source_track_id {
        return Err("This deck changed tracks. Select the hot cue again.".to_string());
    }

    let mut slots = deck_state.hot_cues.clone();
    mutation(
        &mut slots,
        deck_state.position_seconds,
        deck_state.duration_seconds,
    )?;
    validate_hot_cue_slots(&slots, deck_state.duration_seconds)?;
    store.save(source_track_id, deck_state.duration_seconds, &slots)?;

    let track_ids = [
        snapshot.deck_a.source_track_id.as_deref(),
        snapshot.deck_b.source_track_id.as_deref(),
    ];
    for (target_deck, track_id) in track_ids.into_iter().enumerate() {
        if track_id == Some(source_track_id) {
            engine.set_hot_cues(target_deck, source_track_id, slots.clone(), None)?;
        }
    }
    Ok(engine.snapshot())
}

fn deck_snapshot(
    snapshot: &MixerSnapshot,
    deck: usize,
) -> Result<&sayt_engine::DeckSnapshot, String> {
    match deck {
        0 => Ok(&snapshot.deck_a),
        1 => Ok(&snapshot.deck_b),
        _ => Err("Deck index must be 0 or 1".to_string()),
    }
}

fn reply_with<T>(reply: EngineReply<T>, result: Result<T, String>) {
    let _ = reply.send(result);
}

#[cfg(test)]
mod tests {
    use super::AudioService;

    #[test]
    fn actor_keeps_offline_controls_and_requires_output_for_playback() {
        let service = AudioService::new(std::env::temp_dir().join("sayt-hot-cues-actor-test"))
            .expect("audio control actor starts");
        let initial = service.snapshot().expect("initial engine snapshot");
        assert_eq!(initial.crossfader, 0.5);

        let changed = service
            .set_mixer(Some(0.6), Some(0.25))
            .expect("mixer settings can be prepared without an output device");
        assert_eq!(changed.master_volume, 0.6);
        assert_eq!(changed.crossfader, 0.25);
        assert!(changed.selected_device.is_none());
        let error = service
            .set_playing(0, true)
            .expect_err("playback requires an output device");
        assert!(error.contains("Select an audio output device"));

        let after_error = service.snapshot().expect("snapshot after rejected control");
        assert_eq!(after_error.master_volume, 0.6);
        assert_eq!(after_error.crossfader, 0.25);
    }

    #[test]
    fn actor_reports_unloaded_and_stale_hot_cue_actions_without_claiming_success() {
        let storage = std::env::temp_dir().join(format!(
            "sayt-hot-cues-actor-unloaded-{}",
            std::process::id()
        ));
        let service = AudioService::new(storage).expect("audio control actor starts");
        let error = service
            .trigger_hot_cue(
                0,
                0,
                "sha256:0000000000000000000000000000000000000000000000000000000000000000",
            )
            .expect_err("an unloaded deck cannot trigger a cue");
        assert!(error.contains("Load audio"));
        let error = service
            .set_hot_cue(
                2,
                0,
                "sha256:0000000000000000000000000000000000000000000000000000000000000000",
            )
            .expect_err("invalid deck index must be rejected");
        assert!(error.contains("Deck index"));
    }

    #[test]
    fn actor_rejects_manual_loop_actions_without_a_loaded_track() {
        let storage =
            std::env::temp_dir().join(format!("sayt-manual-loop-actor-{}", std::process::id()));
        let service = AudioService::new(storage).expect("audio control actor starts");
        let source_track_id =
            "sha256:0000000000000000000000000000000000000000000000000000000000000000";

        assert!(service
            .set_loop_in(0, source_track_id)
            .expect_err("an unloaded deck cannot set Loop In")
            .contains("Load audio"));
        assert!(service
            .set_loop_out(0, source_track_id)
            .expect_err("an unloaded deck cannot set Loop Out")
            .contains("Load audio"));
        assert!(service
            .set_loop_size(0, source_track_id, 0.5)
            .expect_err("an unloaded deck cannot activate a sized loop")
            .contains("Load audio"));
        assert!(service
            .release_loop(0, source_track_id)
            .expect_err("an unloaded deck cannot release a loop")
            .contains("Load audio"));
        assert!(service
            .set_loop_size(2, source_track_id, 0.5)
            .expect_err("invalid decks must be rejected")
            .contains("Deck index"));
    }
}
