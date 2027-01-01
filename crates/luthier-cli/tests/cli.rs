// SPDX-FileCopyrightText: 2027 Nick Volpison (aka Nelson Volpiano Neto) and contributors
// SPDX-License-Identifier: MIT

//! Runs the built program the way a person would.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

/// A new, empty folder that is removed again, also when a test fails.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let moment = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("luthier-{}-{moment}", std::process::id()));
        std::fs::create_dir(&path).expect("the folder should be new");
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(args: &[&str], folder: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_luthier"))
        .args(args)
        .current_dir(folder)
        .output()
        .expect("the program should start")
}

#[test]
fn without_a_command_says_how_to_start() {
    let output = run(&[], Path::new("."));
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success());
    assert!(text.contains(luthier_core::VERSION));
    assert!(text.contains("luthier pluck"));
}

#[test]
fn pluck_writes_a_wav_file_and_never_replaces_one() {
    let temporary = Folder::new();
    let folder = temporary.0.as_path();

    assert!(run(&["pluck"], folder).status.success());
    let first = std::fs::read(folder.join("pluck.wav")).unwrap();
    assert_eq!(first.len(), 44 + 5 * 48_000 * 2);

    let again = run(&["pluck"], folder);
    assert!(!again.status.success());
    assert!(String::from_utf8_lossy(&again.stderr).contains("already exists"));
    assert_eq!(std::fs::read(folder.join("pluck.wav")).unwrap(), first);
}

#[test]
fn refuses_an_unknown_command() {
    assert!(!run(&["strum"], Path::new(".")).status.success());
}
