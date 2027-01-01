// SPDX-FileCopyrightText: 2027 Nick Volpison (aka Nelson Volpiano Neto) and contributors
// SPDX-License-Identifier: MIT

//! A plucked string, after Karplus and Strong.
//!
//! A delay line one period long holds the wave travelling along the string. Each
//! time round, it is averaged with its neighbour (high harmonics die first, as on
//! a real string) and made a little quieter. An all-pass filter adds the fraction
//! of a sample that the delay line cannot, so that the string is in tune.

use crate::noise::Noise;

/// The lowest pitch a string accepts, in hertz.
pub const MIN_FREQUENCY: f32 = 20.0;

/// How loud the pluck is, where 1 is full scale.
const PLUCK_LEVEL: f32 = 0.5;

/// A string that cannot be built, with the reason.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StringError {
    /// The pitch is below [`MIN_FREQUENCY`] or above a quarter of the sample rate.
    Frequency(f32),
    /// The decay time is not a positive number of seconds.
    Decay(f32),
}

impl std::fmt::Display for StringError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Frequency(hz) => write!(
                f,
                "{hz} Hz is out of range: choose a pitch from {MIN_FREQUENCY} Hz to a quarter of the sample rate"
            ),
            Self::Decay(s) => write!(f, "{s} is not a decay time: choose more than 0 seconds"),
        }
    }
}

impl std::error::Error for StringError {}

/// One string. Build it, [`pluck`](Self::pluck) it, then take sound with
/// [`process`](Self::process).
pub struct PluckedString {
    line: Vec<f32>,
    position: usize,
    previous: f32,
    gain: f32,
    allpass: f32,
    allpass_in: f32,
    allpass_out: f32,
}

impl PluckedString {
    /// A silent string. `decay_seconds` is the time the note takes to fall by 60 dB.
    ///
    /// This is the only method that allocates memory.
    pub fn new(sample_rate: u32, frequency: f32, decay_seconds: f32) -> Result<Self, StringError> {
        let rate = sample_rate as f32;
        if !(MIN_FREQUENCY..=rate / 4.0).contains(&frequency) {
            return Err(StringError::Frequency(frequency));
        }
        if !(decay_seconds > 0.0 && decay_seconds.is_finite()) {
            return Err(StringError::Decay(decay_seconds));
        }
        // The loop is: delay line + half a sample of averaging + the all-pass.
        // The all-pass behaves best when it adds between 0.1 and 1.1 samples.
        let period = rate / frequency;
        let length = (period - 0.6).floor();
        let fraction = period - 0.5 - length;
        Ok(Self {
            line: vec![0.0; length as usize],
            position: 0,
            previous: 0.0,
            // One trip per period, and 60 dB is a factor of 1000.
            gain: 10f32.powf(-3.0 / (frequency * decay_seconds)),
            allpass: (1.0 - fraction) / (1.0 + fraction),
            allpass_in: 0.0,
            allpass_out: 0.0,
        })
    }

    /// Plucks the string. The same seed gives the same pluck.
    pub fn pluck(&mut self, seed: u32) {
        let mut noise = Noise::new(seed);
        for sample in &mut self.line {
            *sample = noise.sample() * PLUCK_LEVEL;
        }
        // A constant offset would make no sound, only a click at the end.
        let mean = self.line.iter().sum::<f32>() / self.line.len() as f32;
        for sample in &mut self.line {
            *sample -= mean;
        }
        self.position = 0;
        self.previous = 0.0;
        self.allpass_in = 0.0;
        self.allpass_out = 0.0;
    }

    /// Fills `output` with the next samples. Safe for the audio path: it does not
    /// allocate, lock or touch files.
    pub fn process(&mut self, output: &mut [f32]) {
        for out in output {
            let current = self.line[self.position];
            let averaged = 0.5 * (current + self.previous) * self.gain;
            self.previous = current;

            let shifted = self.allpass * (averaged - self.allpass_out) + self.allpass_in;
            self.allpass_in = averaged;
            self.allpass_out = shifted;

            self.line[self.position] = shifted;
            self.position = (self.position + 1) % self.line.len();
            *out = current;
        }
    }
}
