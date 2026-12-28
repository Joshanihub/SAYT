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
const MIN_TONE_SHARE: f64 = 0.06;
const MIN_PITCH_CLASS_SHARE: f64 = 0.06;
const MIN_QUARTER_ENERGY_RATIO: f64 = 0.08;
const RESAMPLE_LOW_PASS_HZ: f64 = 1_800.0;
const DETUNE_TOLERANCE_CENTS: [f64; 3] = [-35.0, 0.0, 35.0];
const HARMONIC_DOMINANCE_RATIO: f64 = 1.5;
const MAX_HARMONIC_ATTENUATION: f64 = 0.65;
const HARMONIC_OFFSETS: [(usize, f64); 3] = [(12, 0.50), (19, 0.25), (24, 0.15)];
// Krumhansl-Kessler tonal profiles, ordered from the tonic.
const MAJOR: [f64; 12] = [
    6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88,
];
const MINOR: [f64; 12] = [
    6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17,
];

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum KeyMode {
    Major,
    Minor,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MusicalKey {
    pub tonic: u8,
    pub mode: KeyMode,
}

impl MusicalKey {
    pub(crate) fn valid(self) -> bool {
        self.tonic < 12
    }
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
    if norm <= f64::EPSILON {
        0.0
    } else {
        (product / norm).clamp(-1.0, 1.0)
    }
}

fn rank(chroma: &[f64; 12]) -> Vec<KeyAlternative> {
    let mut keys = Vec::with_capacity(24);
    for tonic in 0..12 {
        for (mode, profile) in [(KeyMode::Major, &MAJOR), (KeyMode::Minor, &MINOR)] {
            keys.push(KeyAlternative {
                key: MusicalKey {
                    tonic: tonic as u8,
                    mode,
                },
                correlation: correlation(chroma, profile, tonic),
            });
        }
    }
    keys.sort_by(|a, b| {
        b.correlation
            .total_cmp(&a.correlation)
            .then(a.key.tonic.cmp(&b.key.tonic))
            .then((a.key.mode == KeyMode::Minor).cmp(&(b.key.mode == KeyMode::Minor)))
    });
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
    anti_alias_alpha: f64,
    anti_alias_state: [f64; 3],
    window: Vec<f64>,
    hann: Vec<f64>,
    hann_gain: f64,
    coefficients: Vec<[f64; 3]>,
    chroma: [f64; 12],
    profiles: Vec<[f64; 12]>,
}

impl KeyCollector {
    pub(crate) fn new(sample_rate: u32) -> Self {
        let hann: Vec<f64> = (0..WINDOW)
            .map(|i| 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / (WINDOW - 1) as f64).cos())
            .collect();
        let hann_gain = hann.iter().sum::<f64>().powi(2)
            / (2.0 * hann.iter().map(|value| value * value).sum::<f64>());
        let coefficients = (FIRST_MIDI..=LAST_MIDI)
            .map(|midi| {
                std::array::from_fn(|tuning| {
                    let semitones = midi as f64 - 69.0 + DETUNE_TOLERANCE_CENTS[tuning] / 100.0;
                    let frequency = 440.0 * 2.0_f64.powf(semitones / 12.0);
                    2.0 * (std::f64::consts::TAU * frequency / f64::from(RATE)).cos()
                })
            })
            .collect();
        let anti_alias_alpha =
            1.0 - (-std::f64::consts::TAU * RESAMPLE_LOW_PASS_HZ / f64::from(sample_rate)).exp();
        Self {
            sample_rate,
            clock: 0,
            sample_sum: 0.0,
            sample_count: 0,
            output_samples: 0,
            anti_alias_alpha,
            anti_alias_state: [0.0; 3],
            window: Vec::with_capacity(WINDOW),
            hann,
            hann_gain,
            coefficients,
            chroma: [0.0; 12],
            profiles: Vec::with_capacity((RATE * MAX_SECONDS) as usize / WINDOW),
        }
    }

    /// Return false on cancellation. Input is one normalized mono frame.
    pub(crate) fn push(&mut self, sample: f64, flag: &AtomicBool) -> bool {
        if self.output_samples >= RATE * MAX_SECONDS {
            return true;
        }
        let mut filtered = sample;
        for state in &mut self.anti_alias_state {
            *state += self.anti_alias_alpha * (filtered - *state);
            filtered = *state;
        }
        self.sample_sum += filtered;
        self.sample_count += 1;
        self.clock += RATE;
        if self.clock < self.sample_rate {
            return true;
        }
        self.clock -= self.sample_rate;
        self.window
            .push(self.sample_sum / f64::from(self.sample_count));
        self.sample_sum = 0.0;
        self.sample_count = 0;
        self.output_samples += 1;
        if self.window.len() == WINDOW {
            if !self.consume_window(flag) {
                return false;
            }
            self.window.clear();
        }
        true
    }

    fn consume_window(&mut self, flag: &AtomicBool) -> bool {
        let energy = self
            .window
            .iter()
            .map(|sample| sample * sample)
            .sum::<f64>()
            / WINDOW as f64;
        let quarters: [f64; 4] = std::array::from_fn(|quarter| {
            self.window[quarter * (WINDOW / 4)..(quarter + 1) * (WINDOW / 4)]
                .iter()
                .map(|sample| sample * sample)
                .sum()
        });
        let loudest = quarters.iter().copied().fold(0.0_f64, f64::max);
        let sustained = quarters
            .iter()
            .all(|quarter| *quarter >= loudest * MIN_QUARTER_ENERGY_RATIO);
        if energy > 1e-7 && sustained {
            let mut magnitudes = [0.0_f64; LAST_MIDI - FIRST_MIDI + 1];
            let window_energy = self
                .window
                .iter()
                .zip(&self.hann)
                .map(|(sample, hann)| (sample * hann).powi(2))
                .sum::<f64>();
            for (bin, tuning_coefficients) in self.coefficients.iter().enumerate() {
                if flag.load(Ordering::Acquire) {
                    return false;
                }
                for coefficient in tuning_coefficients {
                    let (mut previous, mut earlier) = (0.0, 0.0);
                    for (sample, hann) in self.window.iter().zip(&self.hann) {
                        let current = sample * hann + coefficient * previous - earlier;
                        earlier = previous;
                        previous = current;
                    }
                    let magnitude = (previous * previous + earlier * earlier
                        - coefficient * previous * earlier)
                        .max(0.0)
                        .sqrt();
                    magnitudes[bin] = magnitudes[bin].max(magnitude);
                }
            }
            let strongest = magnitudes.iter().copied().fold(0.0_f64, f64::max);
            if window_energy <= f64::EPSILON
                || strongest.powi(2) / (window_energy * self.hann_gain) < MIN_TONE_SHARE
            {
                return true;
            }
            let mut powers = [0.0_f64; 12];
            for (bin, magnitude) in magnitudes.iter().copied().enumerate() {
                // Reduce likely upper harmonics of a dominant lower note.
                // Cap attenuation so genuine chord tones are not erased.
                let harmonic = HARMONIC_OFFSETS
                    .iter()
                    .filter_map(|(offset, weight)| {
                        bin.checked_sub(*offset).map(|lower| (lower, weight))
                    })
                    .filter(|(lower, _)| magnitudes[*lower] > magnitude * HARMONIC_DOMINANCE_RATIO)
                    .map(|(lower, weight)| magnitudes[lower] * *weight)
                    .fold(0.0_f64, f64::max);
                let adjusted = magnitude - harmonic.min(magnitude * MAX_HARMONIC_ATTENUATION);
                let pitch = (FIRST_MIDI + bin) % 12;
                powers[pitch] = powers[pitch].max(adjusted);
            }
            let total = powers.iter().sum::<f64>();
            if total > f64::EPSILON {
                let profile = std::array::from_fn(|pitch| powers[pitch] / total);
                for pitch in 0..12 {
                    self.chroma[pitch] += profile[pitch];
                }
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
        let distinct = self
            .chroma
            .iter()
            .filter(|value| **value >= sum * MIN_PITCH_CLASS_SHARE && sum > 0.0)
            .count();
        let enough = self.profiles.len() >= MIN_WINDOWS && distinct >= 3;
        let midpoint = self.profiles.len() / 2;
        let same_halves = enough
            && [&self.profiles[..midpoint], &self.profiles[midpoint..]]
                .iter()
                .all(|half| {
                    let chroma = std::array::from_fn(|pitch| {
                        half.iter().map(|profile| profile[pitch]).sum()
                    });
                    rank(&chroma)[0].key == best.key
                });
        let confident =
            enough && same_halves && best.correlation >= MIN_CORRELATION && margin >= MIN_MARGIN;
        let score = if enough && same_halves {
            (best.correlation.max(0.0) * (margin / 0.20).clamp(0.0, 1.0)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let reason = if !enough {
            "Too little sustained tonal evidence for a key estimate."
        } else if !same_halves {
            "The two portions of the analyzed audio favor different keys."
        } else if !confident {
            "Several keys fit the tonal evidence, or the profile match is weak."
        } else {
            "A tonal profile fits the observed pitch classes; review before saving."
        };
        KeyEstimate {
            candidate: if enough { Some(best.key) } else { None },
            confident,
            score,
            analyzed_windows: self.profiles.len(),
            alternatives: if enough {
                ranked.into_iter().skip(1).take(3).collect()
            } else {
                Vec::new()
            },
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
                assert_eq!(
                    ranked[0].key,
                    MusicalKey {
                        tonic: tonic as u8,
                        mode
                    }
                );
                assert!((ranked[0].correlation - 1.0).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn silence_and_cancelled_feature_extraction_do_not_confirm_a_key() {
        let mut collector = KeyCollector::new(RATE);
        let flag = AtomicBool::new(false);
        for _ in 0..WINDOW * 10 {
            assert!(collector.push(0.0, &flag));
        }
        let silent = collector.finish();
        assert!(!silent.confident);
        assert!(silent.candidate.is_none());
        let mut collector = KeyCollector::new(RATE);
        let cancelled = AtomicBool::new(true);
        for _ in 0..WINDOW - 1 {
            assert!(collector.push(0.2, &cancelled));
        }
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

    #[test]
    fn flat_pitch_distribution_keeps_key_ambiguous() {
        let mut collector = KeyCollector::new(RATE);
        let flat = [1.0 / 12.0; 12];
        collector.profiles.extend([flat; MIN_WINDOWS]);
        collector.chroma = std::array::from_fn(|_| 1.0);
        let estimate = collector.finish();
        assert!(!estimate.confident);
        assert_eq!(estimate.score, 0.0);
        assert_eq!(estimate.alternatives.len(), 3);
    }

    #[test]
    fn relative_minor_profile_is_retained_as_an_alternative() {
        let ranked = rank(&MAJOR);
        assert_eq!(
            ranked[0].key,
            MusicalKey {
                tonic: 0,
                mode: KeyMode::Major
            }
        );
        assert!(ranked.iter().take(4).any(|candidate| candidate.key
            == MusicalKey {
                tonic: 9,
                mode: KeyMode::Minor
            }));
    }

    fn collect_scale(tonic: usize, minor: bool, detune_cents: f64, noise: f64) -> KeyEstimate {
        let degrees = if minor {
            [0, 2, 3, 5, 7, 8, 10]
        } else {
            [0, 2, 4, 5, 7, 9, 11]
        };
        let emphasis = [5, 1, 1, 3, 4, 1, 2];
        let mut collector = KeyCollector::new(RATE);
        let flag = AtomicBool::new(false);
        let mut frame = 0_u64;
        for _ in 0..2 {
            for (degree, semitone) in degrees.into_iter().enumerate() {
                for _ in 0..emphasis[degree] {
                    let midi = 60.0 + tonic as f64 + f64::from(semitone);
                    let frequency =
                        440.0 * 2.0_f64.powf((midi - 69.0 + detune_cents / 100.0) / 12.0);
                    for _ in 0..WINDOW {
                        let time = frame as f64 / f64::from(RATE);
                        let note = (0.24 * (std::f64::consts::TAU * frequency * time).sin()
                            + 0.10 * (std::f64::consts::TAU * frequency * 2.0 * time).sin()
                            + 0.04 * (std::f64::consts::TAU * frequency * 3.0 * time).sin()
                            + noise
                                * ((frame.wrapping_mul(1_103_515_245).wrapping_add(12_345) % 65_536)
                                    as f64
                                    / 32_768.0
                                    - 1.0))
                            * 0.7;
                        assert!(collector.push(note, &flag));
                        frame += 1;
                    }
                }
            }
        }
        collector.finish()
    }

    #[test]
    fn decoded_tones_cover_all_major_and_minor_roots() {
        for tonic in 0..12 {
            for minor in [false, true] {
                let estimate = collect_scale(tonic, minor, 0.0, 0.0);
                assert_eq!(
                    estimate.candidate,
                    Some(MusicalKey {
                        tonic: tonic as u8,
                        mode: if minor {
                            KeyMode::Minor
                        } else {
                            KeyMode::Major
                        },
                    })
                );
            }
        }
    }

    #[test]
    fn detuned_noisy_material_keeps_a_candidate_while_impulses_and_short_audio_do_not() {
        let detuned = collect_scale(0, false, 22.0, 0.03);
        assert!(detuned.candidate.is_some(), "{detuned:#?}");
        let mut percussion = KeyCollector::new(RATE);
        let flag = AtomicBool::new(false);
        for window in 0..WINDOW * 16 {
            let sample = if window % WINDOW < 4 { 0.9 } else { 0.0 };
            assert!(percussion.push(sample, &flag));
        }
        assert!(percussion.finish().candidate.is_none());
        let mut short = KeyCollector::new(RATE);
        for _ in 0..WINDOW * 7 {
            assert!(short.push(0.2, &flag));
        }
        assert!(short.finish().candidate.is_none());
    }
}
