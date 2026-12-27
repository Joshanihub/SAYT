//! Bounded, offline pitch-class estimation from the shared PCM decode.
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

pub(crate) const VERSION: &str = "goertzel-chroma-v1";
const RATE: u32 = 4_000;
const WINDOW: usize = 2_048;
const MAX_SECONDS: u32 = 180;
const FIRST_MIDI: usize = 48;
const LAST_MIDI: usize = 83;
const MIN_WINDOWS: usize = 8;
const MIN_CORRELATION: f64 = 0.65;
const MIN_MARGIN: f64 = 0.08;
// Krumhansl-Kessler tonal profiles, ordered from the tonic.
const MAJOR: [f64; 12] = [6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88];
const MINOR: [f64; 12] = [6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17];

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum KeyMode { Major, Minor }

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MusicalKey {
    pub tonic: u8,
    pub mode: KeyMode,
}

impl MusicalKey {
    pub(crate) fn valid(self) -> bool { self.tonic < 12 }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct KeyAlternative {
    pub key: MusicalKey,
    pub correlation: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct KeyEstimate {
    pub candidate: Option<MusicalKey>,
    pub confident: bool,
    pub score: f64,
    pub analyzed_windows: usize,
    pub alternatives: Vec<KeyAlternative>,
    pub reason: String,
}

fn correlation(chroma: &[f64; 12], profile: &[f64; 12], tonic: usize) -> f64 {
    let chroma_mean = chroma.iter().sum::<f64>() / 12.0;
    let profile_mean = profile.iter().sum::<f64>() / 12.0;
    let (mut product, mut left, mut right) = (0.0, 0.0, 0.0);
    for pitch in 0..12 {
        let a = chroma[pitch] - chroma_mean;
        let b = profile[(pitch + 12 - tonic) % 12] - profile_mean;
        product += a * b;
        left += a * a;
        right += b * b;
    }
    let norm = (left * right).sqrt();
    if norm <= f64::EPSILON { 0.0 } else { (product / norm).clamp(-1.0, 1.0) }
}

fn rank(chroma: &[f64; 12]) -> Vec<KeyAlternative> {
    let mut keys = Vec::with_capacity(24);
    for tonic in 0..12 {
        for (mode, profile) in [(KeyMode::Major, &MAJOR), (KeyMode::Minor, &MINOR)] {
            keys.push(KeyAlternative {
                key: MusicalKey { tonic: tonic as u8, mode },
                correlation: correlation(chroma, profile, tonic),
            });
        }
    }
    keys.sort_by(|a, b| b.correlation.total_cmp(&a.correlation)
        .then(a.key.tonic.cmp(&b.key.tonic))
        .then((a.key.mode == KeyMode::Minor).cmp(&(b.key.mode == KeyMode::Minor))));
    keys
}

/// Box-average resampling, non-overlapping Hann windows and Goertzel bins.
/// Only the first 180 seconds are retained for tonal analysis.
pub(crate) struct KeyCollector {
    sample_rate: u32,
    clock: u32,
    sample_sum: f64,
    sample_count: u32,
    output_samples: u32,
    window: Vec<f64>,
    hann: Vec<f64>,
    coefficients: Vec<f64>,
    chroma: [f64; 12],
    profiles: Vec<[f64; 12]>,
}

impl KeyCollector {
    pub(crate) fn new(sample_rate: u32) -> Self {
        let hann = (0..WINDOW).map(|i| {
            0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / (WINDOW - 1) as f64).cos()
        }).collect();
        let coefficients = (FIRST_MIDI..=LAST_MIDI).map(|midi| {
            let frequency = 440.0 * 2.0_f64.powf((midi as f64 - 69.0) / 12.0);
            2.0 * (std::f64::consts::TAU * frequency / f64::from(RATE)).cos()
        }).collect();
        Self { sample_rate, clock: 0, sample_sum: 0.0, sample_count: 0, output_samples: 0,
            window: Vec::with_capacity(WINDOW), hann, coefficients, chroma: [0.0; 12],
            profiles: Vec::with_capacity((RATE * MAX_SECONDS) as usize / WINDOW) }
    }

    /// Return false on cancellation. Input is one normalized mono frame.
    pub(crate) fn push(&mut self, sample: f64, flag: &AtomicBool) -> bool {
        if self.output_samples >= RATE * MAX_SECONDS { return true; }
        self.sample_sum += sample;
        self.sample_count += 1;
        self.clock += RATE;
        if self.clock < self.sample_rate { return true; }
        self.clock -= self.sample_rate;
        self.window.push(self.sample_sum / f64::from(self.sample_count));
        self.sample_sum = 0.0;
        self.sample_count = 0;
        self.output_samples += 1;
        if self.window.len() == WINDOW {
            if !self.consume_window(flag) { return false; }
            self.window.clear();
        }
        true
    }

    fn consume_window(&mut self, flag: &AtomicBool) -> bool {
        let energy = self.window.iter().map(|sample| sample * sample).sum::<f64>() / WINDOW as f64;
        let mut powers = [0.0_f64; 12];
        if energy > 1e-7 {
            for (bin, coefficient) in self.coefficients.iter().enumerate() {
                if flag.load(Ordering::Acquire) { return false; }
                let (mut previous, mut earlier) = (0.0, 0.0);
                for (sample, hann) in self.window.iter().zip(&self.hann) {
                    let current = sample * hann + coefficient * previous - earlier;
                    earlier = previous;
                    previous = current;
                }
                let power = (previous * previous + earlier * earlier - coefficient * previous * earlier).max(0.0).sqrt();
                let pitch = (FIRST_MIDI + bin) % 12;
                powers[pitch] = powers[pitch].max(power);
            }
            let total = powers.iter().sum::<f64>();
            if total > f64::EPSILON {
                let profile = std::array::from_fn(|pitch| powers[pitch] / total);
                for pitch in 0..12 { self.chroma[pitch] += profile[pitch]; }
                self.profiles.push(profile);
            }
        }
        true
    }

    pub(crate) fn finish(self) -> KeyEstimate {
        let ranked = rank(&self.chroma);
        let best = &ranked[0];
        let margin = best.correlation - ranked[1].correlation;
        let sum = self.chroma.iter().sum::<f64>();
        let distinct = self.chroma.iter().filter(|value| **value >= sum * 0.06 && sum > 0.0).count();
        let enough = self.profiles.len() >= MIN_WINDOWS && distinct >= 3;
        let midpoint = self.profiles.len() / 2;
        let same_halves = enough && [&self.profiles[..midpoint], &self.profiles[midpoint..]].iter().all(|half| {
            let chroma = std::array::from_fn(|pitch| half.iter().map(|profile| profile[pitch]).sum());
            rank(&chroma)[0].key == best.key
        });
        let confident = enough && same_halves && best.correlation >= MIN_CORRELATION && margin >= MIN_MARGIN;
        let score = if enough && same_halves { (best.correlation.max(0.0) * (margin / 0.20).clamp(0.0, 1.0)).clamp(0.0, 1.0) } else { 0.0 };
        let reason = if !enough { "Too little sustained tonal evidence for a key estimate." }
            else if !same_halves { "The two portions of the analyzed audio favor different keys." }
            else if !confident { "Several keys fit the tonal evidence, or the profile match is weak." }
            else { "A tonal profile fits the observed pitch classes; review before saving." };
        KeyEstimate {
            candidate: if enough { Some(best.key) } else { None }, confident, score,
            analyzed_windows: self.profiles.len(),
            alternatives: if enough { ranked.into_iter().skip(1).take(3).collect() } else { Vec::new() },
            reason: reason.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tonal_profiles_rank_their_transposed_tonic_and_mode() {
        for tonic in 0..12 {
            for (mode, profile) in [(KeyMode::Major, MAJOR), (KeyMode::Minor, MINOR)] {
                let chroma = std::array::from_fn(|pitch| profile[(pitch + 12 - tonic) % 12]);
                let ranked = rank(&chroma);
                assert_eq!(ranked[0].key, MusicalKey { tonic: tonic as u8, mode });
                assert!((ranked[0].correlation - 1.0).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn silence_and_cancelled_feature_extraction_do_not_confirm_a_key() {
        let mut collector = KeyCollector::new(RATE);
        let flag = AtomicBool::new(false);
        for _ in 0..WINDOW * 10 { assert!(collector.push(0.0, &flag)); }
        let silent = collector.finish();
        assert!(!silent.confident);
        assert!(silent.candidate.is_none());
        let mut collector = KeyCollector::new(RATE);
        let cancelled = AtomicBool::new(true);
        for _ in 0..WINDOW - 1 { assert!(collector.push(0.2, &cancelled)); }
        assert!(!collector.push(0.2, &cancelled));
    }

    #[test]
    fn conflicting_portions_withhold_confidence() {
        let mut collector = KeyCollector::new(RATE);
        let other = std::array::from_fn(|pitch| MAJOR[(pitch + 12 - 7) % 12]);
        collector.profiles.extend([MAJOR; 4]);
        collector.profiles.extend([other; 4]);
        collector.chroma = std::array::from_fn(|pitch| 4.0 * (MAJOR[pitch] + other[pitch]));
        let estimate = collector.finish();
        assert!(!estimate.confident);
        assert_eq!(estimate.score, 0.0);
    }
}
