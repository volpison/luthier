// SPDX-FileCopyrightText: 2027 Nick Volpison (aka Nelson Volpiano Neto) and contributors
// SPDX-License-Identifier: MIT

//! Repeatable noise: the same seed always gives the same numbers.

/// A small xorshift generator. It is for sound, not for secrets.
pub(crate) struct Noise(u32);

impl Noise {
    pub(crate) fn new(seed: u32) -> Self {
        // Xorshift stays at zero for ever, so zero is not a usable state.
        Self(seed.max(1))
    }

    /// The next value, from -1 to 1.
    pub(crate) fn sample(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}
