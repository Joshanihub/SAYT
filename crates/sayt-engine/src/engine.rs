//! Device lifecycle, command handling, transport state, and audio callback.

use std::{
    path::Path,
    sync::{
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
        Arc,
    },
};

use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    FromSample, Sample, SizedSample,
};
use rtrb::{Consumer, Producer, PushError, RingBuffer};
use serde::{Deserialize, Serialize};

use crate::{
    beat_performance::{
        beat_duration_seconds, validate_beat_jump_size, validate_loop_roll_region,
        validate_loop_roll_size, validate_manual_bpm,
    },
    decode_progress::DecodeProgress,
    decoder::{
        decode_local_mp3, decode_track_with_progress, open_stream_track, StereoFrame, Track,
    },
    dsp::{ColorFilter, ColorFilterCoefficients, EqBank, EqCoefficients},
    hot_cue::{empty_hot_cue_slots, validate_hot_cue_slots, HotCueSlots},
    jog::{JogMailbox, JogMode, JogUpdate},
    manual_loop::{validate_manual_loop, DEFAULT_MANUAL_LOOP_SIZE_SECONDS},
    provider::ProviderRegistry,
    stream::{StreamSample, StreamState},
};

const AUDIO_COMMAND_CAPACITY: usize = 64;
const RETIRED_TRACK_CAPACITY: usize = 128;
const MAX_COMMANDS_PER_CALLBACK: usize = 16;
const METER_DECAY_PER_CALLBACK: f32 = 0.92;
const MAX_PITCH_PERCENT: f32 = 16.0;
const PITCH_SMOOTHING_SECONDS: f64 = 0.01;
const JOG_WATCHDOG_SECONDS: f64 = 0.5;
const JOG_TRANSITION_SECONDS: f64 = 0.003;
const MAX_SCRATCH_RATE: f64 = 8.0;

