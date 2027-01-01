// SPDX-FileCopyrightText: 2027 Nick Volpison (aka Nelson Volpiano Neto) and contributors
// SPDX-License-Identifier: MIT

//! The `luthier` command line program.

mod wav;

use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::Path;
use std::process::ExitCode;

use luthier_core::PluckedString;

const SAMPLE_RATE: u32 = 48_000;
const SECONDS: u32 = 5;
const FREQUENCY: f32 = 220.0;
const DECAY_SECONDS: f32 = 4.0;

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [command] if command == "pluck" => report(pluck(Path::new("pluck.wav"))),
        [command, file] if command == "pluck" => report(pluck(Path::new(file))),
        [] => {
            println!("Luthier {}", luthier_core::VERSION);
            println!("To hear a plucked string:  luthier pluck [file.wav]");
            ExitCode::SUCCESS
        }
        _ => report(Err(
            "I do not know that command. Try:  luthier pluck [file.wav]".to_string(),
        )),
    }
}

fn report(result: Result<String, String>) -> ExitCode {
    match result {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// Plays one note into a new WAV file. An existing file is never replaced.
fn pluck(path: &Path) -> Result<String, String> {
    let mut string = PluckedString::new(SAMPLE_RATE, FREQUENCY, DECAY_SECONDS)
        .map_err(|error| error.to_string())?;
    string.pluck(1);
    let mut samples = vec![0.0; (SAMPLE_RATE * SECONDS) as usize];
    string.process(&mut samples);

    let shown = path.display();
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| match error.kind() {
            ErrorKind::AlreadyExists => format!(
                "{shown} already exists and was left as it is. Choose another name or delete it."
            ),
            _ => format!("Could not create {shown}: {error}. Choose another folder or name."),
        })?;
    file.write_all(&wav::encode(SAMPLE_RATE, &samples))
        .map_err(|error| {
            format!("Could not finish writing {shown}: {error}. Check the disk space.")
        })?;
    Ok(format!(
        "Wrote {shown}: one string at {FREQUENCY} Hz, {SECONDS} seconds."
    ))
}
