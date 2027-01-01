// SPDX-FileCopyrightText: 2027 Nick Volpison (aka Nelson Volpiano Neto) and contributors
// SPDX-License-Identifier: MIT

//! Runs the built program the way a person would.

use std::process::Command;

#[test]
fn says_its_version_and_that_it_is_not_finished() {
    let output = Command::new(env!("CARGO_BIN_EXE_luthier"))
        .output()
        .expect("the program should start");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success());
    assert!(text.contains(luthier_core::VERSION));
    assert!(text.contains("cannot make sound yet"));
}