type OpenedStream = (
    cpal::Stream,
    Producer<AudioCommand>,
    Consumer<Arc<Track>>,
    u32,
);

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeckSourceKind {
    LocalPcmWav,
    LocalMp3,
    AudiusStream,
    ProviderStream,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeckCapabilities {
    pub source_kind: DeckSourceKind,
    pub can_play: bool,
    pub can_seek: bool,
    pub can_jog: bool,
    pub can_scratch: bool,
    pub can_pitch: bool,
    pub can_time_stretch: bool,
    pub can_cue: bool,
    pub can_loop: bool,
    pub duration_known: bool,
}

impl DeckCapabilities {
    fn local_mp3(seekable: bool) -> Self {
        Self {
            source_kind: DeckSourceKind::LocalMp3,
            can_play: true,
            can_seek: seekable,
            can_jog: seekable,
            can_scratch: seekable,
            can_pitch: true,
            can_time_stretch: false,
            can_cue: seekable,
            can_loop: seekable,
            duration_known: seekable,
        }
    }

    fn local_pcm_wav() -> Self {
        Self {
            source_kind: DeckSourceKind::LocalPcmWav,
            can_play: true,
            can_seek: true,
            can_jog: true,
            can_scratch: true,
            can_pitch: true,
            can_time_stretch: false,
            can_cue: true,
            can_loop: true,
            duration_known: true,
        }
    }

    pub(crate) fn provider_stream(duration_known: bool) -> Self {
        Self {
            source_kind: DeckSourceKind::ProviderStream,
            can_play: true,
            can_seek: false,
            can_jog: false,
            can_scratch: false,
            can_pitch: true,
            can_time_stretch: false,
            can_cue: false,
            can_loop: false,
            duration_known,
        }
    }

    pub(crate) fn audius_stream(duration_known: bool) -> Self {
        Self {
            source_kind: DeckSourceKind::AudiusStream,
            ..Self::provider_stream(duration_known)
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct DeckSnapshot {
    pub loaded: bool,
    pub filename: String,
    pub source_track_id: Option<String>,
    pub track_generation: u64,
    pub duration_seconds: f64,
    pub position_seconds: f64,
    pub playing: bool,
    pub sample_rate: u32,
    pub channels: u16,
    pub gain: f32,
    pub low: f32,
    pub mid: f32,
    pub high: f32,
    pub color_filter: f32,
    pub waveform: Vec<f32>,
    pub hot_cues: HotCueSlots,
    pub hot_cue_warning: Option<String>,
    pub active_hot_cue_slot: Option<usize>,
    pub loop_in_seconds: Option<f64>,
    pub loop_out_seconds: Option<f64>,
    pub loop_size_seconds: f64,
    pub loop_active: bool,
    pub loop_release_pending: bool,
    pub manual_bpm: Option<f64>,
    pub loop_roll_active: bool,
    pub pitch_percent: f32,
    pub capabilities: Option<DeckCapabilities>,
    pub stream_state: Option<StreamState>,
    pub stream_error: Option<String>,
    pub source_provider: Option<String>,
    pub source_licensor: Option<String>,
    pub source_copyright_line: Option<String>,
    pub source_url: Option<String>,
    pub source_license_notice: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct MixerSnapshot {
    pub deck_a: DeckSnapshot,
    pub deck_b: DeckSnapshot,
    pub master_volume: f32,
    pub crossfader: f32,
    pub master_meter: f32,
    pub selected_device: Option<String>,
    pub output_error: bool,
}

#[derive(Clone)]
struct DeckSettings {
    track: Option<Arc<Track>>,
    generation: u64,
    position_seconds: f64,
    playing: bool,
    gain: f32,
    low: f32,
    mid: f32,
    high: f32,
    color_filter: f32,
    hot_cues: HotCueSlots,
    hot_cue_warning: Option<String>,
    active_hot_cue_slot: Option<usize>,
    loop_in_seconds: Option<f64>,
    loop_out_seconds: Option<f64>,
    loop_size_seconds: f64,
    loop_active: bool,
    loop_release_pending: bool,
    manual_bpm: Option<f64>,
    pitch_percent: f32,
}

impl Default for DeckSettings {
    fn default() -> Self {
        Self {
            track: None,
            generation: 0,
            position_seconds: 0.0,
            playing: false,
            gain: 1.0,
            low: 0.0,
            mid: 0.0,
            high: 0.0,
            color_filter: 0.0,
            hot_cues: empty_hot_cue_slots(),
            hot_cue_warning: None,
            active_hot_cue_slot: None,
            loop_in_seconds: None,
            loop_out_seconds: None,
            loop_size_seconds: DEFAULT_MANUAL_LOOP_SIZE_SECONDS,
            loop_active: false,
            loop_release_pending: false,
            manual_bpm: None,
            pitch_percent: 0.0,
        }
    }
}

impl DeckSettings {
    fn reset_for_new_track(&mut self) {
        self.position_seconds = 0.0;
        self.playing = false;
        self.hot_cues = empty_hot_cue_slots();
        self.hot_cue_warning = None;
        self.active_hot_cue_slot = None;
        self.loop_in_seconds = None;
        self.loop_out_seconds = None;
        self.loop_size_seconds = DEFAULT_MANUAL_LOOP_SIZE_SECONDS;
        self.loop_active = false;
        self.loop_release_pending = false;
        self.manual_bpm = None;
        self.pitch_percent = 0.0;
    }
}

struct EngineSettings {
    decks: [DeckSettings; 2],
    master_volume: f32,
    crossfader: f32,
}

impl Default for EngineSettings {
    fn default() -> Self {
        Self {
            decks: std::array::from_fn(|_| DeckSettings::default()),
            master_volume: 0.8,
            crossfader: 0.5,
        }
    }
}

pub struct Engine {
    settings: EngineSettings,
    output_sample_rate: u32,
    command_sender: Option<Producer<AudioCommand>>,
    retired_tracks: Option<Consumer<Arc<Track>>>,
    stream: Option<cpal::Stream>,
    selected_device: Option<String>,
    telemetry: Arc<Telemetry>,
    last_jog_requests: [(u64, u64, u64, bool); 2],
}

/// Decoded local audio awaiting installation into a deck.
pub struct PreparedLocalTrack(Track);

impl Engine {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            settings: EngineSettings::default(),
            output_sample_rate: 48_000,
            command_sender: None,
            retired_tracks: None,
            stream: None,
            selected_device: None,
            telemetry: Arc::new(Telemetry::default()),
            last_jog_requests: [(0, 0, 0, false); 2],
        })
    }

    pub fn devices(&self) -> Result<Vec<DeviceInfo>, String> {
        enumerate_devices()
    }

    pub fn select_device(&mut self, device_id: Option<&str>) -> Result<MixerSnapshot, String> {
        let requested_id = device_id.unwrap_or("default");
        if self.selected_device.as_deref() == Some(requested_id)
            && !self.telemetry.output_error.load(Ordering::Acquire)
        {
            return Ok(self.snapshot());
        }

        self.drain_retired_tracks();
        let previous_stream = self.stream.take();
        let pause_error = if let Some(stream) = &previous_stream {
            let error = stream.pause().err();
            self.capture_playback_position();
            error.map(|error| {
                tracing::warn!(
                    component = "audio-engine",
                    check = "pause_current_output_stream",
                    error = %error,
                    "Could not pause the current output stream before switching devices"
                );
                format!("Could not pause the current output device: {error}")
            })
        } else {
            None
        };

        let opened = attempt_output_replacement(
            previous_stream,
            pause_error,
            || self.open_stream(requested_id),
            |stream| {
                stream
                    .play()
                    .map_err(|error| format!("Could not resume the current output device: {error}"))
            },
        );
        match opened {
            Ok((stream, command_sender, retired_tracks, sample_rate)) => {
                self.stream = Some(stream);
                self.command_sender = Some(command_sender);
                self.retired_tracks = Some(retired_tracks);
                self.output_sample_rate = sample_rate;
                self.selected_device = Some(requested_id.to_string());
                for loop_roll_active in &self.telemetry.loop_roll_active {
                    loop_roll_active.store(false, Ordering::Release);
                }
                self.telemetry.output_error.store(false, Ordering::Release);
                self.telemetry
                    .failure_logged
                    .store(false, Ordering::Release);
                Ok(self.snapshot())
            }
            Err((failure, previous_stream)) => {
                self.stream = previous_stream;
                if !failure.previous_stream_usable {
                    self.telemetry.output_error.store(true, Ordering::Release);
                    self.telemetry
                        .failure_logged
                        .store(false, Ordering::Release);
                }
                Err(failure.message)
            }
        }
    }

    pub fn load_track(&mut self, deck: usize, path: &Path) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        let progress = DecodeProgress::default();
        let track = Self::prepare_local_track(path, &progress)?;
        self.install_local_track(deck, track, &progress)
    }

    pub fn prepare_local_track(
        path: &Path,
        progress: &DecodeProgress,
    ) -> Result<PreparedLocalTrack, String> {
        let is_mp3 = path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("mp3"));
        let track = if is_mp3 {
            match decode_local_mp3(path, progress)? {
                Some(track) => track,
                None => open_stream_track(path, progress)?,
            }
        } else {
            decode_track_with_progress(path, progress)?
        };
        progress.check()?;
        Ok(PreparedLocalTrack(track))
    }

    pub fn install_local_track(
        &mut self,
        deck: usize,
        track: PreparedLocalTrack,
        progress: &DecodeProgress,
    ) -> Result<MixerSnapshot, String> {
        progress.check()?;
        self.install_track(deck, Arc::new(track.0))
    }

    /// Loads an authorised provider stream into the existing deck and mixer.
    /// The provider owns only its network/decoder workers, never a second player.
    pub fn load_provider_track(
        &mut self,
        deck: usize,
        provider_id: &str,
        track_id: &str,
        title: &str,
        creator: &str,
        duration_ms: Option<u64>,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        let title = title.trim();
        let creator = creator.trim();
        if title.is_empty() || title.len() > 512 || creator.len() > 256 {
            return Err("Provider track metadata is invalid.".into());
        }
        let stream = ProviderRegistry.open(provider_id, track_id)?;
        let filename = if creator.is_empty() {
            title.to_string()
        } else {
            format!("{title} — {creator}")
        };
        let track = Arc::new(Track {
            frames: Arc::from(Vec::<StereoFrame>::new()),
            disk: None,
            sample_rate: 48_000,
            channels: 2,
            duration_seconds: duration_ms
                .map(|milliseconds| milliseconds as f64 / 1000.0)
                .filter(|seconds| seconds.is_finite() && *seconds > 0.0 && *seconds <= 86_400.0)
                .unwrap_or(0.0),
            filename,
            source_track_id: format!("{provider_id}:{track_id}"),
            waveform: Arc::from(Vec::<f32>::new()),
            stream: Some(stream),
            local_mp3: false,
        });
        self.install_track(deck, track)
    }

    fn install_track(&mut self, deck: usize, track: Arc<Track>) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        let generation = self.settings.decks[deck].generation.wrapping_add(1);
        if self.command_sender.is_some() {
            self.enqueue(AudioCommand::LoadTrack {
                deck,
                generation,
                track: Arc::clone(&track),
            })?;
        }
        let settings = &mut self.settings.decks[deck];
        if let Some(stream) = settings
            .track
            .as_ref()
            .and_then(|track| track.stream.as_ref())
        {
            stream.cancel();
        }
        settings.track = Some(track);
        settings.generation = generation;
        settings.reset_for_new_track();
        Ok(self.snapshot())
    }

    pub fn set_playing(&mut self, deck: usize, playing: bool) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        self.ensure_output_selected()?;
        if playing {
            let restart = self.settings.decks[deck].track.as_ref().and_then(|track| {
                let stream = track.stream.as_ref()?;
                matches!(
                    stream.state(),
                    StreamState::Cancelled | StreamState::Ended | StreamState::Failed
                )
                .then(|| (Arc::clone(track), stream.reopen()))
            });
            if let Some((old_track, reopened)) = restart {
                let stream = reopened?;
                let replacement = Arc::new(Track {
                    frames: Arc::clone(&old_track.frames),
                    disk: old_track.disk.clone(),
                    sample_rate: old_track.sample_rate,
                    channels: old_track.channels,
                    duration_seconds: old_track.duration_seconds,
                    filename: old_track.filename.clone(),
                    source_track_id: old_track.source_track_id.clone(),
                    waveform: Arc::clone(&old_track.waveform),
                    stream: Some(stream),
                    local_mp3: old_track.local_mp3,
                });
                self.install_track(deck, replacement)?;
            }
        }
        if self.settings.decks[deck].track.is_none() && playing {
            return Err("Load an audio file before starting playback".to_string());
        }
        self.enqueue(AudioCommand::SetPlaying { deck, playing })?;
        self.settings.decks[deck].playing = playing;
        self.telemetry.playing[deck].store(playing, Ordering::Release);
        Ok(self.snapshot())
    }

    /// Publish the latest platter state without changing the transport state.
    pub fn update_jog(
        &mut self,
        deck: usize,
        source_track_id: &str,
        mut update: JogUpdate,
    ) -> Result<(), String> {
        validate_deck(deck)?;
        let settings = &self.settings.decks[deck];
        let track = settings
            .track
            .as_ref()
            .ok_or("Load a track before using the platter")?;
        if settings.generation != update.generation || track.source_track_id != source_track_id {
            return Err("The deck changed tracks. Touch the platter again.".into());
        }
        if track.stream.is_some() || track.frame_count() == 0 {
            return Err("Platter interaction requires a locally decoded, seekable track.".into());
        }
        if !update.offset_seconds.is_finite() || !update.velocity.is_finite() {
            return Err("Platter movement must be finite.".into());
        }
        let (generation, gesture, sequence, closed) = self.last_jog_requests[deck];
        if generation == update.generation
            && (update.gesture_id < gesture
                || (update.gesture_id == gesture && (closed || update.sequence <= sequence)))
        {
            return Ok(());
        }
        update.offset_seconds = update
            .offset_seconds
            .clamp(-track.duration_seconds, track.duration_seconds);
        update.velocity = update.velocity.clamp(-8.0, 8.0);
        self.last_jog_requests[deck] = (
            update.generation,
            update.gesture_id,
            update.sequence,
            !update.active,
        );
        self.telemetry.jog[deck].publish(update);
        Ok(())
    }

    pub fn stop(&mut self, deck: usize) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        self.enqueue(AudioCommand::Stop { deck })?;
        if let Some(stream) = self.settings.decks[deck]
            .track
            .as_ref()
            .and_then(|track| track.stream.as_ref())
        {
            stream.cancel();
        }
        self.settings.decks[deck].position_seconds = 0.0;
        self.settings.decks[deck].playing = false;
        self.settings.decks[deck].active_hot_cue_slot = None;
        self.settings.decks[deck].loop_active = false;
        self.settings.decks[deck].loop_release_pending = false;
        self.telemetry.loop_roll_active[deck].store(false, Ordering::Release);
        self.telemetry.loop_active[deck].store(false, Ordering::Release);
        self.telemetry.loop_release_pending[deck].store(false, Ordering::Release);
        self.telemetry.set_deck(
            deck,
            self.settings.decks[deck].generation,
            0.0,
            false,
            false,
            false,
        );
        Ok(self.snapshot())
    }

    pub fn seek(&mut self, deck: usize, position_seconds: f64) -> Result<MixerSnapshot, String> {
        self.seek_internal(deck, position_seconds, None)
    }

    /// Changes the deck's resampling rate. Pitch and tempo change together.
    pub fn set_pitch(
        &mut self,
        deck: usize,
        expected_source_track_id: &str,
        percent: f32,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        if !percent.is_finite() || percent.abs() > MAX_PITCH_PERCENT {
            return Err(format!(
                "Pitch must be between -{MAX_PITCH_PERCENT} and {MAX_PITCH_PERCENT} percent."
            ));
        }
        let settings = &self.settings.decks[deck];
        let Some(track) = &settings.track else {
            return Err("Load a track before changing pitch.".into());
        };
        if track.source_track_id != expected_source_track_id {
            return Err("This deck changed tracks. Adjust pitch again.".into());
        }
        self.enqueue(AudioCommand::SetPitch {
            deck,
            generation: settings.generation,
            rate: 1.0 + f64::from(percent) / 100.0,
        })?;
        self.settings.decks[deck].pitch_percent = percent;
        Ok(self.snapshot())
    }

    pub fn set_manual_bpm(
        &mut self,
        deck: usize,
        expected_source_track_id: &str,
        bpm: f64,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        let settings = &self.settings.decks[deck];
        let Some(track) = &settings.track else {
            return Err("Load a WAV into this deck before setting manual BPM".to_string());
        };
        if track.source_track_id != expected_source_track_id {
            return Err(
                "This deck changed tracks. Set the BPM again for the loaded track.".to_string(),
            );
        }
        validate_manual_bpm(bpm)?;
        self.settings.decks[deck].manual_bpm = Some(bpm);
        Ok(self.snapshot())
    }

    /// Aligns this deck once to the other deck's manual beat grid and effective tempo.
    pub fn sync_deck(
        &mut self,
        deck: usize,
        source_track_id: &str,
        reference_track_id: &str,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        let reference = 1 - deck;
        let target = &self.settings.decks[deck];
        let leader = &self.settings.decks[reference];
        let target_track = target
            .track
            .as_ref()
            .ok_or("Load the target deck before syncing.")?;
        let leader_track = leader
            .track
            .as_ref()
            .ok_or("Load the reference deck before syncing.")?;
        if target_track.source_track_id != source_track_id
            || leader_track.source_track_id != reference_track_id
        {
            return Err("A deck changed tracks. Try syncing again.".into());
        }
        if target_track.stream.is_some() {
            return Err("Sync requires a seekable target track.".into());
        }
        let target_bpm = target
            .manual_bpm
            .ok_or("Set the target deck's manual BPM before syncing.")?;
        let leader_bpm = leader
            .manual_bpm
            .ok_or("Set the reference deck's manual BPM before syncing.")?;
        let effective_bpm = leader_bpm * (1.0 + f64::from(leader.pitch_percent) / 100.0);
        let pitch = ((effective_bpm / target_bpm - 1.0) * 100.0) as f32;
        if !pitch.is_finite() || pitch.abs() > MAX_PITCH_PERCENT {
            return Err("The reference tempo is outside this deck's pitch range.".into());
        }
        let target_position = self.current_position_seconds(deck)?;
        let reference_position = self.current_position_seconds(reference)?;
        let beat_seconds = 60.0 / target_bpm;
        let phase = (reference_position * leader_bpm / 60.0).rem_euclid(1.0);
        let nearest_beat = (target_position / beat_seconds - phase).round();
        let last_beat = (target_track.duration_seconds / beat_seconds - phase).floor();
        if last_beat < 0.0 {
            return Err("The target track is too short for the reference beat phase.".into());
        }
        let position = (nearest_beat.clamp(0.0, last_beat) + phase) * beat_seconds;
        let generation = target.generation;
        self.enqueue(AudioCommand::SyncDeck {
            deck,
            generation,
            position,
            rate: 1.0 + f64::from(pitch) / 100.0,
        })?;
        let target = &mut self.settings.decks[deck];
        target.position_seconds = position;
        target.pitch_percent = pitch;
        target.active_hot_cue_slot = None;
        if target
            .loop_in_seconds
            .zip(target.loop_out_seconds)
            .is_some_and(|(start, end)| position < start || position >= end)
        {
            target.loop_active = false;
            target.loop_release_pending = false;
            self.telemetry.loop_active[deck].store(false, Ordering::Release);
            self.telemetry.loop_release_pending[deck].store(false, Ordering::Release);
        }
        self.telemetry.position_seconds[deck].store(position.to_bits(), Ordering::Release);
        Ok(self.snapshot())
    }

    pub fn beat_jump(
        &mut self,
        deck: usize,
        expected_source_track_id: &str,
        beats: f64,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        validate_beat_jump_size(beats)?;
        let settings = &self.settings.decks[deck];
        let Some(track) = &settings.track else {
            return Err("Load a WAV into this deck before using Beat Jump".to_string());
        };
        if track.source_track_id != expected_source_track_id {
            return Err("This deck changed tracks. Select Beat Jump again.".to_string());
        }
        let Some(bpm) = settings.manual_bpm else {
            return Err("Enter this deck's BPM before using Beat Jump".to_string());
        };
        let position_seconds = self.current_position_seconds(deck)?;
        let jump_seconds = beat_duration_seconds(bpm, beats);
        self.seek_internal(deck, position_seconds + jump_seconds, None)
    }

    pub fn begin_loop_roll(
        &mut self,
        deck: usize,
        expected_source_track_id: &str,
        beats: f64,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        validate_loop_roll_size(beats)?;
        let settings = &self.settings.decks[deck];
        let Some(track) = &settings.track else {
            return Err("Load a WAV into this deck before using Loop Roll".to_string());
        };
        if track.source_track_id != expected_source_track_id {
            return Err("This deck changed tracks. Press the Loop Roll pad again.".to_string());
        }
        let Some(bpm) = settings.manual_bpm else {
            return Err("Enter this deck's BPM before using Loop Roll".to_string());
        };
        if !self.current_playing(deck) {
            return Err("Start playback on this deck before holding Loop Roll".to_string());
        }
        let start_position_seconds = self.current_position_seconds(deck)?;
        let duration_seconds = beat_duration_seconds(bpm, beats);
        if track.stream.is_some() {
            return Err("Loop Roll is unavailable for this streaming source.".into());
        }
        validate_loop_roll_region(
            start_position_seconds,
            duration_seconds,
            track.duration_seconds,
        )?;
        self.enqueue(AudioCommand::BeginLoopRoll {
            deck,
            generation: settings.generation,
            start_position_seconds,
            duration_seconds,
        })?;
        Ok(self.snapshot())
    }

    pub fn end_loop_roll(
        &mut self,
        deck: usize,
        expected_source_track_id: &str,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        let settings = &self.settings.decks[deck];
        let Some(track) = &settings.track else {
            return Err("Load a WAV into this deck before releasing Loop Roll".to_string());
        };
        if track.source_track_id != expected_source_track_id {
            return Err("This deck changed tracks; Loop Roll release was ignored".to_string());
        }
        self.enqueue(AudioCommand::EndLoopRoll {
            deck,
            generation: settings.generation,
        })?;
        Ok(self.snapshot())
    }

    pub fn set_hot_cues(
        &mut self,
        deck: usize,
        expected_source_track_id: &str,
        hot_cues: HotCueSlots,
        warning: Option<String>,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        let settings = &self.settings.decks[deck];
        let Some(track) = &settings.track else {
            return Err("Load audio into this deck before editing hot cues".to_string());
        };
        if track.source_track_id != expected_source_track_id {
            return Err("This deck changed tracks. Select the hot cue again.".to_string());
        }
        if track.stream.is_some() {
            return Err("Hot cues are unavailable for this streaming source.".into());
        }
        validate_hot_cue_slots(&hot_cues, track.duration_seconds)?;

        let settings = &mut self.settings.decks[deck];
        settings.hot_cues = hot_cues;
        settings.hot_cue_warning = warning;
        if settings
            .active_hot_cue_slot
            .is_some_and(|slot| settings.hot_cues[slot].is_none())
        {
            settings.active_hot_cue_slot = None;
        }
        Ok(self.snapshot())
    }

    pub fn trigger_hot_cue(
        &mut self,
        deck: usize,
        slot: usize,
        expected_source_track_id: &str,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        let settings = &self.settings.decks[deck];
        let Some(track) = &settings.track else {
            return Err("Load audio into this deck before triggering a hot cue".to_string());
        };
        if track.source_track_id != expected_source_track_id {
            return Err("This deck changed tracks. Select the hot cue again.".to_string());
        }
        let Some(cue) = settings.hot_cues.get(slot).and_then(Option::as_ref) else {
            return Err("This hot cue slot is empty. Set a cue before triggering it.".to_string());
        };
        self.seek_internal(deck, cue.position_seconds, Some(slot))
    }

    pub fn set_loop_in(
        &mut self,
        deck: usize,
        expected_source_track_id: &str,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        let (generation, duration_seconds) =
            self.validate_manual_loop_track(deck, expected_source_track_id)?;
        let loop_in_seconds = self.current_position_seconds(deck)?;
        let loop_out_seconds = self.settings.decks[deck].loop_out_seconds;
        if let Some(loop_out_seconds) = loop_out_seconds {
            validate_manual_loop(loop_in_seconds, loop_out_seconds, duration_seconds)?;
            self.enqueue(AudioCommand::SetManualLoop {
                deck,
                generation,
                loop_in_seconds,
                loop_out_seconds,
            })?;
        }
        let settings = &mut self.settings.decks[deck];
        settings.loop_in_seconds = Some(loop_in_seconds);
        if let Some(loop_out_seconds) = settings.loop_out_seconds {
            settings.loop_size_seconds = loop_out_seconds - loop_in_seconds;
        }
        settings.loop_active = settings.loop_out_seconds.is_some();
        settings.loop_release_pending = false;
        self.telemetry.loop_active[deck].store(settings.loop_active, Ordering::Release);
        self.telemetry.loop_release_pending[deck].store(false, Ordering::Release);
        Ok(self.snapshot())
    }

    pub fn set_loop_out(
        &mut self,
        deck: usize,
        expected_source_track_id: &str,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        let (generation, duration_seconds) =
            self.validate_manual_loop_track(deck, expected_source_track_id)?;
        let loop_out_seconds = self.current_position_seconds(deck)?;
        let settings = &self.settings.decks[deck];
        let Some(loop_in_seconds) = settings.loop_in_seconds else {
            return Err("Set Loop In before setting Loop Out".to_string());
        };
        validate_manual_loop(loop_in_seconds, loop_out_seconds, duration_seconds)?;
        self.enqueue(AudioCommand::SetManualLoop {
            deck,
            generation,
            loop_in_seconds,
            loop_out_seconds,
        })?;
        let settings = &mut self.settings.decks[deck];
        settings.loop_out_seconds = Some(loop_out_seconds);
        settings.loop_size_seconds = loop_out_seconds - loop_in_seconds;
        settings.loop_active = true;
        settings.loop_release_pending = false;
        self.telemetry.loop_active[deck].store(true, Ordering::Release);
        self.telemetry.loop_release_pending[deck].store(false, Ordering::Release);
        Ok(self.snapshot())
    }

    pub fn set_loop_size(
        &mut self,
        deck: usize,
        expected_source_track_id: &str,
        size_seconds: f64,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        if !size_seconds.is_finite() {
            return Err("Loop size must be a finite number of seconds".to_string());
        }
        let loop_in_seconds = self.current_position_seconds(deck)?;
        let loop_out_seconds = loop_in_seconds + size_seconds;
        self.set_loop_region(
            deck,
            expected_source_track_id,
            loop_in_seconds,
            loop_out_seconds,
        )
    }

    pub fn set_loop_region(
        &mut self,
        deck: usize,
        expected_source_track_id: &str,
        loop_in_seconds: f64,
        loop_out_seconds: f64,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        let (generation, duration_seconds) =
            self.validate_manual_loop_track(deck, expected_source_track_id)?;
        validate_manual_loop(loop_in_seconds, loop_out_seconds, duration_seconds)?;
        self.enqueue(AudioCommand::SetManualLoop {
            deck,
            generation,
            loop_in_seconds,
            loop_out_seconds,
        })?;
        let settings = &mut self.settings.decks[deck];
        settings.loop_in_seconds = Some(loop_in_seconds);
        settings.loop_out_seconds = Some(loop_out_seconds);
        settings.loop_size_seconds = loop_out_seconds - loop_in_seconds;
        settings.loop_active = true;
        settings.loop_release_pending = false;
        self.telemetry.loop_active[deck].store(true, Ordering::Release);
        self.telemetry.loop_release_pending[deck].store(false, Ordering::Release);
        Ok(self.snapshot())
    }

    pub fn release_loop(
        &mut self,
        deck: usize,
        expected_source_track_id: &str,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        let (generation, _) = self.validate_manual_loop_track(deck, expected_source_track_id)?;
        let settings = &self.settings.decks[deck];
        if settings.loop_in_seconds.is_none() || settings.loop_out_seconds.is_none() {
            return Err("Set a loop region before releasing it".to_string());
        }
        let loop_active = if self.telemetry.track_generation[deck].load(Ordering::Acquire)
            == settings.generation
        {
            self.telemetry.loop_active[deck].load(Ordering::Acquire)
        } else {
            settings.loop_active
        };
        if !loop_active {
            return Err("This deck has no active loop to release".to_string());
        }
        self.enqueue(AudioCommand::ReleaseManualLoop { deck, generation })?;
        let playing = self.current_playing(deck);
        let settings = &mut self.settings.decks[deck];
        settings.loop_release_pending = playing;
        if !playing {
            settings.loop_active = false;
        }
        self.telemetry.loop_active[deck].store(settings.loop_active, Ordering::Release);
        self.telemetry.loop_release_pending[deck]
            .store(settings.loop_release_pending, Ordering::Release);
        Ok(self.snapshot())
    }

    fn seek_internal(
        &mut self,
        deck: usize,
        position_seconds: f64,
        active_hot_cue_slot: Option<usize>,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        if !position_seconds.is_finite() {
            return Err("Seek position must be a finite number of seconds".to_string());
        }
        let Some(track) = &self.settings.decks[deck].track else {
            if active_hot_cue_slot.is_some() {
                return Err("Load audio into this deck before triggering a hot cue".to_string());
            }
            self.ensure_output_selected()?;
            return Ok(self.snapshot());
        };
        if track.stream.is_some() {
            return Err("Seeking is unavailable for this streaming source.".into());
        }
        let position = position_seconds.clamp(0.0, track.duration_seconds);
        let generation = self.settings.decks[deck].generation;
        let loop_should_deactivate = self.settings.decks[deck]
            .loop_in_seconds
            .zip(self.settings.decks[deck].loop_out_seconds)
            .is_some_and(|(loop_in_seconds, loop_out_seconds)| {
                position < loop_in_seconds || position >= loop_out_seconds
            });
        self.enqueue(AudioCommand::Seek {
            deck,
            generation,
            position,
        })?;
        self.settings.decks[deck].position_seconds = position;
        self.settings.decks[deck].active_hot_cue_slot = active_hot_cue_slot;
        if loop_should_deactivate {
            self.settings.decks[deck].loop_active = false;
            self.settings.decks[deck].loop_release_pending = false;
            self.telemetry.loop_active[deck].store(false, Ordering::Release);
            self.telemetry.loop_release_pending[deck].store(false, Ordering::Release);
        }
        self.telemetry.position_seconds[deck].store(position.to_bits(), Ordering::Release);
        Ok(self.snapshot())
    }

    fn current_position_seconds(&self, deck: usize) -> Result<f64, String> {
        let settings = &self.settings.decks[deck];
        let Some(track) = &settings.track else {
            return Err("Load audio into this deck before reading its position".to_string());
        };
        let observed_generation = self.telemetry.track_generation[deck].load(Ordering::Acquire);
        let position_seconds = if observed_generation == settings.generation {
            f64::from_bits(self.telemetry.position_seconds[deck].load(Ordering::Acquire))
        } else {
            settings.position_seconds
        };
        Ok(if track.stream.is_some() {
            position_seconds.max(0.0)
        } else {
            position_seconds.clamp(0.0, track.duration_seconds)
        })
    }

    fn current_playing(&self, deck: usize) -> bool {
        let settings = &self.settings.decks[deck];
        if self.telemetry.track_generation[deck].load(Ordering::Acquire) == settings.generation {
            self.telemetry.playing[deck].load(Ordering::Acquire)
        } else {
            settings.playing
        }
    }

    fn validate_manual_loop_track(
        &self,
        deck: usize,
        expected_source_track_id: &str,
    ) -> Result<(u64, f64), String> {
        let settings = &self.settings.decks[deck];
        let Some(track) = &settings.track else {
            return Err("Load audio into this deck before using manual loops".to_string());
        };
        if track.source_track_id != expected_source_track_id {
            return Err("This deck changed tracks. Select the loop control again.".to_string());
        }
        if track.stream.is_some() {
            return Err("Loops are unavailable for this streaming source.".into());
        }
        Ok((settings.generation, track.duration_seconds))
    }

    pub fn set_control(
        &mut self,
        deck: usize,
        gain: Option<f32>,
        low: Option<f32>,
        mid: Option<f32>,
        high: Option<f32>,
    ) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        let current = &self.settings.decks[deck];
        let gain = validated_control(gain, current.gain, 0.0, 1.5, "gain")?;
        let low = validated_control(low, current.low, -12.0, 12.0, "low EQ")?;
        let mid = validated_control(mid, current.mid, -12.0, 12.0, "mid EQ")?;
        let high = validated_control(high, current.high, -12.0, 12.0, "high EQ")?;
        let coefficients = EqCoefficients::from_gains(self.output_sample_rate, low, mid, high);
        self.enqueue(AudioCommand::SetDeckControls {
            deck,
            gain,
            coefficients,
        })?;
        let settings = &mut self.settings.decks[deck];
        settings.gain = gain;
        settings.low = low;
        settings.mid = mid;
        settings.high = high;
        Ok(self.snapshot())
    }

    /// Sets the bipolar deck filter. Negative values select high-pass, positive low-pass.
    pub fn set_color_filter(&mut self, deck: usize, amount: f32) -> Result<MixerSnapshot, String> {
        validate_deck(deck)?;
        if !amount.is_finite() || !(-1.0..=1.0).contains(&amount) {
            return Err("Color filter must be between -1 and 1.".into());
        }
        let coefficients = ColorFilterCoefficients::new(self.output_sample_rate, amount);
        self.enqueue(AudioCommand::SetColorFilter { deck, coefficients })?;
        self.settings.decks[deck].color_filter = amount;
        Ok(self.snapshot())
    }

    pub fn set_mixer(
        &mut self,
        master_volume: Option<f32>,
        crossfader: Option<f32>,
    ) -> Result<MixerSnapshot, String> {
        let master_volume = validated_control(
            master_volume,
            self.settings.master_volume,
            0.0,
            1.0,
            "master volume",
        )?;
        let crossfader =
            validated_control(crossfader, self.settings.crossfader, 0.0, 1.0, "crossfader")?;
        let (deck_a_gain, deck_b_gain) = crossfader_gains(crossfader);
        self.enqueue(AudioCommand::SetMixer {
            master_volume,
            deck_a_gain,
            deck_b_gain,
        })?;
        self.settings.master_volume = master_volume;
        self.settings.crossfader = crossfader;
        Ok(self.snapshot())
    }

    pub fn snapshot(&mut self) -> MixerSnapshot {
        self.drain_retired_tracks();
        let output_error = self.telemetry.output_error.load(Ordering::Acquire);
        if output_error && !self.telemetry.failure_logged.swap(true, Ordering::AcqRel) {
            tracing::error!(
                component = "audio-engine",
                check = "cpal_output_stream",
                "Audio output stream reported a device error"
            );
        }
        let deck_a = self.snapshot_deck(0);
        let deck_b = self.snapshot_deck(1);
        MixerSnapshot {
            deck_a,
            deck_b,
            master_volume: self.settings.master_volume,
            crossfader: self.settings.crossfader,
            master_meter: f32::from_bits(self.telemetry.master_meter.load(Ordering::Acquire)),
            selected_device: self.selected_device.clone(),
            output_error,
        }
    }

    fn snapshot_deck(&self, deck: usize) -> DeckSnapshot {
        let settings = &self.settings.decks[deck];
        let Some(track) = &settings.track else {
            return DeckSnapshot {
                playing: settings.playing,
                gain: settings.gain,
                low: settings.low,
                mid: settings.mid,
                high: settings.high,
                color_filter: settings.color_filter,
                hot_cues: settings.hot_cues.clone(),
                hot_cue_warning: settings.hot_cue_warning.clone(),
                loop_in_seconds: settings.loop_in_seconds,
                loop_out_seconds: settings.loop_out_seconds,
                loop_size_seconds: settings.loop_size_seconds,
                loop_active: settings.loop_active,
                loop_release_pending: settings.loop_release_pending,
                manual_bpm: settings.manual_bpm,
                loop_roll_active: false,
                ..DeckSnapshot::default()
            };
        };
        let observed_generation = self.telemetry.track_generation[deck].load(Ordering::Acquire);
        let (position_seconds, playing) = if observed_generation == settings.generation {
            let position_bits = self.telemetry.position_seconds[deck].load(Ordering::Acquire);
            let playing = self.telemetry.playing[deck].load(Ordering::Acquire);
            let confirmed_generation =
                self.telemetry.track_generation[deck].load(Ordering::Acquire);
            if confirmed_generation == settings.generation {
                (f64::from_bits(position_bits), playing)
            } else {
                (settings.position_seconds, settings.playing)
            }
        } else {
            (settings.position_seconds, settings.playing)
        };
        let stream = track.stream.as_ref();
        let attribution = stream.and_then(|source| source.attribution());
        let source_provider = stream.and_then(|source| source.provider_id());
        let capabilities = match source_provider {
            Some(id) => ProviderRegistry
                .capabilities(id, track.duration_seconds > 0.0)
                .unwrap_or_else(|| {
                    let mut capabilities = DeckCapabilities::provider_stream(false);
                    capabilities.can_play = false;
                    capabilities.can_pitch = false;
                    capabilities
                }),
            None if track.local_mp3 => DeckCapabilities::local_mp3(stream.is_none()),
            None => DeckCapabilities::local_pcm_wav(),
        };
        DeckSnapshot {
            loaded: true,
            track_generation: settings.generation,
            filename: track.filename.clone(),
            source_track_id: Some(track.source_track_id.clone()),
            duration_seconds: track.duration_seconds,
            position_seconds: if track.stream.is_some() {
                position_seconds.max(0.0)
            } else {
                position_seconds.clamp(0.0, track.duration_seconds)
            },
            playing,
            sample_rate: stream
                .and_then(|source| source.sample_rate())
                .unwrap_or(track.sample_rate),
            channels: stream
                .and_then(|source| source.channels())
                .unwrap_or(track.channels),
            gain: settings.gain,
            low: settings.low,
            mid: settings.mid,
            high: settings.high,
            color_filter: settings.color_filter,
            waveform: track.waveform.to_vec(),
            hot_cues: settings.hot_cues.clone(),
            hot_cue_warning: settings.hot_cue_warning.clone(),
            active_hot_cue_slot: settings
                .active_hot_cue_slot
                .filter(|slot| settings.hot_cues.get(*slot).is_some_and(Option::is_some)),
            loop_in_seconds: settings.loop_in_seconds,
            loop_out_seconds: settings.loop_out_seconds,
            loop_size_seconds: settings.loop_size_seconds,
            loop_active: if observed_generation == settings.generation {
                self.telemetry.loop_active[deck].load(Ordering::Acquire)
            } else {
                settings.loop_active
            },
            loop_release_pending: if observed_generation == settings.generation {
                self.telemetry.loop_release_pending[deck].load(Ordering::Acquire)
            } else {
                settings.loop_release_pending
            },
            manual_bpm: settings.manual_bpm,
            pitch_percent: settings.pitch_percent,
            capabilities: Some(capabilities),
            stream_state: stream.map(|source| source.state()),
            stream_error: stream.and_then(|source| source.error()).or_else(|| {
                track.disk.as_ref().filter(|disk| disk.failed()).map(|_| {
                    "The local audio cache could not be read. Reload the track.".to_string()
                })
            }),
            source_provider: source_provider.map(str::to_string),
            source_licensor: attribution.as_ref().map(|source| source.licensor.clone()),
            source_copyright_line: attribution
                .as_ref()
                .map(|source| source.copyright_line.clone()),
            source_url: attribution.as_ref().map(|source| source.permalink.clone()),
            source_license_notice: attribution
                .as_ref()
                .map(|source| source.license_notice.clone()),
            loop_roll_active: if observed_generation == settings.generation {
                self.telemetry.loop_roll_active[deck].load(Ordering::Acquire)
            } else {
                false
            },
        }
    }

    fn open_stream(&mut self, device_id: &str) -> Result<OpenedStream, String> {
        let host = cpal::default_host();
        let device = resolve_output_device(
            device_id,
            || host.default_output_device(),
            |stable_id| host.device_by_id(stable_id),
        )?;
        let device_name = device
            .description()
            .map(|description| description.name().to_owned())
            .unwrap_or_else(|_| "Unnamed output device".to_string());
        let supported = device.default_output_config().map_err(|error| {
            format!("Could not read the output format for '{device_name}': {error}")
        })?;
        let config = supported.config();
        let output_rate = config.sample_rate;
        if output_rate == 0 {
            return Err(format!(
                "Output device '{device_name}' reported a zero sample rate"
            ));
        }
        if config.channels == 0 {
            return Err(format!(
                "Output device '{device_name}' reported zero channels"
            ));
        }

        let (command_sender, command_receiver) = RingBuffer::new(AUDIO_COMMAND_CAPACITY);
        let (retired_sender, retired_tracks) = RingBuffer::new(RETIRED_TRACK_CAPACITY);
        let playback = PlaybackState::new(&self.settings, output_rate);
        let telemetry = Arc::clone(&self.telemetry);
        let stream_result = match supported.sample_format() {
            cpal::SampleFormat::F32 => build_stream::<f32>(
                &device,
                config,
                config.channels as usize,
                playback,
                command_receiver,
                retired_sender,
                telemetry,
            ),
            cpal::SampleFormat::I16 => build_stream::<i16>(
                &device,
                config,
                config.channels as usize,
                playback,
                command_receiver,
                retired_sender,
                telemetry,
            ),
            cpal::SampleFormat::I8 => build_stream::<i8>(
                &device,
                config,
                config.channels as usize,
                playback,
                command_receiver,
                retired_sender,
                telemetry,
            ),
            cpal::SampleFormat::I24 => build_stream::<cpal::I24>(
                &device,
                config,
                config.channels as usize,
                playback,
                command_receiver,
                retired_sender,
                telemetry,
            ),
            cpal::SampleFormat::I32 => build_stream::<i32>(
                &device,
                config,
                config.channels as usize,
                playback,
                command_receiver,
                retired_sender,
                telemetry,
            ),
            cpal::SampleFormat::I64 => build_stream::<i64>(
                &device,
                config,
                config.channels as usize,
                playback,
                command_receiver,
                retired_sender,
                telemetry,
            ),
            cpal::SampleFormat::U16 => build_stream::<u16>(
                &device,
                config,
                config.channels as usize,
                playback,
                command_receiver,
                retired_sender,
                telemetry,
            ),
            cpal::SampleFormat::U8 => build_stream::<u8>(
                &device,
                config,
                config.channels as usize,
                playback,
                command_receiver,
                retired_sender,
                telemetry,
            ),
            cpal::SampleFormat::U24 => build_stream::<cpal::U24>(
                &device,
                config,
                config.channels as usize,
                playback,
                command_receiver,
                retired_sender,
                telemetry,
            ),
            cpal::SampleFormat::U32 => build_stream::<u32>(
                &device,
                config,
                config.channels as usize,
                playback,
                command_receiver,
                retired_sender,
                telemetry,
            ),
            cpal::SampleFormat::U64 => build_stream::<u64>(
                &device,
                config,
                config.channels as usize,
                playback,
                command_receiver,
                retired_sender,
                telemetry,
            ),
            cpal::SampleFormat::F64 => build_stream::<f64>(
                &device,
                config,
                config.channels as usize,
                playback,
                command_receiver,
                retired_sender,
                telemetry,
            ),
            other => Err(format!(
                "Output device '{device_name}' uses unsupported sample format {other:?}"
            )),
        };
        let stream = stream_result?;
        stream
            .play()
            .map_err(|error| format!("Could not start audio output on '{device_name}': {error}"))?;

        Ok((stream, command_sender, retired_tracks, output_rate))
    }

    fn enqueue(&mut self, command: AudioCommand) -> Result<(), String> {
        self.drain_retired_tracks();
        // With no output stream, settings are the source of truth. A later
        // stream starts from those settings without opening a device on load.
        if self.command_sender.is_none() && self.stream.is_none() {
            return Ok(());
        }
        let sender = self
            .command_sender
            .as_mut()
            .ok_or_else(|| "Select an audio output device before using the decks".to_string())?;
        sender.push(command).map_err(|_| {
            "The audio control queue is full; wait briefly and retry the command".to_string()
        })
    }

    fn drain_retired_tracks(&mut self) {
        if let Some(retired_tracks) = &mut self.retired_tracks {
            while retired_tracks.pop().is_ok() {}
        }
    }

    fn capture_playback_position(&mut self) {
        for deck in 0..2 {
            let generation = self.telemetry.track_generation[deck].load(Ordering::Acquire);
            if generation == self.settings.decks[deck].generation {
                let position = self.telemetry.position_seconds[deck].load(Ordering::Acquire);
                let playing = self.telemetry.playing[deck].load(Ordering::Acquire);
                if self.telemetry.track_generation[deck].load(Ordering::Acquire) == generation {
                    self.settings.decks[deck].position_seconds = f64::from_bits(position);
                    self.settings.decks[deck].playing = playing;
                    self.settings.decks[deck].loop_active =
                        self.telemetry.loop_active[deck].load(Ordering::Acquire);
                    self.settings.decks[deck].loop_release_pending =
                        self.telemetry.loop_release_pending[deck].load(Ordering::Acquire);
                }
            }
        }
    }

    fn ensure_output_selected(&self) -> Result<(), String> {
        // The command channel is installed only when a replacement output stream opens.
        if self.command_sender.is_some() {
            Ok(())
        } else {
            Err("Select an audio output device before using the decks".to_string())
        }
    }
}

