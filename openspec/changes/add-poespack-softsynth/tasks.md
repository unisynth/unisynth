# Tasks

## 1. Guards and review

- [x] 1.1 Baseline: `cargo test -p synth-convert --test tbl_identity` green (532 s), `cargo test -p unisynth` 426
  passed / 2 ignored, `bun test` 325 pass / 1 known failure (`quirk-survey.test.ts`, every V2 song states its format
  version).
- [x] 1.2 `doubt-driven-review` (fresh context, cross-model on @propose-review-1, 2026-11-11) on D1–D6. Folded in:
  - the record named by the raw structural `o::SAMPLE` index, not shape 0 (automatable, no 1-based law);
  - functional names (`phrase-voice`, `additive-pad`, `sine-chirp`; no source name in features or modules);
  - `needs()` and `us-osc`;
  - the Theta numbering from the map;
  - wavetables fixed per record, the snapshot state enumerated;
  - snapshots valid across note-ons of a capacity-1 voice;
  - Fudge's instrument values and the clock from the flow;
  - the sample-section rules (named-by-engine = record, both = error, GSM feature only for GSM);
  - frame-level exactness with resampler reset at note-on;
  - the jump-ahead dropped (extraction writes per-partial states);
  - the budget stated as absolute µs.

  Trade-offs recorded:
  - the parity target loosened to Fudge's form (≤ 1 LSB on 99.9 %, max 8 LSB);
  - turns round to 16 frames;
  - turns dropped by `LANE_LEAD` are counted;
  - Pure's spec counts are provisional until gate 2.3.

  Noise: the summation-order claim (the original sums each frame in partial order too).

  Cycle 2 (same reviewer, on revised D3/D4/D6) folded in:
  - the ring as a pool slice untouched by `note_on`, with the watermark cleared by `reset`;
  - the forward pass keeping its current block, so turns replay nothing;
  - Fudge's v3 type patch re-encoding with an empty sample section (`xm/convert.rs`; it would wipe the record);
  - sampler-names-record and named-twice errors;
  - a feature-list scenario;
  - voice-level parity forward only.

  Stopped: no open blockers.

## 2. Extraction (`tools/xm-gen`)

- [x] 2.1 Theta: hooks at the voice (0x132fb), the note loop's entry state and the pad/chirp loops. Phrase voice done:
  19/19 records, each XM sample a window starting `skip` frames into its call (the saved module drifts one frame per
  sample; its tail can hold the next call's first frames, which parity excludes). Pads 4/6/8 and chirp 17 done (loop
  forms transcribed in `records.py`; instrument 8's vibrato loop overflows onto the sum's frame 0, a form flag).
  Extraction deterministic (re-run byte-identical). Emit each
  generated sample's record (D3, D6): f32 values as u32, steps, entry state. Verify:
  `tools/xm-gen/run.sh quad-theta`, then a Python check that the records agree with the local C port's inputs, and
  that no `poespack` entry is left.
- [x] 2.2 Pure: read 0x110de, 0x13599/0x13749/0x131a9, 0x13abe, 0x13c53 and the instrument 32 loop. Note in
  `research/xm-softsynth-intros.md` §4, in our words, how they differ from Theta's.
- [x] 2.3 **Gate:** tripped 2026-11-11. Pure's samples run through whole-buffer feedback combs with the tail folded
  onto the start. Decision (user): live comb stage, approximate, ping-pong as forward loop (design D9). Remaining
  work: map Pure's voice onto `phrase-voice` or a new kind, extract each sample's comb passes (delays, gain), and emit
  Pure's records. Done (subagent, verified): 31 records (`phrase-voice` 24, `partial-stack` 1–4, `sine-mix` 6,
  `noise-burst` 31, `sine-chirp` 32), D1/D9 amended. Open: a fresh-context review of the amendment, and instrument
  1's stored waveform in the committed record (3.1). Decided (user): approximated by 8 harmonics + the 2-entry tail
  (`harmonic_fit`, D9); the local `.local.json` is gone; Pure renders 30/31 exact + instrument 1 approximate
  (octaves ≤ 1 kHz within 0.2 dB, 2–8 kHz 1.2–4.9 dB low). Amendment reviewed (cross-model @propose-review-1, 2026-11-11): folded in
  the real comb memory (≤ 1.05 MiB/voice, bounds, `need()`), keep/clear of the lines by the backward byte, Pure frame
  parity before the combs (task 2.5), comb records exempt from backward exactness, six kinds in tasks, D2 `seekable`
  per record, negative-skip semantics, drawn delays named as entry state. Verify: `tools/xm-gen/run.sh quad-pure`, and a re-run reproduces the committed
  maps byte for byte.
