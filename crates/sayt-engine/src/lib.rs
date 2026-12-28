//! Two-deck native audio engine with bounded command transport.

mod beat_performance;
mod decode_progress;
mod decoder;
mod disk_pcm;
mod dsp;
mod engine;
mod hot_cue;
mod jog;
mod manual_loop;
mod provider;
mod stream;
mod studio_render;

pub use beat_performance::{
    beat_duration_seconds, validate_beat_jump_size, validate_loop_roll_region,
    validate_loop_roll_size, validate_manual_bpm, BEAT_JUMP_SIZES, LOOP_ROLL_SIZES_BEATS,
    MAX_MANUAL_BPM, MIN_MANUAL_BPM,
};
pub use decode_progress::{DecodeProgress, DecodeProgressSnapshot};
pub use engine::{
    DeckCapabilities, DeckSnapshot, DeckSourceKind, DeviceInfo, Engine, MixerSnapshot,
    PreparedLocalTrack,
};
pub use hot_cue::{
    default_hot_cue, empty_hot_cue_slots, validate_hot_cue, validate_hot_cue_slots, HotCue,
    HotCueColor, HotCueSlots, HOT_CUE_NAME_MAX_CHARS, HOT_CUE_SLOT_COUNT,
};
pub use jog::{JogMode, JogUpdate};
pub use manual_loop::{
    validate_manual_loop, DEFAULT_MANUAL_LOOP_SIZE_SECONDS, MIN_MANUAL_LOOP_DURATION_SECONDS,
};
pub use provider::{audio_providers, ProviderDescriptor, ProviderFeatures};
pub use stream::StreamState;
pub use studio_render::{render_studio_wav, StudioRenderClip, StudioRenderReport};