fn resolve_output_device<T>(
    requested_id: &str,
    default_output_device: impl FnOnce() -> Option<T>,
    device_by_id: impl FnOnce(&cpal::DeviceId) -> Option<T>,
) -> Result<T, String> {
    if requested_id == "default" {
        return default_output_device()
            .ok_or_else(|| "No default audio output device is available".to_string());
    }

    let stable_id = requested_id.parse::<cpal::DeviceId>().map_err(|_| {
        "The selected output device ID is invalid. Refresh the device list and choose again."
            .to_string()
    })?;
    device_by_id(&stable_id).ok_or_else(|| {
        "The selected output device is no longer available. Refresh the device list and choose again."
            .to_string()
    })
}

fn enumerate_devices() -> Result<Vec<DeviceInfo>, String> {
    let host = cpal::default_host();
    let devices = host
        .output_devices()
        .map_err(|error| format!("Could not enumerate output devices: {error}"))?;
    devices
        .enumerate()
        .map(|(index, device)| {
            let id = device.id().map_err(|error| {
                format!("Could not identify output device {index} with a stable ID: {error}")
            })?;
            Ok(DeviceInfo {
                id: id.to_string(),
                name: device
                    .description()
                    .map(|description| description.name().to_owned())
                    .unwrap_or_else(|_| format!("Unnamed output device {index}")),
            })
        })
        .collect::<Result<Vec<_>, String>>()
}

#[derive(Debug)]
struct DeviceSwitchFailure {
    message: String,
    previous_stream_usable: bool,
}

fn attempt_output_replacement<T, S>(
    previous_stream: Option<S>,
    pause_error: Option<String>,
    open_replacement: impl FnOnce() -> Result<T, String>,
    resume_previous: impl FnOnce(&S) -> Result<(), String>,
) -> Result<T, (DeviceSwitchFailure, Option<S>)> {
    let open_error = match open_replacement() {
        Ok(next_stream) => return Ok(next_stream),
        Err(error) => error,
    };

    let (previous_stream_usable, resume_error) = match previous_stream.as_ref() {
        Some(stream) => match resume_previous(stream) {
            Ok(()) => (true, None),
            Err(error) => (false, Some(error)),
        },
        None => (false, None),
    };

    let mut messages = vec![open_error];
    if let Some(error) = pause_error {
        messages.push(error);
    }
    if let Some(error) = resume_error {
        messages.push(error);
    }
    messages.push(if previous_stream_usable {
        "The previous audio output stream was resumed.".to_string()
    } else if previous_stream.is_some() {
        "The previous audio output stream could not be resumed.".to_string()
    } else {
        "No previous audio output stream is available.".to_string()
    });

    Err((
        DeviceSwitchFailure {
            message: messages.join(" "),
            previous_stream_usable,
        },
        previous_stream,
    ))
}

fn validate_deck(deck: usize) -> Result<(), String> {
    if deck < 2 {
        Ok(())
    } else {
        Err("Deck index must be 0 or 1".to_string())
    }
}

fn validated_control(
    value: Option<f32>,
    current: f32,
    minimum: f32,
    maximum: f32,
    name: &str,
) -> Result<f32, String> {
    let Some(value) = value else {
        return Ok(current);
    };
    if !value.is_finite() {
        return Err(format!("{name} must be a finite number"));
    }
    Ok(value.clamp(minimum, maximum))
}

fn cancel_loop_roll(deck: &mut PlaybackDeck, restore_resume_position: bool) {
    if let Some(roll) = deck.loop_roll.take() {
        if restore_resume_position {
            deck.position_frames = roll.resume_position_frames;
            if let Some(track) = &deck.track {
                if deck.position_frames >= track.frame_count() as f64 {
                    deck.position_frames = track.frame_count() as f64;
                    deck.playing = false;
                }
            }
        }
    }
}

fn crossfader_gains(crossfader: f32) -> (f32, f32) {
    let angle = std::f32::consts::FRAC_PI_2 * crossfader;
    (angle.cos(), angle.sin())
}

enum AudioCommand {
    LoadTrack {
        deck: usize,
        generation: u64,
        track: Arc<Track>,
    },
    SetPlaying {
        deck: usize,
        playing: bool,
    },
    Stop {
        deck: usize,
    },
    Seek {
        deck: usize,
        generation: u64,
        position: f64,
    },
    SetPitch {
        deck: usize,
        generation: u64,
        rate: f64,
    },
    SyncDeck {
        deck: usize,
        generation: u64,
        position: f64,
        rate: f64,
    },
    SetManualLoop {
        deck: usize,
        generation: u64,
        loop_in_seconds: f64,
        loop_out_seconds: f64,
    },
    BeginLoopRoll {
        deck: usize,
        generation: u64,
        start_position_seconds: f64,
        duration_seconds: f64,
    },
    EndLoopRoll {
        deck: usize,
        generation: u64,
    },
    ReleaseManualLoop {
        deck: usize,
        generation: u64,
    },
    SetDeckControls {
        deck: usize,
        gain: f32,
        coefficients: EqCoefficients,
    },
    SetColorFilter {
        deck: usize,
        coefficients: ColorFilterCoefficients,
    },
    SetMixer {
        master_volume: f32,
        deck_a_gain: f32,
        deck_b_gain: f32,
    },
}