- [x] 2.4 Reference renderer (Python, local only, `$ZENEKK_DIR/re`): render each record frame-major (the form the
  slot will use) and compare it with the emulated sample. This proves the record is complete before the Rust engines
  are built. Verify: 54/54 within the D7 target. Result: 54/54 bit-exact (Theta 23, Pure 31 incl. comb and fold).
- [x] 2.5 Export the local pre-comb references of Pure's records from the reference renderer
  (`$ZENEKK_DIR/xm-gen/precomb/quad-pure-insNN.f32`, raw f32; script `$ZENEKK_DIR/re/precomb.py`), checked against
  the emulator's float buffer at each generator's first comb entry. Result: 26/27 comb records exact, instrument 1
  approximate by decision; the four records without a comb (2, 3, 4, 32) are exact against the reference XM.

## 3. Frame functions (TDD, `crates/unisynth/src/osc/record.rs`)

- [x] 3.1 Fix the record layout per kind from 2.4, and add it to the unified-synth spec delta (fields and exact
  length). Tests first: record round-trip and parse errors, the table quirks, the LCG, each filter mode against a
  hand-computed step, the f32-store truncation.
- [x] 3.2 Phrase voice: oscillators, noise, integrator, gate, cutoff (base + LFO + rise, step reset), slides, filter,
  8-bit clip.
- [x] 3.3 Additive pad (D1 superset), sine chirp (Theta and Pure steps), partial stack, sine mix, noise burst; Pure's
  `tables` 2 and `filter_set` 2 in the phrase voice.
- [x] 3.5 Comb stage (D9): live delay lines for `pre` and main rounds, bounds, keep-on-backward-byte / clear
  otherwise. Tests: a synthetic comb against an offline in-place comb (forward, no fold), bounds errors, keep/clear.
- [x] 3.4 Frame-level parity (D7.1) against `$ZENEKK_DIR/xm-gen/quad-*.reference.xm`; skip without it. Verify:
  `cargo test -p unisynth --features us-osc-phrase-voice,us-osc-additive-pad,us-osc-sine-chirp,us-osc-partial-stack,us-osc-sine-mix,us-osc-noise-burst record`:
  Theta 23/23 within target against the reference XM; Pure 31/31 before the combs against the exported pre-comb
  references. On a gap, use `systematic-debugging`. Done: the parity runs where the map's JSON is read,
  `cargo test -p synth-convert --lib poes` (`xmgen/poes/tests.rs`): 54/54 bit-exact (Theta 23 against the reference
  XM; Pure 27 before the combs against `precomb/`, 4 without a comb against the XM; instrument 1 against its own
  approximated reference, by D9). Unit tests: `cargo test -p unisynth --lib record` (tables, LCG, chops, filters,
  layout errors, comb ≡ in-place comb, frame-major stack ≡ partial-major, formula).

## 4. Engine types and the checkpoint ring (`crates/unisynth`)

- [x] 4.1 Tests first:
  - the kinds follow the type and the build (11, 13, 15, 17, 19, 21);
  - the missing-module load;
  - the missing, wrong-kind, too-long and doubly-named record;
  - records without `us-sample-gsm`;
  - an automated sample index changes nothing;
  - speed follows pitch;
  - voice level (D7.2);
  - the start and backward bytes;
  - on synthetic records: backward ≡ reversed forward and seek ≡ replay, exactly;
  - a turn (an off and an on at one frame, capacity 1) replays no frames;
  - `reset` clears the watermark;
  - a sampler naming a record entry, and an entry named twice, are errors;
  - the feature list of a records-only phrase song (`us-osc-phrase-voice`, no `us-sample-gsm`).
- [x] 4.2 `params.rs` (positions, `is_gap`), `module.rs` (77–82), `needs.rs` (engine modules; `SAMPLE_GSM` only for
  GSM entries), `Cargo.toml` (features enable `us-osc-clocked`; added to `us-osc`),
  `tools/check-unisynth-features.sh`. Done: an internal `us-osc-record` (implies `us-osc-clocked`) behind the six;
  `Kind::Record(kind)`, `osc_type::record_kind`, `module::record_module`; the script lists the six (its i686/wasm
  checks need `~/.cargo/bin` first on PATH; each record feature, `us-osc`, none and `us-all,us-trusted` check clean
  on i686 core and wasm32).
- [x] 4.3 `chunk.rs`: record entries (D3), comb bounds (D9). `instrument.rs`: pool sizing (`need`, overflow-checked):
  the per-voice ring and the comb lines (Σ D × capacity). Done (`records_need`/`records_new`; the slot's own table,
  `Rec::aux`, once per slot).
