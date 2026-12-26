//! Built-in audio-source provider registry.
//!
//! Providers resolve source-specific authorization and transport away from the
//! mixer. A provider supplies a bounded stream; it never owns a second player.

use crate::stream::StreamSource;

pub(crate) trait AudioSourceProvider: Send + Sync {
    fn id(&self) -> &'static str;
    fn open_stream(&self, track_id: &str) -> Result<StreamSource, String>;
}

struct AudiusProvider;

impl AudioSourceProvider for AudiusProvider {
    fn id(&self) -> &'static str {
        "audius"
    }

    fn open_stream(&self, track_id: &str) -> Result<StreamSource, String> {
        StreamSource::open_audius(track_id)
    }
}

pub(crate) struct ProviderRegistry {
    providers: Vec<Box<dyn AudioSourceProvider>>,
}

impl Default for ProviderRegistry {
    fn default() -> Self {
        Self {
            providers: vec![Box::new(AudiusProvider)],
        }
    }
}

impl ProviderRegistry {
    pub(crate) fn open(
        &self,
        provider_id: &str,
        track_id: &str,
    ) -> Result<StreamSource, String> {
        self.providers
            .iter()
            .find(|provider| provider.id() == provider_id)
            .ok_or_else(|| format!("The audio source provider '{provider_id}' is not installed."))?
            .open_stream(track_id)
    }
}
