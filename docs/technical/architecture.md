# Architecture

A Cargo workspace. Follow [the conventions](../../CONVENTIONS.md): one reason to change per file, pure logic apart from the machine.

## Layers

```
  luthier-cli           thin: reads what was asked, writes the result
  (later: CLAP plugin)  thin: connects the host to the engine
        |
  luthier-core          the sound engine: numbers in, samples out
```

`luthier-core` reads no files, opens no audio device and depends on no plugin framework. It must not assume real time either, so the same code can serve live playing and offline rendering.

## Folders

| Folder | What it holds |
|---|---|
| `crates/luthier-core/` | The sound engine: `string.rs` (the plucked string), `noise.rs` (what plucks it), tests in `tests/` |
| `crates/luthier-cli/` | The `luthier` program, with its tests in `tests/` |
| `docs/` | User and developer pages |
| `scripts/` | Checks for docs, file headers and version numbers |

## How to add a feature

1. Write the sound rule in `luthier-core`, with its tests.
2. Call it from the program or plugin that needs it.
3. Update the user guide if a person can see or hear the change.