- [x] 4.4 `osc.rs`/`voice.rs`: the six kinds through the clocked resampler, snapshots on forward, double-buffered
  backward blocks, the turn, the seek (D4).
- [x] 4.5 Goldens and Fudge byte-identical. Verify: `cargo test -p unisynth`,
  `cargo test -p synth-convert --test tbl_identity`.
- [x] 4.6 Budget (`performance-optimization`): a release-build measurement over every backward pass and turn of both
  songs and the five `9xx` seeks. Record the numbers in D4. Done: `render --features std,probe` prints the replay
  bursts (`osc::record::stats`); numbers and two deviations in D4 ("Measured").

## 5. Converter (`crates/synth-convert`)

- [x] 5.1 Tests first: record decode and errors naming the instrument/sample/field, the length check in `xmgen::check`,
  `Engine::record` reaching the chunk after migration, "holds no PCM" counting GSM only, Fudge's song byte-identical,
  and the converted Theta loading (with `$ZENEKK_DIR`). Done (`xmgen/poes/tests.rs`; Fudge byte-identical: the
  `xmgen` tests and `tbl_identity`).
- [x] 5.2 `xmgen.rs`: `Engine::record` (default `None`). `xm/convert.rs`: the v3 type patch re-encodes keeping the
  chunk's entries and text, plus the record (today it passes `&[]`).
  `xmgen/poes.rs`: the six engines, registered in `engines()`; `seekable(params)` false for comb records; the
  backward byte on comb re-entries (D9).
- [x] 5.3 `plain-xm.ts`: the Quad rows are judged (D7.3); update the report and its test. Verify:
  `bun test tools/unisynth-parity/plain-xm.test.ts`. Done: Theta −0.03 dB, bands ≤ 0.85 dB; Pure +0.12 dB, bands
  ≤ 0.84 dB; Fudge unchanged (`plain-xm-report.md`).

## 6. DAW (`packages/daw`)

- [x] 6.1 Tests first: `oscType` 11–21 (odd), the common fields per type (no shape fields), the record summary, no
  defaults on a type change.
- [x] 6.2 `model/params.ts`, `device/Device.tsx`. Verify: `bun test packages/daw`, `bun packages/daw/build.ts`, then
  open the converted Theta (scenario "Converted Theta"). Done: kinds 18–23, `isRecord`, `recordSummary`; the panel
  shows the summary in place of a drawing; unused-sample cleanup keeps and renumbers record entries
  (`recordsUsed`). Checked in the DAW: slot 1 "Phrase voice", "Phrase voice record 1 · 50,000 frames · 1 step", only
  coarse, fine, octave, ratio, gain, mix, pan. Song tables: labels at positions 11–21 (`song` `tables.rs`).

## 7. Publication

- [x] 7.1 `project/music/released/quad-pure.song.json` and `quad-theta.song.json` with the meta (§6), NOTICE entries,
  and both songs in the group "GUS 64K intros, 1998 (softsynth XMs)". Done (`tools/xm-gen/make-demos.py`,
  `project/music/NOTICE.md`, `tools/song-page/build.ts`); Fudge's song unchanged.
- [x] 7.2 `scripts/build-daw.sh && scripts/build-songs.sh` (with `GM_DLS`), then listen in the DAW and on the songs
  page. Built (site/daw, site/songs: 486 songs); the songs page plays Theta in the browser (rendering ahead of the
  playhead). Open: listening by the user.

## 8. Docs and close

- [x] 8.1 `docs/synth/unisynth.md`: poespack engine types, records, the checkpoint ring. Update the AGENTS.md rows and
  sidecars of every touched file.
- [x] 8.2 `cargo test --workspace && bun test` green (apart from the baseline failures), and the TBL identity green.
  Done: workspace green (TBL identity included), `bun test` 336 pass / 1 known failure (`quirk-survey`).
