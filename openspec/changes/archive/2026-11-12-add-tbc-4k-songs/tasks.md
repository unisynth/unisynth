# Tasks

## 0. Prerequisite
- [x] 0.1 `add-receptor-import` committed (its tools are this change's base)

## 1. Tooling
- [x] 1.1 `carve.py`: `BUILDS` gains per-song entries. The step and rows checks become optional per build when they
  are not immediates (state where they are read instead). Tests: bad tree address fails and writes nothing.
- [x] 1.2 `dump-ref.c`: per-song table (`GENERATE`, `TREE`, span) chosen by its first argument. Keep Receptor's WAV
  byte-identical.
- [x] 1.3 `build-ref.sh`, `parity.ts`, `captures.sh`: generic carved-song path (exe dir, exe name, dump name per
  song). Skip with exit 0 when an exe is absent.
- [x] 1.4 `synth-convert elevated --build`: table selection, plus the unknown-build error. Tests: Atrium, Elevated
  and Receptor byte-identical with and without `--build`.

## 2. Sincere
- [x] 2.1 Locate `generateMusic`, tree, sequence, patterns, step, rows. Diff the synth machine, filter and entry 6
  with Receptor's, instruction by instruction. Record in `research/elevated-synth.md`.
- [x] 2.2 Carve and render the reference (`SOLO=1`). The reference passes the capture check against `G7O0NmA_dDo`.
- [x] 2.3 Converter rules for the differences found, tests first.
- [x] 2.4 `parity.ts --solo --capture sincere` passes. Song and capture pass; solos 0 and 4 (detune > 2) and 1 (slow
  pad, alignment only) accepted as recorded limits (user, 2026-11-12; `research/elevated-synth.md` §13).

## 3. Haumea
- [x] 3.1 Locate the data. Diff the synth machine and filter (7-entry table, no atan). Record.
- [x] 3.2 Find a capture (YouTube) or record that none exists. Carve and render the reference.
- [x] 3.3 Converter rules, tests first.
- [x] 3.4 `parity.ts --solo [--capture] haumea` passes. Song passes; the capture's timing rule fails for the reference
  too (ambient, bands ≤ 0.50 dB); solos 2 (detune > 2) and 4 (slow pad) accepted as recorded limits (user, 2026-11-12).

## 4. Nucleophile
- [x] 4.1 Locate the data. Diff every machine (synth, delay, filter, compressor, mixer, allpass differ). Record.
- [x] 4.2 Carve and render the reference. The reference passes the capture check against `89_lx_8hW2s`.
- [x] 4.3 Converter rules, tests first.
- [x] 4.4 `parity.ts --solo --capture nucleophile` passes.

## 5. Minidisk (moved out, user decision 2026-11-12: an earlier streaming generation with its own machine-record format;
follow-up change `add-minidisk-songs`. Findings in `research/elevated-synth.md` §13.)
- [x] 5.1 (moved to add-minidisk-songs) Read how keys 1–3 select a track (data per track, or a parameter). Locate each track's data. Diff the
  machines. Record.
- [x] 5.2 (moved to add-minidisk-songs) Find a capture or record that none exists. Carve `minidisk-1..3` and render the references.
- [x] 5.3 (moved to add-minidisk-songs) Converter rules, tests first. A difference beyond the engine stops Minidisk: record it and propose a
  follow-up.
- [x] 5.4 (moved to add-minidisk-songs) `parity.ts --solo [--capture] minidisk-1 minidisk-2 minidisk-3` passes.

## 7. Pitch (found in Sincere's parity, 2026-11-12; user decision: fix in this change)
- [x] 7.1 Tests first: byte n plays MIDI n − 1, glide note and target likewise (a cut target 126); the Hz tests move a
  semitone down.
- [x] 7.2 `notes_by`, `glides_by`: MIDI n − 1. Record in `research/elevated-synth.md` §4 and §13, and in
  `docs/synth/elevated.md`.
- [x] 7.3 Re-run parity of Atrium, Elevated, Receptor and Sincere (`--solo --capture`), with a pitch check: a
  log-frequency LTAS shift of the songs and tonal solos against reference and capture within ±0.05 semitones.
- [x] 7.4 Republish Atrium, Elevated and Receptor (`make-demos.py`), and record in `research/elevated-synth.md` that
  the earlier published versions played a semitone sharp.
- [x] 7.5 Record the detune clamp (d > 2, Sincere solo 0, Receptor solos 6/7) as an engine limit in
  `research/elevated-synth.md`, with the experiment that confirms it.

## 6. Acceptance and publication
- [x] 6.1 Report table in `tools/elevated-parity/report.md` and `research/elevated-synth.md`. Note songs that have
  no capture.
- [x] 6.2 `tools/check-song-features.sh --minimal` on each converted song.
- [x] 6.3 `make-demos.py`: credits and metadata for each passing song (pouet/demozoo ids, party, place, co-groups).
  Add them to the songs page "TBC 4K intros" group, `NOTICE.md`, `project/music/NOTICE.md`, and
  `research/music-permissions.md` (extend the Puryx/Mentor request).
- [x] 6.4 Docs: `docs/synth/elevated.md` build rules, `tools/AGENTS.md`, `crates/synth-convert` records.
- [x] 6.5 `cargo test --workspace && bun test`; `scripts/build-daw.sh && scripts/build-songs.sh`; site rebuilt.
