# Getting started

Luthier makes the sound of instruments by computing how they vibrate. Today it plays one plucked string.

## How do I hear it?

1. Install [Rust](https://www.rust-lang.org/tools/install).
2. In the Luthier folder, run `cargo run -p luthier-cli -- pluck`.
3. Open `pluck.wav`, in the same folder, with any audio player.

The note is an A at 220 Hz and lasts five seconds.

## Can I choose the file name?

Yes: `cargo run -p luthier-cli -- pluck my-string.wav`.

## What if it says the file already exists?

Luthier does not replace files. Choose another name, or delete the old file yourself.
