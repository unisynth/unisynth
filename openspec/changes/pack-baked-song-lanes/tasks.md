# Tasks

## 1. Baseline

- [ ] 1.1 Record the baseline: `research/us-size-probe/songs-size.sh` (squishy, xz) for the seven reference songs + V2 songs + Atrium/Elevated when present, and the PE section split for turtles, Elysian and Global Groove (bring `spike/` scripts from branch `spike/mixer-attr` into `research/us-size-probe/`). Verify: numbers in design.md Context match or the table is updated.

## 2. Packed lanes in `synth-core` (feature `packed-lanes`)

- [ ] 2.1 Tests first (`crates/synth-core` tests): a host-side packer helper (test-only) and a round trip: every lane of every song under `research/us-size-probe/out/songs` plus the `synth-core` test songs decodes packed (samples, and ticks where a grid exists) to the interleaved `(delta, EventKind)` sequence; grid arithmetic test for turtles (R 960 nearest) and Global Groove (R 12 down); seek/reset of a packed cursor restarts identically.
- [ ] 2.2 `song.rs`: `Grid`, lane-format field, `Song::from_packed` const constructor, packed `Song::lane(i)` (walk counts, skip varints/notes/velocities), `LaneEvents` packed cursor (D2, D3, D5). `Song::parse` and `from_sections` untouched in behaviour. Verify: 2.1 passes; `cargo test --workspace` and `bun test` pass with and without the feature.
- [ ] 2.3 `doubt-driven-review` on the `Song` / `LaneEvents` shape (enum vs type parameter, D1/D5) before 2.4.
- [ ] 2.4 Measure the decoder cost C: compo probe of turtles with the packed constructor vs plain (both with `packed-lanes` and without), squishy + xz; confirm a build without the feature is byte-identical to the baseline and a packed-only build drops the interleaved decoder (linker map). Record C and the squishy/xz ratio in design.md D4. If both decoders link, switch to the type-parameter form (Risks) and re-measure.

## 3. Generator (`synth-convert rust`)

- [ ] 3.1 Tests first (`crates/synth-convert`): `--lanes plain` output byte-identical to today's; `--lanes packed` output compiles into a song whose lanes equal the blob's (reuse 2.1's comparison); grid detection picks R 960 nearest for turtles, R 12 down for Global Groove, samples for Elysian; `--lanes auto` keeps Global Groove plain and packs turtles. Check whether the tree already has an LZMA/xz implementation for the estimate (D4) before adding `xz2`.
- [ ] 3.2 Implement packing, grid detection (D3), `--lanes plain|packed|auto` (default `auto`), and the generated compile-time guard: a packed song needs `synth-core/packed-lanes` (spec scenario "Packed lanes need the decoder"). Verify: 3.1 passes; `synth-convert` help and `crates/synth-convert/src/main.rs.AGENTS.md` updated.

## 4. Verify

- [ ] 4.1 `research/us-bake-check/check.sh`: run each song with `--lanes packed` and `--lanes auto` (add the switch to the script); all seven reference songs identical to the blob (f32 from frame 0, i16 after seeks, sub-blocks 100 and 77).
- [ ] 4.2 Size gate: `songs-size.sh` with `--lanes auto` for every song in 1.1. turtles ≥ 1 024 B smaller with squishy than 1.1, decoder included; no song larger. If turtles misses the gate, stop: record the result in `research/softsynth-research.md` as measured out and leave the feature unmerged.
- [ ] 4.3 `tools/check-unisynth-features.sh` and the i686 / wasm32 builds of `synth-core` with and without `packed-lanes`, no warnings.

## 5. Close

- [ ] 5.1 Docs: `docs/synth/unisynth.md` "Songs as Rust" (packed lanes, `--lanes`, grid, new size numbers); `research/softsynth-research.md` (measured result); `AGENTS.md` rows for `song.rs`, `player.rs`, `synth-convert` rust writer, `us-size-probe`, `us-bake-check`.
- [ ] 5.2 `code-review` and `code-quality` gates; `openspec validate pack-baked-song-lanes --strict`.
