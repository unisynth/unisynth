# Proposal

## Why

After `shrink-unified-synth` the engine code of a compo build is close to the legacy engines, and two spikes have
since found little left in the code (`research/softsynth-research.md`, "Mixer and song data"):
- Folding the song's constant parameters saves 40–180 xz B per song.
- Removing parts of the mixer: quiet skip and automation walk 0 B, load checks 100–270 xz B.

The baked song itself is now a large part of the binary. Split by PE section (compo probe, xz -9e):

| song | `.text` | `.rdata` (the baked song) | lanes section raw |
|---|---:|---:|---:|
| turtles | 24.6 K | 13.3 K | 91.8 KB, 16 672 events |
| Elysian | 29.4 K | 25.1 K | 34.8 KB (devices 25 KB, mostly samples) |
| Global Groove | 16.0 K | 0.9 K | 0.4 KB |

`synth-convert rust` keeps the blob's lane bytes: per event an `i32` delta in samples, the note byte and a velocity
byte, interleaved. Field-split ("column-wise") storage of the same events packs much smaller. The spike patched the
transformed bytes into the compo exe and packed it with squishy 0.1.3; the decoder is not counted:
- turtles 29 184 → 27 648 B (−1.5 K).
- turtles on its tick grid (positions on a 1/960-beat grid, rebuilt exactly in integer arithmetic): 27 136 B (−2.0 K).
- Elysian 46 592 → 46 080 B.
- xz on the lanes alone: −0.4 to −4.1 K per reference song.

Splitting the device chunks the same way packs worse, so only the lanes change.

## What Changes

- **A packed lane section for compiled-in songs.** `synth-convert rust` can write the lanes as separate streams: event
  counts, varint deltas (in samples, or in ticks of a tempo grid when every event sits on one), note bytes, velocity
  bytes. `synth-core` gets a decoder for it behind a cargo feature. The generated song uses a new const constructor, so
  a build links only the decoder its song uses.
- **The blob format does not change.** Song files, `Song::parse`, the DAW, the wasm hosts and every converter keep the
  interleaved lanes. Only generated Rust can carry packed lanes.
- **Chosen per song.** `synth-convert rust --lanes plain|packed|auto` (default `auto`). `auto` packs when the measured
  saving exceeds the decoder's cost, so a song with few events, like Global Groove, does not grow.
- **Bit-exact.** A song with packed lanes renders bit for bit what its blob renders (`research/us-bake-check`), including
  after seeks and at sub-block sizes 100 and 77.
- **Size gate.** turtles must pack at least 1 KB smaller with squishy, including the decoder, and no reference song may
  grow.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `unified-synth`: "A song can be compiled into the build as Rust" allows the lane section in a packed form; every other
  section stays byte for byte the blob's.
- `synth-mix`: adds the packed lane layout and its decoding (generated songs only); the blob's MIDI lane layout is
  unchanged.

## Discipline Skills

`performance-optimization` (size budget: measure every step with `songs-size.sh` + squishy, keep the number),
`doubt-driven-review` (a second lane layout in `synth-core`'s `Song`, used by every future compo build, before it
stands), `code-simplification` (if the two layouts make `Song`/`BlobSource` heavier than the saving).

## Impact

- `crates/synth-core/src/mix/song.rs` (packed layout, const constructor, decoder, cargo feature `packed-lanes`),
  `crates/synth-core/src/mix/player.rs` (`BlobSource` per-lane cursor over either layout).
- `crates/synth-convert` (`rust` writer: packing, grid detection, `--lanes`).
- `research/us-size-probe` (`songs-size.sh` passes `--lanes`), `research/us-bake-check/check.sh` (both layouts).
- Docs: `docs/synth/unisynth.md` "Songs as Rust", `research/softsynth-research.md`, the touched `AGENTS.md` rows.
- No change to the song blob, the chunk, the parameter layout or any golden. The DAW and the site are untouched.
- Out of scope: packing the device and track sections, note-length encoding, pattern deduplication (possible follow-ups
  once this layout exists).
