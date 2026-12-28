//! Bounded, latest-value communication for platter gestures.

use std::sync::atomic::{AtomicU64, Ordering};

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum JogMode {
    Vinyl,
    Cdj,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JogUpdate {
    pub generation: u64,
    pub gesture_id: u64,
    pub sequence: u64,
    pub mode: JogMode,
    pub active: bool,
    pub offset_seconds: f64,
    pub velocity: f64,
}

#[derive(Default)]
pub(crate) struct JogMailbox {
    version: AtomicU64,
    generation: AtomicU64,
    gesture: AtomicU64,
    flags: AtomicU64,
    offset: AtomicU64,
    velocity: AtomicU64,
}

impl JogMailbox {
    // The engine control thread is the sole writer. The callback makes one
    // bounded read attempt and retains its previous state if a write overlaps.
    pub(crate) fn publish(&self, update: JogUpdate) {
        self.version.fetch_add(1, Ordering::SeqCst);
        self.generation.store(update.generation, Ordering::SeqCst);
        self.gesture.store(update.gesture_id, Ordering::SeqCst);
        let flags = u64::from(update.active) | (u64::from(update.mode == JogMode::Cdj) << 1);
        self.flags.store(flags, Ordering::SeqCst);
        self.offset
            .store(update.offset_seconds.to_bits(), Ordering::SeqCst);
        self.velocity
            .store(update.velocity.to_bits(), Ordering::SeqCst);
        self.version.fetch_add(1, Ordering::SeqCst);
    }

    pub(crate) fn read(&self, previous: u64) -> Option<(u64, JogUpdate)> {
        let version = self.version.load(Ordering::SeqCst);
        if version == 0 || version == previous || version & 1 != 0 {
            return None;
        }
        let generation = self.generation.load(Ordering::SeqCst);
        let gesture_id = self.gesture.load(Ordering::SeqCst);
        let flags = self.flags.load(Ordering::SeqCst);
        let offset_seconds = f64::from_bits(self.offset.load(Ordering::SeqCst));
        let velocity = f64::from_bits(self.velocity.load(Ordering::SeqCst));
        if self.version.load(Ordering::SeqCst) != version {
            return None;
        }
        Some((
            version,
            JogUpdate {
                generation,
                gesture_id,
                sequence: 0,
                mode: if flags & 2 != 0 {
                    JogMode::Cdj
                } else {
                    JogMode::Vinyl
                },
                active: flags & 1 != 0,
                offset_seconds,
                velocity,
            },
        ))
    }
}
