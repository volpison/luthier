# Getting started

Luthier makes the sound of instruments by computing how they vibrate. Today it plays one plucked string.

## How do I hear it?

1. Install [Rust](https://www.rust-lang.org/tools/install).
2. Get Luthier: open [its page on GitHub](https://github.com/volpison/luthier), press **Code**, then **Download ZIP**, and unpack the file.
3. Open a terminal in the unpacked folder, the one that holds `Cargo.toml`. On Windows 11, right-click inside the folder and choose **Open in Terminal**.
4. Type `cargo run -p luthier-cli -- pluck` and press Enter.
5. Open `pluck.wav`, in the same folder, with any audio player.

The note is an A at 220 Hz and lasts five seconds.

## Can I choose the file name?

Yes: `cargo run -p luthier-cli -- pluck my-string.wav`.

## What if it says the file already exists?

Luthier does not replace files. Choose another name, or delete the old file yourself.