struct PlaybackDeck {
    track: Option<Arc<Track>>,
    generation: u64,
    position_frames: f64,
    playing: bool,
    gain: f32,
    eq: EqBank,
    color_filter: ColorFilter,
    manual_loop: Option<PlaybackLoop>,
    loop_roll: Option<PlaybackLoopRoll>,
    playback_rate: f64,
    target_rate: f64,
    jog: Option<ActiveJog>,
    last_jog_gesture: u64,
    last_output: StereoFrame,
    transition_from: StereoFrame,
    transition_remaining: u32,
    scratch_moving: bool,
    scratch_filter: StereoFrame,
    bend: f64,
}

#[derive(Clone, Copy)]
struct ActiveJog {
    gesture: u64,
    mode: JogMode,
    anchor_frames: f64,
    target_frames: f64,
    velocity: f64,
    age_frames: u32,
}

#[derive(Clone, Copy)]
struct PlaybackLoop {
    loop_in_frames: f64,
    loop_out_frames: f64,
    active: bool,
    release_pending: bool,
}

#[derive(Clone, Copy)]
struct PlaybackLoopRoll {
    loop_in_frames: f64,
    loop_out_frames: f64,
    resume_position_frames: f64,
}

impl PlaybackDeck {
    fn new(settings: &DeckSettings, sample_rate: u32) -> Self {
        let manual_loop = match (
            settings
                .loop_in_seconds
                .zip(settings.loop_out_seconds)
                .filter(|_| settings.loop_active),
            settings.track.as_ref(),
        ) {
            (Some((loop_in_seconds, loop_out_seconds)), Some(track)) => Some(PlaybackLoop {
                loop_in_frames: loop_in_seconds * f64::from(track.sample_rate),
                loop_out_frames: loop_out_seconds * f64::from(track.sample_rate),
                active: true,
                release_pending: settings.loop_release_pending,
            }),
            _ => None,
        };
        Self {
            track: settings.track.clone(),
            generation: settings.generation,
            position_frames: settings
                .track
                .as_ref()
                .map(|track| {
                    let position = if track.stream.is_some() {
                        settings.position_seconds.max(0.0)
                    } else {
                        settings.position_seconds.clamp(0.0, track.duration_seconds)
                    };
                    position * f64::from(track.sample_rate)
                })
                .unwrap_or(0.0),
            playing: settings.playing,
            gain: settings.gain,
            eq: EqBank::new(EqCoefficients::from_gains(
                sample_rate,
                settings.low,
                settings.mid,
                settings.high,
            )),
            color_filter: ColorFilter::new(ColorFilterCoefficients::new(
                sample_rate,
                settings.color_filter,
            )),
            manual_loop,
            loop_roll: None,
            playback_rate: 1.0 + f64::from(settings.pitch_percent) / 100.0,
            target_rate: 1.0 + f64::from(settings.pitch_percent) / 100.0,
            jog: None,
            last_jog_gesture: 0,
            last_output: StereoFrame::default(),
            transition_from: StereoFrame::default(),
            transition_remaining: 0,
            scratch_moving: false,
            scratch_filter: StereoFrame::default(),
            bend: 0.0,
        }
    }

    fn transition(&mut self, output_rate: f64) {
        self.transition_from = self.last_output;
        self.transition_remaining = (output_rate * JOG_TRANSITION_SECONDS).max(1.0) as u32;
    }

    fn end_jog(&mut self, output_rate: f64) {
        if let Some(jog) = self.jog.take() {
            if jog.mode == JogMode::Vinyl {
                self.transition(output_rate);
                if self.playing {
                    self.playback_rate = 0.0;
                }
            }
        }
        self.scratch_moving = false;
    }

    fn apply_jog(&mut self, update: JogUpdate, output_rate: f64) {
        if update.generation != self.generation {
            return;
        }
        let Some(track) = &self.track else { return };
        if track.stream.is_some() || track.frame_count() == 0 {
            return;
        }
        let source_rate = f64::from(track.sample_rate);
        let frame_count = track.frame_count() as f64;
        if update.gesture_id < self.last_jog_gesture {
            return;
        }
        if !update.active {
            self.last_jog_gesture = update.gesture_id;
            if let Some(jog) = &mut self.jog {
                if jog.gesture == update.gesture_id && jog.mode == JogMode::Vinyl {
                    self.position_frames = (jog.anchor_frames
                        + update.offset_seconds * source_rate)
                        .clamp(0.0, frame_count);
                }
                if jog.gesture == update.gesture_id && !self.playing {
                    self.position_frames = (jog.anchor_frames
                        + update.offset_seconds * source_rate)
                        .clamp(0.0, frame_count);
                }
            }
            self.end_jog(output_rate);
            return;
        }
        if self.jog.is_none() && update.gesture_id == self.last_jog_gesture {
            return;
        }
        if self.jog.is_none_or(|jog| jog.gesture != update.gesture_id) {
            self.end_jog(output_rate);
            cancel_loop_roll(self, false);
            self.last_jog_gesture = update.gesture_id;
            self.jog = Some(ActiveJog {
                gesture: update.gesture_id,
                mode: update.mode,
                anchor_frames: self.position_frames,
                target_frames: self.position_frames,
                velocity: 0.0,
                age_frames: 0,
            });
            if update.mode == JogMode::Vinyl {
                self.transition(output_rate);
            }
        }
        if let Some(jog) = &mut self.jog {
            jog.target_frames =
                (jog.anchor_frames + update.offset_seconds * source_rate).clamp(0.0, frame_count);
            jog.velocity = update.velocity;
            jog.age_frames = 0;
            if jog.mode == JogMode::Cdj && !self.playing {
                self.position_frames = jog.target_frames;
            }
        }
    }
}

struct PlaybackState {
    decks: [PlaybackDeck; 2],
    output_sample_rate: f64,
    master_volume: f32,
    deck_a_gain: f32,
    deck_b_gain: f32,
    meter_peak: f32,
    pending_command: Option<AudioCommand>,
    jog_versions: [u64; 2],
}

impl PlaybackState {
    fn new(settings: &EngineSettings, sample_rate: u32) -> Self {
        let (deck_a_gain, deck_b_gain) = crossfader_gains(settings.crossfader);
        Self {
            decks: std::array::from_fn(|deck| {
                PlaybackDeck::new(&settings.decks[deck], sample_rate)
            }),
            output_sample_rate: f64::from(sample_rate),
            master_volume: settings.master_volume,
            deck_a_gain,
            deck_b_gain,
            meter_peak: 0.0,
            pending_command: None,
            jog_versions: [0; 2],
        }
    }

    fn apply(
        &mut self,
        command: AudioCommand,
        retired_tracks: &mut Producer<Arc<Track>>,
    ) -> Result<(), AudioCommand> {
        match command {
            AudioCommand::LoadTrack {
                deck,
                generation,
                track,
            } => {
                if let Some(current_track) = self.decks[deck].track.take() {
                    if let Err(PushError::Full(current_track)) = retired_tracks.push(current_track)
                    {
                        self.decks[deck].track = Some(current_track);
                        return Err(AudioCommand::LoadTrack {
                            deck,
                            generation,
                            track,
                        });
                    }
                }
                let deck_state = &mut self.decks[deck];
                deck_state.track = Some(track);
                deck_state.generation = generation;
                deck_state.position_frames = 0.0;
                deck_state.playing = false;
                deck_state.manual_loop = None;
                deck_state.loop_roll = None;
                deck_state.playback_rate = 1.0;
                deck_state.target_rate = 1.0;
                deck_state.jog = None;
                deck_state.last_jog_gesture = 0;
                deck_state.scratch_moving = false;
                deck_state.bend = 0.0;
                deck_state.transition_remaining = 0;
                deck_state.last_output = StereoFrame::default();
                Ok(())
            }
            AudioCommand::SetPitch {
                deck,
                generation,
                rate,
            } => {
                let deck_state = &mut self.decks[deck];
                if deck_state.generation == generation {
                    deck_state.target_rate = rate;
                }
                Ok(())
            }
            AudioCommand::SyncDeck {
                deck,
                generation,
                position,
                rate,
            } => {
                let deck_state = &mut self.decks[deck];
                if deck_state.generation == generation {
                    seek_playback_deck(deck_state, position);
                    deck_state.target_rate = rate;
                }
                Ok(())
            }
            AudioCommand::SetPlaying { deck, playing } => {
                if !playing {
                    cancel_loop_roll(&mut self.decks[deck], true);
                }
                self.decks[deck].playing = playing && self.decks[deck].track.is_some();
                Ok(())
            }
            AudioCommand::Stop { deck } => {
                self.decks[deck].end_jog(self.output_sample_rate);
                self.decks[deck].playing = false;
                self.decks[deck].position_frames = 0.0;
                self.decks[deck].loop_roll = None;
                if let Some(manual_loop) = &mut self.decks[deck].manual_loop {
                    manual_loop.active = false;
                    manual_loop.release_pending = false;
                }
                Ok(())
            }
            AudioCommand::Seek {
                deck,
                generation,
                position,
            } => {
                let deck_state = &mut self.decks[deck];
                if deck_state.generation == generation {
                    seek_playback_deck(deck_state, position);
                }
                Ok(())
            }
            AudioCommand::SetManualLoop {
                deck,
                generation,
                loop_in_seconds,
                loop_out_seconds,
            } => {
                let deck_state = &mut self.decks[deck];
                if deck_state.generation == generation {
                    if let Some(sample_rate) =
                        deck_state.track.as_ref().map(|track| track.sample_rate)
                    {
                        cancel_loop_roll(deck_state, true);
                        if let Some(manual_loop) = &mut deck_state.manual_loop {
                            manual_loop.active = false;
                            manual_loop.release_pending = false;
                        }
                        deck_state.manual_loop = Some(PlaybackLoop {
                            loop_in_frames: loop_in_seconds * f64::from(sample_rate),
                            loop_out_frames: loop_out_seconds * f64::from(sample_rate),
                            active: true,
                            release_pending: false,
                        });
                    }
                }
                Ok(())
            }
            AudioCommand::BeginLoopRoll {
                deck,
                generation,
                start_position_seconds,
                duration_seconds,
            } => {
                let deck_state = &mut self.decks[deck];
                if deck_state.generation == generation && deck_state.playing {
                    if let Some(track) = &deck_state.track {
                        let loop_in_frames = start_position_seconds * f64::from(track.sample_rate);
                        let loop_out_frames = (start_position_seconds + duration_seconds)
                            * f64::from(track.sample_rate);
                        if loop_in_frames >= 0.0
                            && loop_out_frames <= track.frame_count() as f64
                            && loop_out_frames > loop_in_frames
                        {
                            let natural_position_frames = deck_state
                                .loop_roll
                                .map(|roll| roll.resume_position_frames)
                                .unwrap_or(deck_state.position_frames);
                            let loop_length_frames = loop_out_frames - loop_in_frames;
                            let roll_position_frames = if natural_position_frames >= loop_out_frames
                            {
                                loop_in_frames
                                    + (natural_position_frames - loop_in_frames)
                                        .rem_euclid(loop_length_frames)
                            } else {
                                natural_position_frames.max(loop_in_frames)
                            };
                            deck_state.position_frames = roll_position_frames;
                            deck_state.loop_roll = Some(PlaybackLoopRoll {
                                loop_in_frames,
                                loop_out_frames,
                                resume_position_frames: natural_position_frames,
                            });
                            if let Some(manual_loop) = &mut deck_state.manual_loop {
                                manual_loop.active = false;
                                manual_loop.release_pending = false;
                            }
                        }
                    }
                }
                Ok(())
            }
            AudioCommand::EndLoopRoll { deck, generation } => {
                let deck_state = &mut self.decks[deck];
                if deck_state.generation == generation {
                    cancel_loop_roll(deck_state, true);
                }
                Ok(())
            }
            AudioCommand::ReleaseManualLoop { deck, generation } => {
                let deck_state = &mut self.decks[deck];
                if deck_state.generation == generation {
                    cancel_loop_roll(deck_state, true);
                    if let Some(manual_loop) = &mut deck_state.manual_loop {
                        if manual_loop.active {
                            if deck_state.playing {
                                manual_loop.release_pending = true;
                            } else {
                                manual_loop.active = false;
                                manual_loop.release_pending = false;
                            }
                        }
                    }
                }
                Ok(())
            }
            AudioCommand::SetDeckControls {
                deck,
                gain,
                coefficients,
            } => {
                self.decks[deck].gain = gain;
                self.decks[deck].eq.set_coefficients(coefficients);
                Ok(())
            }
            AudioCommand::SetColorFilter { deck, coefficients } => {
                self.decks[deck].color_filter.set_coefficients(coefficients);
                Ok(())
            }
            AudioCommand::SetMixer {
                master_volume,
                deck_a_gain,
                deck_b_gain,
            } => {
                self.master_volume = master_volume;
                self.deck_a_gain = deck_a_gain;
                self.deck_b_gain = deck_b_gain;
                Ok(())
            }
        }
    }
}

fn seek_playback_deck(deck: &mut PlaybackDeck, position: f64) {
    if let Some(track) = &deck.track {
        deck.jog = None;
        deck.scratch_moving = false;
        deck.loop_roll = None;
        deck.position_frames =
            position.clamp(0.0, track.duration_seconds) * f64::from(track.sample_rate);
        if let Some(manual_loop) = &mut deck.manual_loop {
            if deck.position_frames < manual_loop.loop_in_frames
                || deck.position_frames >= manual_loop.loop_out_frames
            {
                manual_loop.active = false;
                manual_loop.release_pending = false;
            }
        }
    }
}

#[derive(Default)]
struct Telemetry {
    jog: [JogMailbox; 2],
    position_seconds: [AtomicU64; 2],
    playing: [AtomicBool; 2],
    track_generation: [AtomicU64; 2],
    loop_active: [AtomicBool; 2],
    loop_release_pending: [AtomicBool; 2],
    loop_roll_active: [AtomicBool; 2],
    master_meter: AtomicU32,
    output_error: AtomicBool,
    failure_logged: AtomicBool,
}

impl Telemetry {
    fn set_deck(
        &self,
        deck: usize,
        generation: u64,
        position_seconds: f64,
        playing: bool,
        loop_active: bool,
        loop_release_pending: bool,
    ) {
        self.position_seconds[deck].store(position_seconds.to_bits(), Ordering::Release);
        self.playing[deck].store(playing, Ordering::Release);
        self.loop_active[deck].store(loop_active, Ordering::Release);
        self.loop_release_pending[deck].store(loop_release_pending, Ordering::Release);
        self.track_generation[deck].store(generation, Ordering::Release);
    }
}

fn build_stream<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    channels: usize,
    mut playback: PlaybackState,
    mut commands: Consumer<AudioCommand>,
    mut retired_tracks: Producer<Arc<Track>>,
    telemetry: Arc<Telemetry>,
) -> Result<cpal::Stream, String>
where
    T: SizedSample + FromSample<f32> + Sample,
{
    let callback_telemetry = Arc::clone(&telemetry);
    device
        .build_output_stream(
            config,
            move |output: &mut [T], _: &cpal::OutputCallbackInfo| {
                render::<T>(
                    output,
                    channels,
                    &mut playback,
                    &mut commands,
                    &mut retired_tracks,
                    &callback_telemetry,
                );
            },
            move |_error| {
                telemetry.output_error.store(true, Ordering::Release);
            },
            None,
        )
        .map_err(|error| format!("Could not create the audio output stream: {error}"))
}

