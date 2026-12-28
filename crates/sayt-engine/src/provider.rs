//! Built-in provider descriptions and source dispatch.
//!
//! Metadata features describe the integration in SAYT. Playback availability for
//! an individual recording is determined when its stream is opened.

use serde::Serialize;

use crate::{engine::DeckCapabilities, stream::StreamSource};

#[derive(Clone, Copy, Debug, Serialize)]
pub struct ProviderFeatures {
    pub metadata_search: bool,
    pub playlist_import: bool,
    pub deck_playback: bool,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct ProviderDescriptor {
    pub id: &'static str,
    pub display_name: &'static str,
    pub description: &'static str,
    pub features: ProviderFeatures,
}

pub(crate) trait AudioSourceProvider: Send + Sync {
    fn descriptor(&self) -> &'static ProviderDescriptor;
    fn open_stream(&self, track_id: &str) -> Result<StreamSource, String>;

    fn capabilities(&self, duration_known: bool) -> DeckCapabilities {
        DeckCapabilities::provider_stream(duration_known)
    }
}

struct AudiusProvider;

const AUDIUS: ProviderDescriptor = ProviderDescriptor {
    id: "audius",
    display_name: "Audius",
    description: "Public catalog metadata and eligible deck streams.",
    features: ProviderFeatures {
        metadata_search: true,
        playlist_import: true,
        deck_playback: true,
    },
};

impl AudioSourceProvider for AudiusProvider {
    fn descriptor(&self) -> &'static ProviderDescriptor {
        &AUDIUS
    }

    fn open_stream(&self, track_id: &str) -> Result<StreamSource, String> {
        StreamSource::open_audius(track_id)
    }

    fn capabilities(&self, duration_known: bool) -> DeckCapabilities {
        DeckCapabilities::audius_stream(duration_known)
    }
}

static BUILT_INS: &[&dyn AudioSourceProvider] = &[&AudiusProvider];

#[derive(Default)]
pub(crate) struct ProviderRegistry;

impl ProviderRegistry {
    fn find(&self, id: &str) -> Option<&'static dyn AudioSourceProvider> {
        BUILT_INS
            .iter()
            .copied()
            .find(|provider| provider.descriptor().id == id)
    }

    pub(crate) fn descriptors(&self) -> Vec<ProviderDescriptor> {
        BUILT_INS
            .iter()
            .map(|provider| *provider.descriptor())
            .collect()
    }

    pub(crate) fn capabilities(&self, id: &str, duration_known: bool) -> Option<DeckCapabilities> {
        self.find(id)
            .map(|provider| provider.capabilities(duration_known))
    }

    pub(crate) fn open(&self, provider_id: &str, track_id: &str) -> Result<StreamSource, String> {
        self.find(provider_id)
            .ok_or_else(|| format!("The audio source provider '{provider_id}' is not installed."))?
            .open_stream(track_id)
    }
}

pub fn audio_providers() -> Vec<ProviderDescriptor> {
    ProviderRegistry.descriptors()
}