- [x] 8.3 `code-review` gate, then commit. Review (CodeRabbit, uncommitted): DAW summary now names a record of the
  wrong kind (fixed); two record slots sharing an entry stay allowed (the spec errors only on record + sampler; test
  added); one finding in another change's file (elevated parity). Committed with this change's files only (the tree also held another session's work; site/ left for a joint rebuild commit).

## 9. Synth playback (D10, from listening in 7.2)

- [x] 9.1 Engine: layout version 2 with the reference rate; `step`/`frame` take the pitch; the oscillator steps scale
  by it; no output rounding (`value`); `RecRun` forward only (no blocks), `set_rate`, `start(.., r)`, `next(r)`.
  Verify: `cargo test -p unisynth --lib` (record tests: pitch 1 = the original's bytes, unrounded output, seek ≡ run
  at one pitch, backward byte plays forward, pitch scales the oscillators and keeps the timing; voice: note 72 is
  pitch 2 at one call frame per output frame, the slot octave is pitch).
- [x] 9.2 Converter: the reference rate per key (longest-held playback rate), paths at that rate, `encode(.., rate)`,
  records never seekable. Verify: `cargo test -p synth-convert --lib` (frame parity at pitch 1: 54/54).
- [x] 9.3 DAW summary: version 2 header, the rate. Verify: `bun test packages/daw/src/ui/model`.
- [x] 9.4 Songs: re-convert both, rebuild the site, listen; NOTICE, make-demos texts, docs and AGENTS rows. Done:
  `make-demos.py` (Theta 2478 KB, Pure 4270 KB; Fudge unchanged), site rebuilt (489 songs); song vs the OpenMPT renders
  Theta −0.21 dB, bands ≤ 1.75 dB, Pure +0.41 dB, bands ≤ 1.35 dB (`plain-xm-report.md`, rows marked by design);
  workspace and `bun test` green (known `quirk-survey` failure). Listening: 7.2.
- [x] 9.5 Key follow (D11): `Pitch {r, s}`, the filters at time scale `s` (`follow_den`, `follow_keep`), shape 0 =
  `REC_KEY_FOLLOW` (`record_sample`, note-on), the converter writes 1, DAW knob "key follow". Verify: `cargo test -p
  unisynth --lib record` (ringing at s = 2, stable at 8; shape 0 in the voice), `cargo test -p synth-convert --lib
  poes` (54/54 at pitch 1, key follow 1 written).
- [x] 9.6 Shared reverb bus (D11): `compact::share_reverb` in `xm::convert`, the bus named "Reverb (shared)". Verify:
  `cargo test -p synth-convert --lib shared_reverb` (render equal within rounding; fails without the dry share), old vs
  new conversions of Fudge and the TBL songs within one 16-bit step; TBL identity re-recorded (release layout only);
  songs regenerated (Quad, Fudge, TBL), site rebuilt; `tests/cauldron.rs` expects the one bus track. Parity report:
  Theta −0.18 dB, bands ≤ 1.55 dB; Pure +0.46 dB, bands ≤ 1.35 dB. Workspace, features and `bun test` green (known
  `quirk-survey`; two metrics tests time out only under load).
- [x] 9.7 Fewer tracks (D12): `compact::trim_silent` in `xm::convert` (compact layout), `compact::layers` drops
  louder doubles as taps. Verify: `cargo test -p synth-convert --lib compact` (silent tail shares a track, fails
  without the trim; louder double and fade-in double are taps), `tests/cauldron.rs` counts (Jizz 604 dropped, 7
  stored), TBL identity re-recorded, songs regenerated, plain-XM parity.
- [x] 9.8 Backward playback (D13): `RecRun` blocks (`keep`, `fill_to`, `next_back`), `start` backward without a comb,
  `run_need` + 2·S; converter `seekable = !has_comb`. Verify: `cargo test -p unisynth --lib record` (turn = forward
  reversed, at most 3 steps per frame; fresh backward start; fails with the run stepping forward), `cargo test -p
  synth-convert --lib poes` (a pad's backward pass is a backward note).
- [x] 9.9 Time follow (D14): shape 1 `REC_TIME_FOLLOW`, `osc::record_clock`, converter writes 1 and times runs at their
  own rate, DAW label "time follow". Verify: `cargo test -p unisynth --lib time_follow` (clock follows: the gate at
  twice the frames; pitch exactly 1 at q = 1; fails with a fixed clock), `cargo test -p synth-convert --lib poes`
  (octave-up note half as long, time follow 1 written), Theta pad solo vs original, plain-XM parity: Theta 0.00 dB,
  bands ≤ 0.90 dB; Pure +0.17 dB, bands ≤ 0.85 dB. Workspace, features and `bun test` green (known `quirk-survey`).
- [x] 9.10 Pitch-1 cache (D15): `RecRun` `cache`/`known`/`front`, `pre`, `next_cached`, `run_need` + frames. Verify:
  `cargo test -p unisynth --lib record` (each frame computed once over forward, backward, re-entry and a fresh note;
  a comb record equals the run without the cache), Quad renders byte-identical to before, `/tmp`-bench of
  `synth.wasm` (Pure 67 → 16 % of a core).
- Listening (7.2) closed 2026-11-17: the user approved the Quad songs after D11–D15 (key follow, shared reverb, fewer
  tracks, backward passes, time follow, the pitch-1 cache).