fn render<T>(
    output: &mut [T],
    channels: usize,
    playback: &mut PlaybackState,
    commands: &mut Consumer<AudioCommand>,
    retired_tracks: &mut Producer<Arc<Track>>,
    telemetry: &Telemetry,
) where
    T: FromSample<f32> + Sample,
{
    process_commands(playback, commands, retired_tracks);
    for deck in 0..2 {
        if let Some((version, update)) = telemetry.jog[deck].read(playback.jog_versions[deck]) {
            playback.jog_versions[deck] = version;
            playback.decks[deck].apply_jog(update, playback.output_sample_rate);
        }
    }
    if channels == 0 {
        output.fill(T::EQUILIBRIUM);
        return;
    }
    let frame_count = output.len() / channels;
    let mut peak = playback.meter_peak * METER_DECAY_PER_CALLBACK;
    for frame_index in 0..frame_count {
        let deck_a = next_deck_frame(&mut playback.decks[0], playback.output_sample_rate);
        let deck_b = next_deck_frame(&mut playback.decks[1], playback.output_sample_rate);
        let left = soft_limit(
            (deck_a.left * playback.deck_a_gain + deck_b.left * playback.deck_b_gain)
                * playback.master_volume,
        );
        let right = soft_limit(
            (deck_a.right * playback.deck_a_gain + deck_b.right * playback.deck_b_gain)
                * playback.master_volume,
        );
        peak = peak.max(left.abs()).max(right.abs());

        for channel in 0..channels {
            let sample = match (channels, channel) {
                (1, 0) => (left + right) * 0.5,
                (_, 0) => left,
                (_, 1) => right,
                _ => 0.0,
            };
            output[frame_index * channels + channel] = T::from_sample(sample);
        }
    }
    playback.meter_peak = peak;
    telemetry
        .master_meter
        .store(peak.to_bits(), Ordering::Release);
    for (deck, deck_state) in playback.decks.iter().enumerate() {
        let position_frames = deck_state
            .loop_roll
            .map(|roll| roll.resume_position_frames)
            .unwrap_or(deck_state.position_frames);
        let position = deck_state.track.as_ref().map_or(0.0, |track| {
            let sample_rate = track
                .stream
                .as_ref()
                .and_then(|stream| stream.sample_rate())
                .unwrap_or(track.sample_rate)
                .max(1);
            position_frames / f64::from(sample_rate)
        });
        let loop_active = deck_state
            .manual_loop
            .is_some_and(|manual_loop| manual_loop.active);
        let loop_release_pending = deck_state
            .manual_loop
            .is_some_and(|manual_loop| manual_loop.release_pending);
        telemetry.set_deck(
            deck,
            deck_state.generation,
            position,
            deck_state.playing,
            loop_active,
            loop_release_pending,
        );
        telemetry.loop_roll_active[deck].store(deck_state.loop_roll.is_some(), Ordering::Release);
    }
    output[frame_count * channels..].fill(T::EQUILIBRIUM);
}

fn process_commands(
    playback: &mut PlaybackState,
    commands: &mut Consumer<AudioCommand>,
    retired_tracks: &mut Producer<Arc<Track>>,
) {
    for _ in 0..MAX_COMMANDS_PER_CALLBACK {
        let command = if let Some(pending) = playback.pending_command.take() {
            pending
        } else {
            match commands.pop() {
                Ok(command) => command,
                Err(_) => return,
            }
        };
        if let Err(command) = playback.apply(command, retired_tracks) {
            playback.pending_command = Some(command);
            return;
        }
    }
}

fn next_deck_frame(deck: &mut PlaybackDeck, output_sample_rate: f64) -> StereoFrame {
    if let Some(jog) = &mut deck.jog {
        jog.age_frames = jog.age_frames.saturating_add(1);
        if f64::from(jog.age_frames) > output_sample_rate * JOG_WATCHDOG_SECONDS {
            deck.end_jog(output_sample_rate);
        }
    }
    let jog = deck.jog;
    let frame = match jog {
        Some(jog) if jog.mode == JogMode::Vinyl => {
            render_vinyl_frame(deck, jog, output_sample_rate)
        }
        _ => {
            // CDJ movement bends the motor while playing and searches silently
            // while paused. It never enters the vinyl sample reader.
            deck.bend = jog
                .filter(|jog| jog.mode == JogMode::Cdj && deck.playing)
                .map_or(0.0, |jog| {
                    let decay = (1.0 - f64::from(jog.age_frames) / (output_sample_rate * 0.08))
                        .clamp(0.0, 1.0);
                    (jog.velocity * 0.025).clamp(-0.16, 0.16) * decay
                });
            next_motor_frame(deck, output_sample_rate)
        }
    };
    let frame = if deck.transition_remaining > 0 {
        let total = (output_sample_rate * JOG_TRANSITION_SECONDS).max(1.0) as u32;
        let mix = 1.0 - deck.transition_remaining as f32 / total as f32;
        deck.transition_remaining -= 1;
        StereoFrame {
            left: deck.transition_from.left * (1.0 - mix) + frame.left * mix,
            right: deck.transition_from.right * (1.0 - mix) + frame.right * mix,
        }
    } else {
        frame
    };
    deck.last_output = frame;
    frame
}

fn render_vinyl_frame(deck: &mut PlaybackDeck, jog: ActiveJog, output_rate: f64) -> StereoFrame {
    let error = jog.target_frames - deck.position_frames;
    let moving = error.abs() > 0.01;
    if moving != deck.scratch_moving {
        deck.scratch_moving = moving;
        deck.transition(output_rate);
    }
    if !moving {
        return StereoFrame::default();
    }
    let Some(track) = &deck.track else {
        return StereoFrame::default();
    };
    let source_rate = f64::from(track.sample_rate);
    // Catch up to the latest hand position over a short interval. Bound both
    // the rate and the distance so a stationary hand never keeps playing.
    let rate = jog
        .velocity
        .abs()
        .max(error.abs() / (source_rate * 0.006))
        .min(MAX_SCRATCH_RATE);
    let step = (rate * source_rate / output_rate).min(error.abs()) * error.signum();
    let position = deck.position_frames.min((track.frame_count() - 1) as f64);
    let Some(mut frame) = sample_track(track, position) else {
        return StereoFrame::default();
    };
    deck.position_frames = (deck.position_frames + step).clamp(0.0, track.frame_count() as f64);
    // A rate-dependent one-pole low-pass reduces high-frequency foldback
    // during fast scrubs. The normal interpolation path remains unchanged.
    let actual_rate = step.abs() * output_rate / source_rate;
    if actual_rate > 1.0 {
        let alpha = (1.0 / (1.0 + (actual_rate - 1.0) * 0.8)) as f32;
        deck.scratch_filter.left += alpha * (frame.left - deck.scratch_filter.left);
        deck.scratch_filter.right += alpha * (frame.right - deck.scratch_filter.right);
        frame = deck.scratch_filter;
    } else {
        deck.scratch_filter = frame;
    }
    if let Some(manual_loop) = &mut deck.manual_loop {
        if deck.position_frames < manual_loop.loop_in_frames
            || deck.position_frames >= manual_loop.loop_out_frames
        {
            manual_loop.active = false;
            manual_loop.release_pending = false;
        }
    }
    let equalized = deck.eq.process(frame);
    let filtered = deck.color_filter.process(equalized);
    StereoFrame {
        left: filtered.left * deck.gain,
        right: filtered.right * deck.gain,
    }
}

fn next_motor_frame(deck: &mut PlaybackDeck, output_sample_rate: f64) -> StereoFrame {
    if !deck.playing {
        return StereoFrame::default();
    }
    let Some(track) = &deck.track else {
        deck.playing = false;
        return StereoFrame::default();
    };
    if let Some(stream) = &track.stream {
        let smoothing = (1.0 / (PITCH_SMOOTHING_SECONDS * output_sample_rate)).min(1.0);
        deck.playback_rate +=
            (deck.target_rate * (1.0 + deck.bend) - deck.playback_rate) * smoothing;
        let source_rate = stream.sample_rate().unwrap_or(track.sample_rate);
        let increment = f64::from(source_rate) / output_sample_rate * deck.playback_rate;
        return match stream.next_sample(deck.position_frames, increment) {
            StreamSample::Frame(frame) => {
                deck.position_frames += increment;
                let equalized = deck.eq.process(frame);
                let filtered = deck.color_filter.process(equalized);
                StereoFrame {
                    left: filtered.left * deck.gain,
                    right: filtered.right * deck.gain,
                }
            }
            StreamSample::Waiting => StereoFrame::default(),
            StreamSample::Ended => {
                deck.playing = false;
                StereoFrame::default()
            }
        };
    };
    if let Some(loop_roll) = deck.loop_roll {
        if deck.position_frames >= loop_roll.loop_out_frames {
            let loop_length_frames = loop_roll.loop_out_frames - loop_roll.loop_in_frames;
            if loop_length_frames > 0.0 {
                let overshoot_frames = deck.position_frames - loop_roll.loop_out_frames;
                deck.position_frames =
                    loop_roll.loop_in_frames + overshoot_frames.rem_euclid(loop_length_frames);
            }
        }
    } else if let Some(manual_loop) = &mut deck.manual_loop {
        if manual_loop.active && deck.position_frames >= manual_loop.loop_out_frames {
            if manual_loop.release_pending {
                manual_loop.active = false;
                manual_loop.release_pending = false;
            } else {
                let loop_length_frames = manual_loop.loop_out_frames - manual_loop.loop_in_frames;
                if loop_length_frames > 0.0 {
                    let overshoot_frames = deck.position_frames - manual_loop.loop_out_frames;
                    deck.position_frames = manual_loop.loop_in_frames
                        + overshoot_frames.rem_euclid(loop_length_frames);
                }
            }
        }
    }
    let Some(frame) = sample_track(track, deck.position_frames) else {
        if deck.position_frames >= track.frame_count() as f64
            || track.disk.as_ref().is_some_and(|disk| disk.failed())
        {
            deck.playing = false;
        }
        return StereoFrame::default();
    };
    let smoothing = (1.0 / (PITCH_SMOOTHING_SECONDS * output_sample_rate)).min(1.0);
    deck.playback_rate += (deck.target_rate * (1.0 + deck.bend) - deck.playback_rate) * smoothing;
    let frame_increment = f64::from(track.sample_rate) / output_sample_rate * deck.playback_rate;
    deck.position_frames += frame_increment;
    if let Some(mut loop_roll) = deck.loop_roll {
        let track_end_frames = track.frame_count() as f64;
        loop_roll.resume_position_frames =
            (loop_roll.resume_position_frames + frame_increment).min(track_end_frames);
        if deck.position_frames >= loop_roll.loop_out_frames {
            let loop_length_frames = loop_roll.loop_out_frames - loop_roll.loop_in_frames;
            if loop_length_frames > 0.0 {
                let overshoot_frames = deck.position_frames - loop_roll.loop_out_frames;
                deck.position_frames =
                    loop_roll.loop_in_frames + overshoot_frames.rem_euclid(loop_length_frames);
            }
        }
        deck.loop_roll = Some(loop_roll);
    } else {
        let reached_loop_out = deck.manual_loop.is_some_and(|manual_loop| {
            manual_loop.active && deck.position_frames >= manual_loop.loop_out_frames
        });
        if reached_loop_out {
            if let Some(manual_loop) = &mut deck.manual_loop {
                if manual_loop.release_pending {
                    manual_loop.active = false;
                    manual_loop.release_pending = false;
                } else {
                    let loop_length_frames =
                        manual_loop.loop_out_frames - manual_loop.loop_in_frames;
                    let overshoot_frames = deck.position_frames - manual_loop.loop_out_frames;
                    deck.position_frames = manual_loop.loop_in_frames
                        + overshoot_frames.rem_euclid(loop_length_frames);
                }
            }
        }
    }
    let loop_is_active = deck
        .manual_loop
        .is_some_and(|manual_loop| manual_loop.active);
    if deck.loop_roll.is_none()
        && !loop_is_active
        && deck.position_frames >= track.frame_count() as f64
    {
        deck.playing = false;
        deck.position_frames = track.frame_count() as f64;
    }
    let equalized = deck.eq.process(frame);
    let filtered = deck.color_filter.process(equalized);
    StereoFrame {
        left: filtered.left * deck.gain,
        right: filtered.right * deck.gain,
    }
}

fn sample_track(track: &Track, position: f64) -> Option<crate::decoder::StereoFrame> {
    let index = position as u64;
    if index >= track.frame_count() {
        return None;
    }
    let next = (index + 1).min(track.frame_count() - 1);
    let fraction = (position - index as f64) as f32;
    let first = track.frame_at(index)?;
    let second = track.frame_at(next)?;
    Some(crate::decoder::StereoFrame {
        left: first.left + (second.left - first.left) * fraction,
        right: first.right + (second.right - first.right) * fraction,
    })
}

