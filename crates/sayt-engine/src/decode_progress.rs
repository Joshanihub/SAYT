//! Cancellation and progress for control-side local decoding.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use serde::Serialize;

#[derive(Default)]
pub struct DecodeProgress {
    cancelled: AtomicBool,
    completed: AtomicU64,
    total: AtomicU64,
    analyzing: AtomicBool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DecodeProgressSnapshot {
    pub cancelled: bool,
    pub completed: u64,
    pub total: u64,
    pub stage: &'static str,
}

impl DecodeProgress {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    pub fn snapshot(&self) -> DecodeProgressSnapshot {
        DecodeProgressSnapshot {
            cancelled: self.cancelled.load(Ordering::Acquire),
            completed: self.completed.load(Ordering::Acquire),
            total: self.total.load(Ordering::Acquire),
            stage: if self.analyzing.load(Ordering::Acquire) {
                "analyzing"
            } else {
                "decoding"
            },
        }
    }

    pub(crate) fn check(&self) -> Result<(), String> {
        if self.cancelled.load(Ordering::Acquire) {
            Err("Local track loading was cancelled.".into())
        } else {
            Ok(())
        }
    }

    pub(crate) fn set_progress(&self, completed: u64, total: u64) {
        self.total.store(total, Ordering::Release);
        self.completed.store(completed, Ordering::Release);
    }

    pub(crate) fn start_analysis(&self, total: u64) {
        self.set_progress(0, total);
        self.analyzing.store(true, Ordering::Release);
    }
}
