# Tests

## Running the tests

```
cargo fmt --all --check                      # formatting
cargo clippy --all-targets -- -D warnings    # common mistakes
cargo test --all --locked                    # unit and program tests
node --test "scripts/*.test.mjs"             # tests of the scripts
node scripts/check-docs.mjs                  # links, heading links and the docs index
node scripts/check-headers.mjs               # SPDX lines in source files
node scripts/version.mjs check               # every file has the same version
```

## What the tests cover

- `crates/luthier-core/tests/`: the string is in tune (within three cents from 55 Hz to 1319 Hz at 48 kHz), dies away, stays within full scale and gives the same sound in any block size.
- `crates/luthier-cli/`: the WAV header, and the program run as a person would run it.

## What CI does

`.github/workflows/ci.yml` runs on every push to `main` and every pull request. The Rust job runs on Linux and Windows.
