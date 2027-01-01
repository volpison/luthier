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

So far only that the program starts and says what it is. Sound rules get their tests in `luthier-core`, next to the code.

## What CI does

`.github/workflows/ci.yml` runs on every push to `main` and every pull request. The Rust job runs on Linux and Windows.
