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

/// The pitch of a steady tone, from the lag at which it best matches itself.
fn measured_frequency(signal: &[f32], expected: f32) -> f32 {
    let period = RATE as f32 / expected;
    let match_at = |lag: usize| -> f64 {
        signal[..signal.len() - lag]
            .iter()
            .zip(&signal[lag..])
            .map(|(a, b)| f64::from(*a) * f64::from(*b))
            .sum()
    };
    // Many periods apart, so that a small error in one period shows.
    let periods = 20.0;
    let centre = (period * periods).round() as usize;
    let reach = (period / 2.0) as usize;
    let best = (centre - reach..=centre + reach)
        .max_by(|a, b| match_at(*a).total_cmp(&match_at(*b)))
        .unwrap();
    let (left, mid, right) = (match_at(best - 1), match_at(best), match_at(best + 1));
    let offset = 0.5 * (left - right) / (left - 2.0 * mid + right);
    RATE as f32 * periods / (best as f64 + offset) as f32
}

#[test]
fn is_in_tune_within_three_cents() {
    for frequency in [55.0, 110.0, 220.0, 440.0, 880.0, 1318.51] {
        let sound = play(frequency, RATE as usize);
        let found = measured_frequency(&sound[RATE as usize / 4..], frequency);
        let cents = 1200.0 * (found / frequency).log2();
        assert!(
            cents.abs() < 3.0,
            "{frequency} Hz came out as {found} Hz ({cents} cents)"
        );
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
