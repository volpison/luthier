// SPDX-FileCopyrightText: 2027 Nick Volpison (aka Nelson Volpiano Neto) and contributors
// SPDX-License-Identifier: MIT

//! The sound engine of Luthier.
//!
//! This crate stays pure: it reads no files, opens no audio device and knows
//! nothing about plugin formats. Programs and plugins call it and deliver the sound.

#![forbid(unsafe_code)]

mod noise;
mod string;

pub use string::{MIN_FREQUENCY, PluckedString, StringError};

/// The version of the engine, the same for the whole workspace.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
