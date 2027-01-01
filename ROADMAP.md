# Roadmap

Where this project is going, and where it is not.

## What this is

A physical modeling synthesizer for people who make music or game sounds. It starts with strings.

## What it is not

- **Not a sampler.** Sound is computed from a model, not played from recordings.
- **Not a DAW.** It makes the sound of an instrument; arranging and mixing happen elsewhere.
- **Not every instrument at once.** Plucked, bowed and struck strings come before anything else.

## Now

The project skeleton: a Rust workspace, tests and CI.

## Next

1. One plucked string (Karplus-Strong), written to a WAV file.
2. Controls for the string: pitch, decay, brightness and pluck position.
3. A CLAP plugin without its own window (the host shows the controls).

## Later

- Struck and bowed strings, and a body resonance.
- A plugin window.
- Higher quality when the host renders offline.
- VST3.
- Other instruments, such as plates and bells.