fn soft_limit(input: f32) -> f32 {
    input.tanh()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decoder::{StereoFrame, WAVEFORM_BINS};
    use crate::hot_cue::{default_hot_cue, HotCue, HotCueColor};

    const TEST_SOURCE_TRACK_ID: &str =
        "sha256:0000000000000000000000000000000000000000000000000000000000000000";
    const TEST_SOURCE_TRACK_ID_B: &str =
        "sha256:1111111111111111111111111111111111111111111111111111111111111111";

    fn test_track(samples: &[f32]) -> Arc<Track> {
        test_track_with_source(samples, TEST_SOURCE_TRACK_ID)
    }

    fn test_track_with_source(samples: &[f32], source_track_id: &str) -> Arc<Track> {
        Arc::new(Track {
            frames: Arc::from(
                samples
                    .iter()
                    .map(|sample| StereoFrame {
                        left: *sample,
                        right: *sample,
                    })
                    .collect::<Vec<_>>(),
            ),
            disk: None,
            sample_rate: 48_000,
            channels: 2,
            duration_seconds: samples.len() as f64 / 48_000.0,
            filename: "fixture.wav".to_string(),
            source_track_id: source_track_id.to_string(),
            waveform: Arc::from(vec![0.0; WAVEFORM_BINS]),
            stream: None,
            local_mp3: false,
        })
    }

    #[test]
    fn output_device_selection_uses_stable_id_after_enumeration_reorders() {
        let host_id = cpal::default_host().id();
        let selected_id = cpal::DeviceId::new(host_id, "external-output").to_string();
        let other_id = cpal::DeviceId::new(host_id, "system-output").to_string();
        let original_order = [other_id.clone(), selected_id.clone()];
        let refreshed_order = [
            (selected_id.clone(), "External interface".to_string()),
            (other_id, "System output".to_string()),
        ];

        assert_eq!(original_order[1], selected_id);
        let selected = resolve_output_device(
            &selected_id,
            || None,
            |requested_id| {
                let requested_id = requested_id.to_string();
                refreshed_order
                    .iter()
                    .find(|(device_id, _)| device_id == &requested_id)
                    .map(|(_, name)| name.clone())
            },
        )
        .expect("stable ID should resolve to the selected endpoint after reorder");

        assert_eq!(selected, "External interface");
    }

    #[test]
    fn output_device_selection_rejects_legacy_numeric_index_ids() {
        let lookup_called = std::cell::Cell::new(false);

        let error = resolve_output_device(
            "1",
            || None::<String>,
            |_| {
                lookup_called.set(true);
                None
            },
        )
        .expect_err("numeric indexes must not be accepted as stable device IDs");

        assert_eq!(
            error,
            "The selected output device ID is invalid. Refresh the device list and choose again."
        );
        assert!(!lookup_called.get());
    }

    #[test]
    fn output_device_selection_reports_missing_and_default_outputs() {
        let host_id = cpal::default_host().id();
        let missing_id = cpal::DeviceId::new(host_id, "removed-output").to_string();
        let missing = resolve_output_device(&missing_id, || None::<String>, |_| None)
            .expect_err("removed device should be reported");
        assert!(missing.contains("no longer available"));

        let selected_default = resolve_output_device(
            "default",
            || Some("System default".to_string()),
            |_| panic!("default selection must not perform stable-ID lookup"),
        )
        .expect("default output should resolve");
        assert_eq!(selected_default, "System default");

        let missing_default = resolve_output_device(
            "default",
            || None::<String>,
            |_| panic!("missing default selection must not perform stable-ID lookup"),
        )
        .expect_err("missing system default should be reported");
        assert!(missing_default.contains("No default audio output device"));
    }

    fn engine_with_command_queue(
        capacity: usize,
        loaded_tracks: [bool; 2],
        playing: [bool; 2],
    ) -> (Engine, Consumer<AudioCommand>) {
        let mut engine = Engine::new().unwrap();
        engine.selected_device = Some("test-output".to_string());
        let (command_sender, command_receiver) = RingBuffer::new(capacity);
        engine.command_sender = Some(command_sender);
        for deck in 0..2 {
            if loaded_tracks[deck] {
                let source_track_id = if deck == 0 {
                    TEST_SOURCE_TRACK_ID
                } else {
                    TEST_SOURCE_TRACK_ID_B
                };
                engine.settings.decks[deck].track =
                    Some(test_track_with_source(&[0.25; 48_000], source_track_id));
                engine.settings.decks[deck].generation = (deck + 1) as u64;
                engine.settings.decks[deck].playing = playing[deck];
                engine.telemetry.track_generation[deck].store((deck + 1) as u64, Ordering::Release);
                engine.telemetry.playing[deck].store(playing[deck], Ordering::Release);
                engine.settings.decks[deck].hot_cues[0] =
                    Some(default_hot_cue(0, if deck == 0 { 0.5 } else { 0.75 }));
            }
        }
        (engine, command_receiver)
    }

    #[test]
    #[ignore = "Set SAYT_TEST_MP3 to a local MP3 fixture"]
    fn local_mp3_load_publishes_waveform_and_seekable_capabilities() {
        let path = std::env::var_os("SAYT_TEST_MP3").expect("Set SAYT_TEST_MP3");
        let track = Arc::new(
            decode_local_mp3(Path::new(&path), &DecodeProgress::default())
                .unwrap()
                .unwrap(),
        );
        let (mut engine, _commands) = engine_with_command_queue(8, [false, false], [false, false]);
        engine.settings.decks[0].track = Some(track);
        engine.settings.decks[0].generation = 1;
        engine.telemetry.track_generation[0].store(1, Ordering::Release);

        let snapshot = engine.snapshot();
        let deck = &snapshot.deck_a;
        assert_eq!(deck.waveform.len(), WAVEFORM_BINS);
        assert!(deck.waveform.iter().any(|peak| *peak > 0.0));
        assert!(deck.duration_seconds > 0.0);
        let capabilities = deck.capabilities.as_ref().unwrap();
        assert!(capabilities.can_seek);
        assert!(capabilities.can_cue);
        assert!(capabilities.can_loop);
        assert!(capabilities.can_jog);
        assert!(capabilities.can_scratch);
        assert!(capabilities.can_pitch);
        assert!(capabilities.duration_known);
    }

    fn test_playback(track_a: Arc<Track>, track_b: Arc<Track>, crossfader: f32) -> PlaybackState {
        let mut settings = EngineSettings::default();
        settings.decks[0].track = Some(track_a);
        settings.decks[1].track = Some(track_b);
        settings.decks[0].playing = true;
        settings.decks[1].playing = true;
        settings.master_volume = 1.0;
        settings.crossfader = crossfader;
        PlaybackState::new(&settings, 48_000)
    }

    struct JogHarness {
        engine: Engine,
        playback: PlaybackState,
        commands: Consumer<AudioCommand>,
        retired: Producer<Arc<Track>>,
    }

    impl JogHarness {
        fn new(playing: bool) -> Self {
            let (mut engine, commands) =
                engine_with_command_queue(16, [true, true], [playing, false]);
            let samples: Vec<f32> = (0..48_000)
                .map(|index| 0.05 + index as f32 / 60_000.0)
                .collect();
            for (deck, settings) in engine.settings.decks.iter_mut().enumerate() {
                let source = if deck == 0 {
                    TEST_SOURCE_TRACK_ID
                } else {
                    TEST_SOURCE_TRACK_ID_B
                };
                settings.track = Some(test_track_with_source(&samples, source));
                settings.position_seconds = 0.25;
            }
            engine.settings.crossfader = 0.0;
            engine.settings.master_volume = 1.0;
            let playback = PlaybackState::new(&engine.settings, 48_000);
            let (retired, _) = RingBuffer::new(4);
            Self {
                engine,
                playback,
                commands,
                retired,
            }
        }

        fn update(
            &mut self,
            deck: usize,
            mode: JogMode,
            sequence: u64,
            offset: f64,
            velocity: f64,
            active: bool,
        ) {
            let source = if deck == 0 {
                TEST_SOURCE_TRACK_ID
            } else {
                TEST_SOURCE_TRACK_ID_B
            };
            self.engine
                .update_jog(
                    deck,
                    source,
                    JogUpdate {
                        generation: (deck + 1) as u64,
                        gesture_id: 10,
                        sequence,
                        mode,
                        active,
                        offset_seconds: offset,
                        velocity,
                    },
                )
                .unwrap();
        }

        fn render(&mut self) -> [f32; 1024] {
            let mut output = [0.0; 1024];
            render(
                &mut output,
                2,
                &mut self.playback,
                &mut self.commands,
                &mut self.retired,
                &self.engine.telemetry,
            );
            output
        }
    }

    #[test]
    fn vinyl_renders_forward_and_reverse_samples_while_transport_is_paused() {
        let mut harness = JogHarness::new(false);
        assert!(harness.render().iter().all(|sample| *sample == 0.0));
        harness.update(0, JogMode::Vinyl, 1, 0.1, 2.0, true);
        let forward = harness.render();
        assert!(forward[900] > forward[400] && forward[400] > 0.0);
        assert!(!harness.playback.decks[0].playing);
        let forward_position = harness.playback.decks[0].position_frames;
        harness.update(0, JogMode::Vinyl, 2, -0.1, -2.0, true);
        let reverse = harness.render();
        assert!(reverse[900] < reverse[400] && reverse[900] > 0.0);
        assert!(harness.playback.decks[0].position_frames < forward_position);
        assert_eq!(harness.playback.decks[1].position_frames, 12_000.0);
    }

    #[test]
    fn vinyl_holds_silence_and_releases_to_the_original_transport_state() {
        let mut harness = JogHarness::new(true);
        assert!(harness.render()[900] > 0.0);
        let position = harness.playback.decks[0].position_frames;
        harness.update(0, JogMode::Vinyl, 1, 0.0, 0.0, true);
        harness.render();
        let held = harness.render();
        assert!(held.iter().all(|sample| *sample == 0.0));
        assert_eq!(harness.playback.decks[0].position_frames, position);
        assert!(harness.playback.decks[0].playing);
        harness.update(0, JogMode::Vinyl, 2, 0.0, 0.0, false);
        let released = harness.render();
        assert!(released[900] > 0.0);
        assert!(harness.playback.decks[0].position_frames > position);
        assert!(harness.playback.decks[0].playing);
    }

    #[test]
    fn simultaneous_vinyl_gestures_render_independently_through_the_mixer() {
        let mut harness = JogHarness::new(false);
        harness.playback.deck_a_gain = 0.5;
        harness.playback.deck_b_gain = 0.5;
        harness.update(0, JogMode::Vinyl, 1, 0.1, 2.0, true);
        harness.update(1, JogMode::Vinyl, 1, -0.1, -2.0, true);
        assert!(harness.render()[900] > 0.0);
        assert!(harness.playback.decks[0].position_frames > 12_000.0);
        assert!(harness.playback.decks[1].position_frames < 12_000.0);
        harness.update(0, JogMode::Vinyl, 2, 0.1, 0.0, false);
        assert!(harness.render()[900] > 0.0);
        assert!(harness.playback.decks[0].jog.is_none());
        assert!(harness.playback.decks[1].jog.is_some());
        assert!(!harness.playback.decks[0].playing);
        assert!(!harness.playback.decks[1].playing);
    }

    #[test]
    fn vinyl_touch_and_release_blend_from_the_previous_output() {
        let mut harness = JogHarness::new(true);
        let motor = harness.render();
        let last_motor = motor[motor.len() - 1];
        harness.update(0, JogMode::Vinyl, 1, 0.0, 0.0, true);
        let touched = harness.render();
        assert!((touched[0] - last_motor).abs() < 0.000_01);
        assert!(touched[touched.len() - 1].abs() < 0.000_01);
        harness.update(0, JogMode::Vinyl, 2, 0.0, 0.0, false);
        let released = harness.render();
        assert!(released[0].abs() < 0.000_01);
        assert!(released[released.len() - 1] > 0.0);
    }

    #[test]
    fn cdj_bends_playing_motor_and_searches_silently_when_paused() {
        let mut playing = JogHarness::new(true);
        playing.update(0, JogMode::Cdj, 1, 0.05, 8.0, true);
        assert!(playing.render()[900] > 0.0);
        assert!(playing.playback.decks[0].playback_rate > 1.0);
        let mut paused = JogHarness::new(false);
        paused.update(0, JogMode::Cdj, 1, -0.05, -2.0, true);
        assert!(paused.render().iter().all(|sample| *sample == 0.0));
        assert_eq!(paused.playback.decks[0].position_frames, 9_600.0);
    }

    #[test]
    fn jog_release_watchdog_and_replacement_do_not_leave_a_deck_sounding() {
        let mut harness = JogHarness::new(false);
        harness.update(1, JogMode::Vinyl, 1, 0.1, 2.0, true);
        harness.playback.deck_a_gain = 0.0;
        harness.playback.deck_b_gain = 1.0;
        assert!(harness.render()[900] > 0.0);
        for _ in 0..50 {
            harness.render();
        }
        assert!(harness.playback.decks[1].jog.is_none());
        assert!(harness.render().iter().all(|sample| *sample == 0.0));
        harness.update(1, JogMode::Vinyl, 2, 0.2, 2.0, true);
        harness.render();
        assert!(harness.playback.decks[1].jog.is_none());
        let replacement = test_track(&[0.3; 1024]);
        harness
            .playback
            .apply(
                AudioCommand::LoadTrack {
                    deck: 1,
                    generation: 3,
                    track: replacement,
                },
                &mut harness.retired,
            )
            .unwrap_or_else(|_| panic!("retirement queue full"));
        harness.update(1, JogMode::Vinyl, 3, 0.0, 0.0, false);
        harness.render();
        assert!(harness.playback.decks[1].jog.is_none());
        assert_eq!(harness.playback.decks[1].position_frames, 0.0);
    }

    #[test]
    fn vinyl_respects_track_boundaries_and_rejects_stale_or_invalid_updates() {
        let mut harness = JogHarness::new(false);
        harness.playback.decks[0].position_frames = 47_999.0;
        harness.update(0, JogMode::Vinyl, 1, 0.5, 8.0, true);
        harness.render();
        assert!(harness.playback.decks[0].position_frames <= 48_000.0);
        harness.update(0, JogMode::Vinyl, 2, -1.0, -8.0, true);
        assert!(harness.render()[900] > 0.0);
        assert!(harness.playback.decks[0].position_frames >= 0.0);
        let update = JogUpdate {
            generation: 99,
            gesture_id: 11,
            sequence: 1,
            mode: JogMode::Vinyl,
            active: true,
            offset_seconds: 0.0,
            velocity: 0.0,
        };
        assert!(harness
            .engine
            .update_jog(0, TEST_SOURCE_TRACK_ID, update)
            .is_err());
        assert!(harness
            .engine
            .update_jog(
                0,
                TEST_SOURCE_TRACK_ID,
                JogUpdate {
                    generation: 1,
                    velocity: f64::NAN,
                    ..update
                }
            )
            .is_err());
    }

    #[test]
    fn equal_power_crossfader_routes_audio_to_the_expected_deck_at_each_end() {
        let (a_only, b_silent) = crossfader_gains(0.0);
        let (a_silent, b_only) = crossfader_gains(1.0);
        let (a_center, b_center) = crossfader_gains(0.5);
        assert_eq!((a_only, b_silent), (1.0, 0.0));
        assert!(a_silent.abs() < 1e-6 && (b_only - 1.0).abs() < 1e-6);
        assert!((a_center * a_center + b_center * b_center - 1.0).abs() < 1e-6);
    }

    #[test]
    fn render_outputs_deck_a_when_crossfader_is_fully_left() {
        let track_a = test_track(&[0.25; 64]);
        let track_b = test_track(&[0.75; 64]);
        let mut playback = test_playback(track_a, track_b, 0.0);
        let (_command_sender, mut commands) = RingBuffer::new(4);
        let (mut retired_tracks, _retired_consumer) = RingBuffer::new(4);
        let telemetry = Telemetry::default();
        let mut output = [0.0_f32; 8];

        render(
            &mut output,
            2,
            &mut playback,
            &mut commands,
            &mut retired_tracks,
            &telemetry,
        );

        assert!(output
            .iter()
            .all(|sample| (*sample - soft_limit(0.25)).abs() < 1e-5));
    }

    #[test]
    fn transport_commands_reach_the_callback_and_keep_decks_independent() {
        let (mut engine, mut commands) = engine_with_command_queue(8, [true, true], [false; 2]);
        let mut playback = PlaybackState::new(&engine.settings, 48_000);
        let (mut retired_tracks, _retired_consumer) = RingBuffer::new(4);
        let mut output = [0.0_f32; 8];

        engine.set_playing(0, true).unwrap();
        render(
            &mut output,
            2,
            &mut playback,
            &mut commands,
            &mut retired_tracks,
            &engine.telemetry,
        );
        assert!(output.iter().all(|sample| *sample > 0.0));
        assert!((playback.decks[0].position_frames - 4.0).abs() < f64::EPSILON);
        assert_eq!(playback.decks[1].position_frames, 0.0);
        let playing_snapshot = engine.snapshot();
        assert!(playing_snapshot.deck_a.playing);
        assert!((playing_snapshot.deck_a.position_seconds - 4.0 / 48_000.0).abs() < 1e-12);
        assert!(!playing_snapshot.deck_b.playing);

        engine.set_playing(0, false).unwrap();
        engine.set_playing(1, true).unwrap();
        render(
            &mut output,
            2,
            &mut playback,
            &mut commands,
            &mut retired_tracks,
            &engine.telemetry,
        );
        assert!((playback.decks[0].position_frames - 4.0).abs() < f64::EPSILON);
        assert!((playback.decks[1].position_frames - 4.0).abs() < f64::EPSILON);

        engine.seek(1, 0.25).unwrap();
        render(
            &mut output,
            2,
            &mut playback,
            &mut commands,
            &mut retired_tracks,
            &engine.telemetry,
        );
        assert!((playback.decks[1].position_frames - 12_004.0).abs() < f64::EPSILON);
        assert!((playback.decks[0].position_frames - 4.0).abs() < f64::EPSILON);
        let seek_snapshot = engine.snapshot();
        assert!((seek_snapshot.deck_b.position_seconds - 12_004.0 / 48_000.0).abs() < 1e-12);

        engine.stop(1).unwrap();
        render(
            &mut output,
            2,
            &mut playback,
            &mut commands,
            &mut retired_tracks,
            &engine.telemetry,
        );
        assert_eq!(playback.decks[1].position_frames, 0.0);
        assert!(!playback.decks[1].playing);
        assert!(!playback.decks[0].playing);
        let stopped_snapshot = engine.snapshot();
        assert_eq!(stopped_snapshot.deck_b.position_seconds, 0.0);
        assert!(!stopped_snapshot.deck_b.playing);
    }

    #[test]
    fn full_audio_queue_rejects_transport_without_mutating_the_other_deck() {
        let (mut engine, mut commands) = engine_with_command_queue(1, [true, true], [false; 2]);
        let mut playback = PlaybackState::new(&engine.settings, 48_000);
        let (mut retired_tracks, _retired_consumer) = RingBuffer::new(2);
        let mut output = [0.0_f32; 4];

        engine.set_playing(0, true).unwrap();
        let error = engine
            .set_playing(1, true)
            .expect_err("a full command queue must reject the unapplied play command");
        assert!(error.contains("queue is full"));
        assert!(!engine.settings.decks[1].playing);
        assert!(!engine.telemetry.playing[1].load(Ordering::Acquire));

        render(
            &mut output,
            2,
            &mut playback,
            &mut commands,
            &mut retired_tracks,
            &engine.telemetry,
        );
        assert!(playback.decks[0].playing);
        assert!(!playback.decks[1].playing);
    }

    #[test]
    fn sync_aligns_one_deck_to_the_other_manual_grid_in_one_command() {
        let (mut engine, mut commands) = engine_with_command_queue(4, [true, true], [false, false]);
        engine.settings.decks[0].manual_bpm = Some(120.0);
        engine.settings.decks[1].manual_bpm = Some(132.0);
        engine.telemetry.position_seconds[0].store(0.26_f64.to_bits(), Ordering::Release);
        engine.telemetry.position_seconds[1].store(0.125_f64.to_bits(), Ordering::Release);
        let mut playback = PlaybackState::new(&engine.settings, 48_000);
        let (mut retired_tracks, _retired_consumer) = RingBuffer::new(2);
        assert!(engine
            .sync_deck(0, "stale", TEST_SOURCE_TRACK_ID_B)
            .is_err());
        let snapshot = engine
            .sync_deck(0, TEST_SOURCE_TRACK_ID, TEST_SOURCE_TRACK_ID_B)
            .unwrap();
        assert!((snapshot.deck_a.pitch_percent - 10.0).abs() < 0.001);
        assert!((snapshot.deck_a.position_seconds - 0.1375).abs() < 0.0001);
        assert_eq!(snapshot.deck_b.pitch_percent, 0.0);
        process_commands(&mut playback, &mut commands, &mut retired_tracks);
        assert!((playback.decks[0].target_rate - 1.1).abs() < 0.0001);
        assert!((playback.decks[0].position_frames / 48_000.0 - 0.1375).abs() < 0.0001);
        assert_eq!(playback.decks[1].target_rate, 1.0);
    }

    #[test]
    fn sync_rejects_missing_grids_and_out_of_range_tempo() {
        let (mut engine, _commands) = engine_with_command_queue(1, [true, true], [false, false]);
        assert!(engine
            .sync_deck(0, TEST_SOURCE_TRACK_ID, TEST_SOURCE_TRACK_ID_B)
            .is_err());
        engine.settings.decks[0].manual_bpm = Some(100.0);
        engine.settings.decks[1].manual_bpm = Some(140.0);
        assert!(engine
            .sync_deck(0, TEST_SOURCE_TRACK_ID, TEST_SOURCE_TRACK_ID_B)
            .is_err());
        assert_eq!(engine.snapshot().deck_a.pitch_percent, 0.0);
    }

    #[test]
    fn color_filter_changes_only_the_selected_deck_and_rejects_invalid_values() {
        let (mut engine, mut commands) = engine_with_command_queue(4, [true, true], [true, true]);
        let mut playback = PlaybackState::new(&engine.settings, 48_000);
        let (mut retired_tracks, _retired_consumer) = RingBuffer::new(2);
        assert!(engine.set_color_filter(0, f32::NAN).is_err());
        assert!(engine.set_color_filter(1, 1.01).is_err());
        let snapshot = engine.set_color_filter(1, 0.8).unwrap();
        assert_eq!(snapshot.deck_a.color_filter, 0.0);
        assert_eq!(snapshot.deck_b.color_filter, 0.8);
        process_commands(&mut playback, &mut commands, &mut retired_tracks);
        let frame = StereoFrame {
            left: 1.0,
            right: 1.0,
        };
        let filtered = playback.decks[1].color_filter.process(frame);
        let unchanged = playback.decks[0].color_filter.process(frame);
        assert!(filtered.left < 0.1);
        assert_eq!(unchanged.left, 1.0);
    }

    #[test]
    fn full_queue_does_not_report_an_unapplied_color_filter() {
        let (mut engine, _commands) = engine_with_command_queue(1, [true, true], [false, false]);
        engine.set_color_filter(0, -0.5).unwrap();
        assert!(engine.set_color_filter(0, 0.5).is_err());
        assert_eq!(engine.snapshot().deck_a.color_filter, -0.5);
    }

    #[test]
    fn gain_and_crossfader_engine_commands_change_callback_output() {
        let (mut engine, mut commands) = engine_with_command_queue(8, [true, true], [true; 2]);
        engine.settings.decks[1].track = Some(test_track(&[0.75; 48_000]));
        let mut playback = PlaybackState::new(&engine.settings, 48_000);
        let (mut retired_tracks, _retired_consumer) = RingBuffer::new(4);
        let mut output = [0.0_f32; 8];

        engine.set_mixer(Some(1.0), Some(0.0)).unwrap();
        render(
            &mut output,
            2,
            &mut playback,
            &mut commands,
            &mut retired_tracks,
            &engine.telemetry,
        );
        assert!(output
            .iter()
            .all(|sample| (*sample - soft_limit(0.25)).abs() < 1e-5));

        engine.set_control(0, Some(0.5), None, None, None).unwrap();
        render(
            &mut output,
            2,
            &mut playback,
            &mut commands,
            &mut retired_tracks,
            &engine.telemetry,
        );
        assert!(output
            .iter()
            .all(|sample| (*sample - soft_limit(0.125)).abs() < 1e-5));

        engine.set_mixer(Some(1.0), Some(1.0)).unwrap();
        render(
            &mut output,
            2,
            &mut playback,
            &mut commands,
            &mut retired_tracks,
            &engine.telemetry,
        );
        assert!(output
            .iter()
            .all(|sample| (*sample - soft_limit(0.75)).abs() < 1e-5));
    }

    #[test]
    fn eq_engine_commands_change_their_rendered_frequency_bands() {
        fn render_tone_rms(
            tone_frequency: f32,
            low_eq_db: f32,
            mid_eq_db: f32,
            high_eq_db: f32,
        ) -> f64 {
            const SAMPLE_RATE: f32 = 48_000.0;
            const FRAME_COUNT: usize = 24_000;
            const WARMUP_FRAMES: usize = 4_000;

            let samples = (0..FRAME_COUNT)
                .map(|sample_index| {
                    (2.0 * std::f32::consts::PI * tone_frequency * sample_index as f32
                        / SAMPLE_RATE)
                        .sin()
                        * 0.1
                })
                .collect::<Vec<_>>();
            let (mut engine, mut commands) =
                engine_with_command_queue(4, [true, false], [true, false]);
            engine.settings.decks[0].track = Some(test_track(&samples));
            let mut playback = PlaybackState::new(&engine.settings, 48_000);
            let (mut retired_tracks, _retired_consumer) = RingBuffer::new(2);
            let mut output = vec![0.0_f32; FRAME_COUNT * 2];

            engine.set_mixer(Some(1.0), Some(0.0)).unwrap();
            engine
                .set_control(
                    0,
                    Some(1.0),
                    Some(low_eq_db),
                    Some(mid_eq_db),
                    Some(high_eq_db),
                )
                .unwrap();
            render(
                &mut output,
                2,
                &mut playback,
                &mut commands,
                &mut retired_tracks,
                &engine.telemetry,
            );

            let measured = output
                .iter()
                .skip(WARMUP_FRAMES * 2)
                .step_by(2)
                .map(|sample| f64::from(sample * sample))
                .sum::<f64>();
            (measured / f64::from((FRAME_COUNT - WARMUP_FRAMES) as u32)).sqrt()
        }

        let low_unity = render_tone_rms(60.0, 0.0, 0.0, 0.0);
        let low_boosted = render_tone_rms(60.0, 12.0, 0.0, 0.0);
        assert!(
            low_boosted > low_unity * 2.5,
            "low: unity={low_unity}, boosted={low_boosted}"
        );

        let mid_unity = render_tone_rms(1_000.0, 0.0, 0.0, 0.0);
        let mid_boosted = render_tone_rms(1_000.0, 0.0, 12.0, 0.0);
        assert!(
            mid_boosted > mid_unity * 2.5,
            "mid: unity={mid_unity}, boosted={mid_boosted}"
        );

        let high_unity = render_tone_rms(12_000.0, 0.0, 0.0, 0.0);
        let high_boosted = render_tone_rms(12_000.0, 0.0, 0.0, 12.0);
        assert!(
            high_boosted > high_unity * 2.5,
            "high: unity={high_unity}, boosted={high_boosted}"
        );
    }

    #[test]
    fn snapshot_ignores_telemetry_from_a_replaced_track() {
        let mut engine = Engine::new().unwrap();
        engine.settings.decks[0].track = Some(test_track(&[0.25; 48_000]));
        engine.settings.decks[0].generation = 2;
        engine.telemetry.position_seconds[0].store(1.0_f64.to_bits(), Ordering::Release);
        engine.telemetry.playing[0].store(true, Ordering::Release);
        engine.telemetry.track_generation[0].store(1, Ordering::Release);

        let deck = engine.snapshot_deck(0);
        assert_eq!(deck.position_seconds, 0.0);
        assert!(!deck.playing);
    }

    #[test]
    fn hot_cues_trigger_generation_bound_seeks_on_both_decks_and_preserve_play_state() {
        let (mut engine, mut commands) = engine_with_command_queue(4, [true, true], [false, true]);

        let paused = engine.trigger_hot_cue(0, 0, TEST_SOURCE_TRACK_ID).unwrap();
        let playing = engine
            .trigger_hot_cue(1, 0, TEST_SOURCE_TRACK_ID_B)
            .unwrap();

        assert_eq!(paused.deck_a.position_seconds, 0.5);
        assert!(!paused.deck_a.playing);
        assert_eq!(paused.deck_a.active_hot_cue_slot, Some(0));
        assert_eq!(playing.deck_b.position_seconds, 0.75);
        assert!(playing.deck_b.playing);
        assert_eq!(playing.deck_b.active_hot_cue_slot, Some(0));
        assert!(matches!(
            commands.pop(),
            Ok(AudioCommand::Seek {
                deck: 0,
                generation: 1,
                position: 0.5
            })
        ));
        assert!(matches!(
            commands.pop(),
            Ok(AudioCommand::Seek {
                deck: 1,
                generation: 2,
                position: 0.75
            })
        ));
    }

    #[test]
    fn hot_cue_trigger_rejects_stale_identity_empty_slots_and_unloaded_decks() {
        let (mut engine, mut commands) = engine_with_command_queue(4, [true, false], [false; 2]);

        assert!(engine.trigger_hot_cue(0, 0, "sha256:stale").is_err());
        assert!(engine.trigger_hot_cue(0, 8, TEST_SOURCE_TRACK_ID).is_err());
        assert!(engine.trigger_hot_cue(1, 0, TEST_SOURCE_TRACK_ID).is_err());
        assert!(commands.pop().is_err());
    }

    #[test]
    fn active_cue_feedback_survives_playback_and_clears_on_stop() {
        let (mut engine, _) = engine_with_command_queue(4, [true, false], [true, false]);
        engine.trigger_hot_cue(0, 0, TEST_SOURCE_TRACK_ID).unwrap();
        engine.telemetry.position_seconds[0].store(0.8_f64.to_bits(), Ordering::Release);

        let playing_snapshot = engine.snapshot();
        assert_eq!(playing_snapshot.deck_a.position_seconds, 0.8);
        assert_eq!(playing_snapshot.deck_a.active_hot_cue_slot, Some(0));

        let stopped_snapshot = engine.stop(0).unwrap();
        assert_eq!(stopped_snapshot.deck_a.active_hot_cue_slot, None);
    }

    #[test]
    fn hot_cue_updates_are_deck_local_and_reject_stale_or_invalid_data() {
        let (mut engine, _) = engine_with_command_queue(4, [true, true], [false; 2]);
        let mut deck_a_cues = empty_hot_cue_slots();
        deck_a_cues[2] = Some(HotCue {
            name: "Intro".to_string(),
            color: HotCueColor::Violet,
            position_seconds: 0.75,
        });

        assert!(engine
            .set_hot_cues(0, "sha256:stale", deck_a_cues.clone(), None)
            .is_err());
        let mut invalid_cues = deck_a_cues.clone();
        invalid_cues[2].as_mut().unwrap().position_seconds = 2.0;
        assert!(engine
            .set_hot_cues(0, TEST_SOURCE_TRACK_ID, invalid_cues, None)
            .is_err());

        let updated = engine
            .set_hot_cues(0, TEST_SOURCE_TRACK_ID, deck_a_cues, None)
            .unwrap();
        assert_eq!(updated.deck_a.hot_cues[2].as_ref().unwrap().name, "Intro");
        assert!(updated.deck_b.hot_cues[2].is_none());
        assert_eq!(
            updated.deck_b.hot_cues[0]
                .as_ref()
                .unwrap()
                .position_seconds,
            0.75
        );
    }

    #[test]
    fn manual_loop_size_is_track_bound_and_does_not_change_the_other_deck() {
        let (mut engine, mut commands) = engine_with_command_queue(4, [true, true], [false; 2]);
        engine.telemetry.position_seconds[0].store(0.25_f64.to_bits(), Ordering::Release);

        let snapshot = engine
            .set_loop_size(0, TEST_SOURCE_TRACK_ID, 0.5)
            .expect("a valid loop fits the source track");

        assert_eq!(snapshot.deck_a.loop_in_seconds, Some(0.25));
        assert_eq!(snapshot.deck_a.loop_out_seconds, Some(0.75));
        assert_eq!(snapshot.deck_a.loop_size_seconds, 0.5);
        assert!(snapshot.deck_a.loop_active);
        assert_eq!(snapshot.deck_b.loop_in_seconds, None);
        assert!(!snapshot.deck_b.loop_active);
        assert!(matches!(
            commands.pop(),
            Ok(AudioCommand::SetManualLoop {
                deck: 0,
                generation: 1,
                loop_in_seconds: 0.25,
                loop_out_seconds: 0.75,
            })
        ));
    }

    #[test]
    fn manual_bpm_is_validated_and_scoped_to_its_loaded_deck() {
        let (mut engine, mut commands) = engine_with_command_queue(4, [true, true], [false; 2]);

        let deck_a = engine
            .set_manual_bpm(0, TEST_SOURCE_TRACK_ID, 124.5)
            .expect("a valid manual BPM should be accepted");
        let deck_b = engine
            .set_manual_bpm(1, TEST_SOURCE_TRACK_ID_B, 90.0)
            .expect("Deck B owns its own manual BPM");

        assert_eq!(deck_a.deck_a.manual_bpm, Some(124.5));
        assert_eq!(deck_a.deck_b.manual_bpm, None);
        assert_eq!(deck_b.deck_a.manual_bpm, Some(124.5));
        assert_eq!(deck_b.deck_b.manual_bpm, Some(90.0));
        assert!(engine.set_manual_bpm(0, "sha256:stale", 120.0).is_err());
        assert!(engine
            .set_manual_bpm(0, TEST_SOURCE_TRACK_ID, f64::NAN)
            .is_err());
        assert!(engine
            .set_manual_bpm(0, TEST_SOURCE_TRACK_ID, 301.0)
            .is_err());
        assert!(commands.pop().is_err());
    }

    #[test]
    fn replacing_a_track_resets_manual_tempo_and_deck_local_performance_state() {
        let mut settings = DeckSettings {
            manual_bpm: Some(124.0),
            loop_in_seconds: Some(1.0),
            loop_out_seconds: Some(2.0),
            loop_active: true,
            ..DeckSettings::default()
        };
        settings.hot_cues[0] = Some(default_hot_cue(0, 1.0));

        settings.reset_for_new_track();

        assert_eq!(settings.manual_bpm, None);
        assert_eq!(settings.loop_in_seconds, None);
        assert_eq!(settings.loop_out_seconds, None);
        assert!(!settings.loop_active);
        assert!(settings.hot_cues.iter().all(Option::is_none));
        assert_eq!(settings.position_seconds, 0.0);
    }

    #[test]
    fn beat_jump_moves_by_manual_beats_and_clamps_to_track_bounds() {
        let (mut engine, mut commands) = engine_with_command_queue(8, [true, false], [false; 2]);
        engine
            .set_manual_bpm(0, TEST_SOURCE_TRACK_ID, 120.0)
            .unwrap();
        engine.telemetry.position_seconds[0].store(0.25_f64.to_bits(), Ordering::Release);

        let forward = engine
            .beat_jump(0, TEST_SOURCE_TRACK_ID, 1.0)
            .expect("one beat is half a second at 120 BPM");
        assert_eq!(forward.deck_a.position_seconds, 0.75);
        assert!(matches!(
            commands.pop(),
            Ok(AudioCommand::Seek {
                deck: 0,
                generation: 1,
                position: 0.75,
            })
        ));

        engine.telemetry.position_seconds[0].store(0.75_f64.to_bits(), Ordering::Release);
        let backward = engine
            .beat_jump(0, TEST_SOURCE_TRACK_ID, -2.0)
            .expect("negative beat jump moves toward the beginning");
        assert_eq!(backward.deck_a.position_seconds, 0.0);
        assert!(matches!(
            commands.pop(),
            Ok(AudioCommand::Seek {
                deck: 0,
                generation: 1,
                position: 0.0,
            })
        ));
    }

    #[test]
    fn beat_jump_requires_manual_tempo_identity_and_an_exposed_step() {
        let (mut engine, mut commands) = engine_with_command_queue(4, [true, true], [false; 2]);
        assert!(engine.beat_jump(0, TEST_SOURCE_TRACK_ID, 1.0).is_err());
        assert!(engine.beat_jump(0, "sha256:stale", 1.0).is_err());
        engine
            .set_manual_bpm(0, TEST_SOURCE_TRACK_ID, 120.0)
            .unwrap();
        assert!(engine.beat_jump(0, TEST_SOURCE_TRACK_ID, 3.0).is_err());
        assert!(commands.pop().is_err());
    }

    #[test]
    fn begin_loop_roll_requires_playback_manual_tempo_and_valid_region() {
        let (mut engine, mut commands) = engine_with_command_queue(4, [true, true], [true, false]);
        engine.telemetry.position_seconds[0].store(0.25_f64.to_bits(), Ordering::Release);
        assert!(engine
            .begin_loop_roll(0, TEST_SOURCE_TRACK_ID, 1.0)
            .unwrap_err()
            .contains("Enter this deck's BPM"));
        engine
            .set_manual_bpm(0, TEST_SOURCE_TRACK_ID, 120.0)
            .unwrap();
        engine
            .set_manual_bpm(1, TEST_SOURCE_TRACK_ID_B, 120.0)
            .unwrap();
        assert!(engine
            .begin_loop_roll(1, TEST_SOURCE_TRACK_ID_B, 1.0)
            .unwrap_err()
            .contains("Start playback"));
        assert!(engine
            .begin_loop_roll(0, "sha256:stale", 1.0)
            .unwrap_err()
            .contains("changed tracks"));

        let snapshot = engine
            .begin_loop_roll(0, TEST_SOURCE_TRACK_ID, 1.0)
            .expect("one beat at 120 BPM fits from the current playhead");
        assert_eq!(snapshot.deck_a.manual_bpm, Some(120.0));
        assert!(matches!(
            commands.pop(),
            Ok(AudioCommand::BeginLoopRoll {
                deck: 0,
                generation: 1,
                start_position_seconds: 0.25,
                duration_seconds: 0.5,
            })
        ));
    }

    #[test]
    fn full_audio_queue_rejects_loop_roll_without_claiming_it_started() {
        let (mut engine, _commands) = engine_with_command_queue(1, [true, false], [true, false]);
        engine
            .set_manual_bpm(0, TEST_SOURCE_TRACK_ID, 120.0)
            .unwrap();
        engine
            .enqueue(AudioCommand::Stop { deck: 0 })
            .expect("fill the bounded audio queue");

        let error = engine
            .begin_loop_roll(0, TEST_SOURCE_TRACK_ID, 1.0)
            .expect_err("a full queue must report the unapplied roll");

        assert!(error.contains("queue is full"));
        assert!(!engine.snapshot().deck_a.loop_roll_active);
    }

    #[test]
    fn callback_loop_roll_wraps_samples_and_release_restores_slip_position() {
        let mut settings = EngineSettings::default();
        settings.decks[0].track = Some(test_track(&vec![0.25; 5_000]));
        settings.decks[0].generation = 3;
        settings.decks[0].playing = true;
        let mut playback = PlaybackState::new(&settings, 48_000);
        playback.decks[0].position_frames = 2.0;
        let (mut retired_tracks, _retired_consumer) = RingBuffer::new(1);

        assert!(playback
            .apply(
                AudioCommand::BeginLoopRoll {
                    deck: 0,
                    generation: 3,
                    start_position_seconds: 2.0 / 48_000.0,
                    duration_seconds: 0.05,
                },
                &mut retired_tracks,
            )
            .is_ok());
        for _ in 0..2_410 {
            let frame = next_deck_frame(&mut playback.decks[0], 48_000.0);
            assert!(frame.left > 0.0);
        }

        let roll = playback.decks[0]
            .loop_roll
            .expect("roll remains active while held");
        assert!((playback.decks[0].position_frames - 12.0).abs() < 1.0e-9);
        assert!((roll.resume_position_frames - 2_412.0).abs() < 1.0e-9);

        assert!(playback
            .apply(
                AudioCommand::EndLoopRoll {
                    deck: 0,
                    generation: 3,
                },
                &mut retired_tracks,
            )
            .is_ok());
        assert!(playback.decks[0].loop_roll.is_none());
        assert!((playback.decks[0].position_frames - 2_412.0).abs() < 1.0e-9);
        assert!(playback.decks[0].playing);
    }

    #[test]
    fn callback_ignores_a_loop_roll_command_from_a_replaced_generation() {
        let mut settings = EngineSettings::default();
        settings.decks[0].track = Some(test_track(&vec![0.25; 5_000]));
        settings.decks[0].generation = 8;
        settings.decks[0].playing = true;
        let mut playback = PlaybackState::new(&settings, 48_000);
        let (mut retired_tracks, _retired_consumer) = RingBuffer::new(1);

        assert!(playback
            .apply(
                AudioCommand::BeginLoopRoll {
                    deck: 0,
                    generation: 7,
                    start_position_seconds: 0.0,
                    duration_seconds: 0.5,
                },
                &mut retired_tracks,
            )
            .is_ok());
        assert!(playback.decks[0].loop_roll.is_none());

        assert!(playback
            .apply(
                AudioCommand::EndLoopRoll {
                    deck: 0,
                    generation: 7,
                },
                &mut retired_tracks,
            )
            .is_ok());
        assert!(playback.decks[0].loop_roll.is_none());
        assert_eq!(playback.decks[0].position_frames, 0.0);
    }

    #[test]
    fn pause_and_seek_cancel_loop_roll_without_leaving_held_state() {
        let mut settings = EngineSettings::default();
        settings.decks[0].track = Some(test_track(&vec![0.25; 5_000]));
        settings.decks[0].generation = 4;
        settings.decks[0].playing = true;
        let mut playback = PlaybackState::new(&settings, 48_000);
        playback.decks[0].position_frames = 100.0;
        playback.decks[0].loop_roll = Some(PlaybackLoopRoll {
            loop_in_frames: 100.0,
            loop_out_frames: 2_500.0,
            resume_position_frames: 500.0,
        });
        let (mut retired_tracks, _retired_consumer) = RingBuffer::new(1);

        assert!(playback
            .apply(
                AudioCommand::SetPlaying {
                    deck: 0,
                    playing: false,
                },
                &mut retired_tracks,
            )
            .is_ok());
        assert_eq!(playback.decks[0].position_frames, 500.0);
        assert!(!playback.decks[0].playing);
        assert!(playback.decks[0].loop_roll.is_none());

        playback.decks[0].playing = true;
        playback.decks[0].loop_roll = Some(PlaybackLoopRoll {
            loop_in_frames: 500.0,
            loop_out_frames: 2_900.0,
            resume_position_frames: 900.0,
        });
        assert!(playback
            .apply(
                AudioCommand::Seek {
                    deck: 0,
                    generation: 4,
                    position: 0.025,
                },
                &mut retired_tracks,
            )
            .is_ok());
        assert_eq!(playback.decks[0].position_frames, 1_200.0);
        assert!(playback.decks[0].loop_roll.is_none());
    }

    #[test]
    fn callback_telemetry_keeps_natural_playhead_while_loop_roll_audio_wraps() {
        let mut settings = EngineSettings::default();
        settings.decks[0].track = Some(test_track(&vec![0.25; 5_000]));
        settings.decks[0].generation = 7;
        settings.decks[0].playing = true;
        let mut playback = PlaybackState::new(&settings, 48_000);
        playback.decks[0].position_frames = 110.0;
        playback.decks[0].loop_roll = Some(PlaybackLoopRoll {
            loop_in_frames: 100.0,
            loop_out_frames: 200.0,
            resume_position_frames: 1_000.0,
        });
        let (_command_sender, mut commands) = RingBuffer::new(1);
        let (mut retired_tracks, _retired_consumer) = RingBuffer::new(1);
        let telemetry = Telemetry::default();
        let mut output = [0.0_f32; 2];

        render(
            &mut output,
            2,
            &mut playback,
            &mut commands,
            &mut retired_tracks,
            &telemetry,
        );

        let observed_position =
            f64::from_bits(telemetry.position_seconds[0].load(Ordering::Acquire));
        assert!((observed_position - 1_001.0 / 48_000.0).abs() < 1.0e-12);
        assert!(telemetry.loop_roll_active[0].load(Ordering::Acquire));
    }

    #[test]
    fn loop_roll_release_at_track_end_stops_at_natural_track_end() {
        let mut settings = EngineSettings::default();
        settings.decks[0].track = Some(test_track(&[0.25; 16]));
        settings.decks[0].generation = 9;
        settings.decks[0].playing = true;
        let mut playback = PlaybackState::new(&settings, 48_000);
        playback.decks[0].position_frames = 4.0;
        playback.decks[0].loop_roll = Some(PlaybackLoopRoll {
            loop_in_frames: 4.0,
            loop_out_frames: 8.0,
            resume_position_frames: 16.0,
        });
        let (mut retired_tracks, _retired_consumer) = RingBuffer::new(1);

        assert!(playback
            .apply(
                AudioCommand::EndLoopRoll {
                    deck: 0,
                    generation: 9,
                },
                &mut retired_tracks,
            )
            .is_ok());

        assert_eq!(playback.decks[0].position_frames, 16.0);
        assert!(!playback.decks[0].playing);
        assert!(playback.decks[0].loop_roll.is_none());
    }

    #[test]
    fn manual_loop_markers_reject_missing_stale_and_invalid_commands() {
        let (mut engine, mut commands) = engine_with_command_queue(8, [true, false], [false; 2]);

        assert!(engine.set_loop_out(0, TEST_SOURCE_TRACK_ID).is_err());
        assert!(engine.set_loop_in(1, TEST_SOURCE_TRACK_ID).is_err());
        assert!(engine.set_loop_in(0, "sha256:stale").is_err());
        assert!(engine
            .set_loop_size(0, TEST_SOURCE_TRACK_ID, f64::NAN)
            .is_err());
        assert!(commands.pop().is_err());

        engine.telemetry.position_seconds[0].store(0.2_f64.to_bits(), Ordering::Release);
        let loop_in = engine.set_loop_in(0, TEST_SOURCE_TRACK_ID).unwrap();
        assert_eq!(loop_in.deck_a.loop_in_seconds, Some(0.2));
        engine.telemetry.position_seconds[0].store(0.8_f64.to_bits(), Ordering::Release);
        let loop_out = engine.set_loop_out(0, TEST_SOURCE_TRACK_ID).unwrap();
        assert_eq!(loop_out.deck_a.loop_out_seconds, Some(0.8));
        assert!((loop_out.deck_a.loop_size_seconds - 0.6).abs() < f64::EPSILON);
        assert!(loop_out.deck_a.loop_active);
    }

    #[test]
    fn full_audio_queue_rejects_manual_loop_without_mutating_snapshot() {
        let (mut engine, _commands) = engine_with_command_queue(1, [true, false], [false; 2]);
        engine
            .enqueue(AudioCommand::Stop { deck: 0 })
            .expect("fill the bounded audio queue");
        let before = engine.snapshot();

        let error = engine
            .set_loop_size(0, TEST_SOURCE_TRACK_ID, 0.25)
            .expect_err("a full queue must report that the loop was not applied");

        assert!(error.contains("queue is full"));
        let after = engine.snapshot();
        assert_eq!(after.deck_a.loop_in_seconds, before.deck_a.loop_in_seconds);
        assert_eq!(
            after.deck_a.loop_out_seconds,
            before.deck_a.loop_out_seconds
        );
        assert!(!after.deck_a.loop_active);
    }

    #[test]
    fn callback_wraps_at_loop_out_before_reading_the_next_track_frame() {
        let mut settings = EngineSettings::default();
        settings.decks[0].track = Some(test_track(
            &(0..10).map(|i| i as f32 / 10.0).collect::<Vec<_>>(),
        ));
        settings.decks[0].playing = true;
        let mut playback = PlaybackState::new(&settings, 48_000);
        playback.decks[0].position_frames = 5.0;
        playback.decks[0].manual_loop = Some(PlaybackLoop {
            loop_in_frames: 2.0,
            loop_out_frames: 5.0,
            active: true,
            release_pending: false,
        });

        let frame = next_deck_frame(&mut playback.decks[0], 48_000.0);

        assert!(frame.left > 0.0);
        assert_eq!(playback.decks[0].position_frames, 3.0);
        assert!(playback.decks[0].playing);
    }

    #[test]
    fn callback_releases_a_playing_loop_after_its_next_boundary() {
        let mut settings = EngineSettings::default();
        settings.decks[0].track = Some(test_track(&[0.1; 10]));
        settings.decks[0].playing = true;
        let mut playback = PlaybackState::new(&settings, 48_000);
        playback.decks[0].position_frames = 4.0;
        playback.decks[0].manual_loop = Some(PlaybackLoop {
            loop_in_frames: 2.0,
            loop_out_frames: 5.0,
            active: true,
            release_pending: true,
        });

        next_deck_frame(&mut playback.decks[0], 48_000.0);

        let manual_loop = playback.decks[0].manual_loop.unwrap();
        assert!(!manual_loop.active);
        assert!(!manual_loop.release_pending);
        assert_eq!(playback.decks[0].position_frames, 5.0);
        assert!(playback.decks[0].playing);
    }

    #[test]
    fn releasing_a_paused_loop_uses_current_engine_play_state() {
        let (mut engine, mut commands) = engine_with_command_queue(4, [true, false], [false; 2]);
        engine.settings.decks[0].playing = true;
        engine.settings.decks[0].loop_in_seconds = Some(0.2);
        engine.settings.decks[0].loop_out_seconds = Some(0.7);
        engine.settings.decks[0].loop_active = true;
        engine.telemetry.loop_active[0].store(true, Ordering::Release);

        let snapshot = engine.release_loop(0, TEST_SOURCE_TRACK_ID).unwrap();

        assert!(!snapshot.deck_a.loop_active);
        assert!(!snapshot.deck_a.loop_release_pending);
        assert!(matches!(
            commands.pop(),
            Ok(AudioCommand::ReleaseManualLoop {
                deck: 0,
                generation: 1
            })
        ));
    }

    #[test]
    fn releasing_a_playing_loop_marks_release_pending_until_callback_boundary() {
        let (mut engine, mut commands) = engine_with_command_queue(4, [true, false], [true, false]);
        engine.settings.decks[0].loop_in_seconds = Some(0.2);
        engine.settings.decks[0].loop_out_seconds = Some(0.7);
        engine.settings.decks[0].loop_active = true;
        engine.telemetry.loop_active[0].store(true, Ordering::Release);

        let snapshot = engine.release_loop(0, TEST_SOURCE_TRACK_ID).unwrap();

        assert!(snapshot.deck_a.loop_active);
        assert!(snapshot.deck_a.loop_release_pending);
        assert!(matches!(
            commands.pop(),
            Ok(AudioCommand::ReleaseManualLoop {
                deck: 0,
                generation: 1
            })
        ));
    }

    #[test]
    fn full_audio_queue_reports_failed_cue_trigger_without_changing_snapshot() {
        let (mut engine, _commands) = engine_with_command_queue(1, [true, false], [false; 2]);
        engine
            .enqueue(AudioCommand::Stop { deck: 0 })
            .expect("fill the bounded audio queue");

        let error = engine
            .trigger_hot_cue(0, 0, TEST_SOURCE_TRACK_ID)
            .expect_err("a full queue must not claim cue success");
        assert!(error.contains("queue is full"));
        let snapshot = engine.snapshot();
        assert_eq!(snapshot.deck_a.position_seconds, 0.0);
        assert_eq!(snapshot.deck_a.active_hot_cue_slot, None);
    }

    #[test]
    fn callback_ignores_a_seek_for_a_replaced_track_generation() {
        let mut settings = EngineSettings::default();
        settings.decks[0].track = Some(test_track(&[0.25; 48_000]));
        settings.decks[0].generation = 9;
        let mut playback = PlaybackState::new(&settings, 48_000);
        let (mut retired_tracks, _retired_consumer) = RingBuffer::new(1);

        assert!(playback
            .apply(
                AudioCommand::Seek {
                    deck: 0,
                    generation: 8,
                    position: 0.75,
                },
                &mut retired_tracks,
            )
            .is_ok());

        assert_eq!(playback.decks[0].position_frames, 0.0);
    }

    #[test]
    fn callback_ignores_a_manual_loop_for_a_replaced_track_generation() {
        let mut settings = EngineSettings::default();
        settings.decks[0].track = Some(test_track(&[0.25; 48_000]));
        settings.decks[0].generation = 9;
        let mut playback = PlaybackState::new(&settings, 48_000);
        let (mut retired_tracks, _retired_consumer) = RingBuffer::new(1);

        assert!(playback
            .apply(
                AudioCommand::SetManualLoop {
                    deck: 0,
                    generation: 8,
                    loop_in_seconds: 0.1,
                    loop_out_seconds: 0.6,
                },
                &mut retired_tracks,
            )
            .is_ok());

        assert!(playback.decks[0].manual_loop.is_none());
    }

    #[test]
    fn render_fills_partial_output_frame_with_equilibrium() {
        let mut playback = test_playback(test_track(&[0.25; 4]), test_track(&[0.75; 4]), 0.0);
        let (_command_sender, mut commands) = RingBuffer::new(4);
        let (mut retired_tracks, _retired_consumer) = RingBuffer::new(4);
        let telemetry = Telemetry::default();
        let mut output = [1.0_f32; 3];

        render(
            &mut output,
            2,
            &mut playback,
            &mut commands,
            &mut retired_tracks,
            &telemetry,
        );

        assert_eq!(output[2], 0.0);
    }

    #[test]
    fn replacement_waits_when_retired_track_queue_is_full() {
        let existing = test_track(&[0.1; 4]);
        let replacement = test_track(&[0.9; 4]);
        let mut playback = PlaybackState::new(&EngineSettings::default(), 48_000);
        playback.decks[0].track = Some(Arc::clone(&existing));

        let (mut command_sender, mut command_consumer) = RingBuffer::new(4);
        assert!(command_sender
            .push(AudioCommand::LoadTrack {
                deck: 0,
                generation: 0,
                track: Arc::clone(&replacement),
            })
            .is_ok());
        let (mut retired_sender, _retired_consumer) = RingBuffer::new(1);
        assert!(retired_sender.push(test_track(&[0.2; 4])).is_ok());

        process_commands(&mut playback, &mut command_consumer, &mut retired_sender);

        assert!(Arc::ptr_eq(
            playback.decks[0].track.as_ref().unwrap(),
            &existing
        ));
        assert!(playback.pending_command.is_some());
    }

    #[test]
    fn limiter_bounds_hot_input() {
        assert!(soft_limit(12.0).abs() <= 1.0);
        assert!(soft_limit(-12.0).abs() <= 1.0);
        assert_eq!(soft_limit(0.0), 0.0);
    }

    #[test]
    fn control_values_reject_non_finite_and_clamp_boundaries() {
        assert!(validated_control(Some(f32::NAN), 0.0, -12.0, 12.0, "EQ").is_err());
        assert_eq!(
            validated_control(Some(100.0), 0.0, -12.0, 12.0, "EQ").unwrap(),
            12.0
        );
        assert_eq!(validate_deck(1), Ok(()));
        assert!(validate_deck(2).is_err());
    }

    #[test]
    fn replacement_stream_is_attempted_after_pause_failure() {
        let previous_stream = ();
        let mut open_attempted = false;

        let result = attempt_output_replacement(
            Some(previous_stream),
            Some("Could not pause the current output device".to_string()),
            || {
                open_attempted = true;
                Ok("replacement")
            },
            |_| panic!("a successful replacement must not resume the previous stream"),
        );

        assert!(open_attempted);
        assert_eq!(result.unwrap(), "replacement");
    }

    #[test]
    fn failed_replacement_resumes_the_previous_stream_when_possible() {
        let previous_stream = ();
        let mut resume_attempted = false;

        let (failure, previous_stream) = attempt_output_replacement::<(), _>(
            Some(previous_stream),
            None,
            || Err("replacement unavailable".to_string()),
            |_| {
                resume_attempted = true;
                Ok(())
            },
        )
        .expect_err("failed replacement is reported");

        assert!(resume_attempted);
        assert!(previous_stream.is_some());
        assert!(failure.previous_stream_usable);
        assert!(failure.message.contains("replacement unavailable"));
        assert!(failure
            .message
            .contains("previous audio output stream was resumed"));
    }

    #[test]
    fn failed_replacement_reports_when_previous_stream_cannot_resume() {
        let previous_stream = ();

        let (failure, previous_stream) = attempt_output_replacement::<(), _>(
            Some(previous_stream),
            Some("pause failed".to_string()),
            || Err("replacement unavailable".to_string()),
            |_| Err("resume failed".to_string()),
        )
        .expect_err("failed replacement is reported");

        assert!(previous_stream.is_some());
        assert!(!failure.previous_stream_usable);
        assert!(failure.message.contains("replacement unavailable"));
        assert!(failure.message.contains("pause failed"));
        assert!(failure.message.contains("resume failed"));
        assert!(failure.message.contains("could not be resumed"));
    }

    #[test]
    fn failed_initial_selection_reports_that_no_previous_stream_is_available() {
        let (failure, previous_stream) = attempt_output_replacement::<(), ()>(
            None,
            None,
            || Err("no default output device".to_string()),
            |_| panic!("there is no previous stream to resume"),
        )
        .expect_err("failed initial selection is reported");

        assert!(previous_stream.is_none());
        assert!(!failure.previous_stream_usable);
        assert!(failure.message.contains("no default output device"));
        assert!(failure.message.contains("No previous audio output stream"));
    }
}
