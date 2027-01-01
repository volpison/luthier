// SPDX-FileCopyrightText: 2027 Nick Volpison (aka Nelson Volpiano Neto) and contributors
// SPDX-License-Identifier: MIT

//! What a plucked string has to do: be in tune, die away and behave.

use luthier_core::{PluckedString, StringError};

const RATE: u32 = 48_000;

fn play(frequency: f32, samples: usize) -> Vec<f32> {
    let mut string = PluckedString::new(RATE, frequency, 4.0).unwrap();
    string.pluck(1);
    let mut out = vec![0.0; samples];
    string.process(&mut out);
    out
}

/// How strong one frequency is in a stretch of sound (with a Hann window).
fn strength(signal: &[f32], rate: u32, frequency: f64) -> f64 {
    let step = std::f64::consts::TAU * frequency / f64::from(rate);
    let (mut real, mut imaginary) = (0.0, 0.0);
    for (n, sample) in signal.iter().enumerate() {
        let window = 0.5 - 0.5 * (std::f64::consts::TAU * n as f64 / signal.len() as f64).cos();
        let value = f64::from(*sample) * window;
        real += value * (step * n as f64).cos();
        imaginary += value * (step * n as f64).sin();
    }
    real.hypot(imaginary)
}

/// The frequency of the fundamental, searched for near where it should be.
fn measured_frequency(signal: &[f32], rate: u32, expected: f64) -> f64 {
    let (mut low, mut high) = (expected * 0.97, expected * 1.03);
    while high - low > expected * 0.00005 {
        let third = (high - low) / 3.0;
        if strength(signal, rate, low + third) < strength(signal, rate, high - third) {
            low += third;
        } else {
            high -= third;
        }
    }
    (low + high) / 2.0
}

fn sound_of(rate: u32, frequency: f32, decay: f32, seconds: f32) -> Vec<f32> {
    let mut string = PluckedString::new(rate, frequency, decay).unwrap();
    string.pluck(1);
    let mut out = vec![0.0; (rate as f32 * seconds) as usize];
    string.process(&mut out);
    out
}

/// Pitches from low to the highest accepted, at two sample rates.
const NOTES: [(u32, f32); 9] = [
    (48_000, 55.0),
    (48_000, 220.0),
    (48_000, 880.0),
    (48_000, 1318.51),
    (48_000, 4_186.0),
    (48_000, 12_000.0),
    (8_000, 440.0),
    (8_000, 1_500.0),
    (8_000, 2_000.0),
];

#[test]
fn is_in_tune_within_three_cents() {
    for (rate, frequency) in NOTES {
        let sound = sound_of(rate, frequency, 4.0, 1.0);
        let found = measured_frequency(&sound[rate as usize / 4..], rate, f64::from(frequency));
        let cents = 1200.0 * (found / f64::from(frequency)).log2();
        assert!(
            cents.abs() < 3.0,
            "{frequency} Hz at {rate}: {found} Hz ({cents} cents)"
        );
    }
}

#[test]
fn takes_the_requested_time_to_die_away() {
    for (rate, frequency) in NOTES {
        for decay in [0.5, 4.0] {
            let sound = sound_of(rate, frequency, decay, 0.5);
            let window = rate as usize / 5;
            let later = rate as usize / 4;
            let level = |start: usize| {
                let part = &sound[start..start + window];
                let found = measured_frequency(part, rate, f64::from(frequency));
                20.0 * strength(part, rate, found).log10()
            };
            let drop = level(rate as usize / 20) - level(rate as usize / 20 + later);
            let wanted = 60.0 * 0.25 / f64::from(decay);
            assert!(
                (drop - wanted).abs() < wanted * 0.05,
                "{frequency} Hz at {rate}, {decay} s: fell {drop} dB instead of {wanted} dB"
            );
        }
    }
}

#[test]
fn dies_away_and_stays_within_full_scale() {
    let sound = play(220.0, 5 * RATE as usize);
    let loudness =
        |part: &[f32]| (part.iter().map(|s| s * s).sum::<f32>() / part.len() as f32).sqrt();
    assert!(sound.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    assert!(loudness(&sound[..4_800]) > 0.05);
    assert!(loudness(&sound[sound.len() - 4_800..]) < 0.001);
}

#[test]
fn does_not_depend_on_the_block_size() {
    let whole = play(330.0, 1_000);
    let mut string = PluckedString::new(RATE, 330.0, 4.0).unwrap();
    string.pluck(1);
    let mut pieces = vec![0.0; 1_000];
    for block in pieces.chunks_mut(64) {
        string.process(block);
    }
    assert_eq!(whole, pieces);
}

#[test]
fn is_silent_until_plucked() {
    let mut string = PluckedString::new(RATE, 220.0, 4.0).unwrap();
    let mut out = [1.0; 512];
    string.process(&mut out);
    assert!(out.iter().all(|s| *s == 0.0));
}

#[test]
fn refuses_impossible_strings() {
    for frequency in [0.0, -5.0, 19.9, 12_001.0, f32::NAN] {
        assert!(matches!(
            PluckedString::new(RATE, frequency, 4.0),
            Err(StringError::Frequency(_))
        ));
    }
    for decay in [0.0, -1.0, f32::INFINITY, f32::NAN] {
        assert!(matches!(
            PluckedString::new(RATE, 220.0, decay),
            Err(StringError::Decay(_))
        ));
    }
}
