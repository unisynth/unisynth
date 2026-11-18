# Design

## Context

- **Delivered by `add-fudge-softsynth`** (archived 2026-11-10):
  - engine oscillator types at odd positions (7 Shaper tone, 9 Sweep drum), behind their own features, run through
    the clocked resampler;
  - the clock `256·hz/rate` from the slot's pitch;
  - the note-on byte contract (start frame from `TRACKING`/`PM_OUT`, backward from `FEEDBACK`). A note-on clears the
    resampler history (`osc.rs` `engine_start`);
  - `Source::v3_type` and the post-migration type patch;
  - `xmgen::Engine` with default `tone_events` / `note_lanes`, and Fudge's instrument values (`xmgen/fudge.rs`).

  Free odd positions are 11–23 (`osc_type::is_gap`, `COUNT` 25). Every oscillator slot has a raw, structural sample
  index `o::SAMPLE` (`params::is_raw`, `is_structural`: read from the chunk only, `set_param` ignores it).
- **Poespack in Theta** (from the local C port `$ZENEKK_DIR/re/theta_port`, bit-identical to the emulation, never
  committed; described here in our words). Unpacked image base 0x10000. Main routine 0x11cb8, filter 0x130eb, voice
  0x132fb, note 0x134a6, random generator 0x11682. Its parts:
  - **Tables**, built at start-up, 1024 entries each, the last entry left 0:
    - a sine of amplitude 127 over `2·i·3.1427/1024` (not π);
    - a falling saw `128 − i/4`;
    - a square of +127/−128 whose entries 511 and 1023 are 0.

    A voice's three oscillators read either the saw or the square. The choice is fixed for each sample (the program
    switches it between calls). A fourth table is silent in every Theta call.
  - **Random generator:** a 32-bit LCG (`s·0x13A4E35 + 1`), output `(s >> 16) & 0x7fff`, seeded once in `main`. Its
    state runs on across all samples.
  - **Phrase voice:**
    - per frame: three table oscillators at their own ratios and gains (index `trunc(ratio·2·phase) & 1023`), plus
      LCG noise `(r >> 7) − 128` with a gain;
    - an optional leaky integrator (`y = y/1.02 + Δx`);
    - a gate at a share of the step (input forced to 0 past it), then the filter;
    - the phase advances by a slide pitch that moves toward `2^(note/12)` at a fixed rate unless the step's slide
      flag is clear;
    - the output is clipped to 8 bits, truncating.
  - **Phrase cutoff:** a base plus a sine low-frequency value (amplitude and depth from the call, its phase
    accumulated in f32 per frame of the phrase) plus a rise per frame, clamped to 0..255. The cutoff accumulator resets
    to the call's base at each step whose gate is under 100 %. A gated step also clears the filter output and halves
    its velocity at its end.
  - **Sequencer:** per track, 16 steps of (note, gate %, slide flag), each of a fixed length (1750 or 3500 frames).
    One call renders the whole phrase into one XM sample. The four instruments of a track differ only in the cutoff
    base.
  - **Filter:** six modes, three loop gains (14 or 2, with or without a differentiator), a resonance from `2^(c/25)`
    or `2^c`, and state (output, velocity, previous input).
  - **Pads (bespoke loops per instrument):**
    - 4: 15 saw harmonics with a closed-form phase, then a mode-5 filter;
    - 6: 20 saw partials with a sine vibrato. One f32 phase accumulates across the partials, so partial k starts where
      k−1 ended. The partials are summed into each frame in order k = 1…20, each addition stored as f32;
    - 8: 5 square partials whose vibrato is filtered LCG noise (each partial's noise and filter state starts where the
      previous partial's ended), then the filter with a cutoff rising by 0.0001 per frame.
  - **Chirp (17):** 5000 frames of a sine whose phase step is `1/c` with `c` rising, and a decaying gain.
- **Theta's generated samples, by XM instrument** (from `tools/xm-gen/maps/quad-theta.json`, 23):
  - phrase voice 5, 7, 9–16, 19–27;
  - pads 4, 6, 8;
  - chirp 17.

  The map locates them by bytes, so the program's internal sample numbering does not matter.
- **Poespack in Pure** is a related build:
  - main 0x110de, filter 0x131a9 (74 instructions against Theta's 117), voice 0x13599, note 0x13749;
  - two more generators, 0x13abe and 0x13c53;
  - an inline loop for instrument 32.

  It has not been ported yet. Its map lists 31 generated samples; the longest XM sample is 57 602 frames.
- **How the songs play these samples** (measured with `xm::replay` + `cauldron::import::path`):

| Intro | Backward passes | `9xx` | Longest generated sample |
|---|---|---|---|
| Theta | ins 4, 5, 6, 7, 8: 359 triggers, ~823 s | none | 56 160 frames |
| Pure | ins 1–4, 7, 8, 17, 23: 727 triggers, ~981 s | ins 8 (2), 17 (3) | 57 602 frames |

  Every trigger starts at frame 0 except those five `9xx`. Within one trigger, a backward pass follows the forward
  pass over the same frames. `tone_events` makes each direction change a new note-on (an off and an on at one frame).
- **Memory:** all state comes from the caller's pool. Per-voice buffers are sized from the chunk, only for the types
  the patch uses (spec "Caller-owned memory").

## Goals / Non-Goals

**Goals:**
- Every generated sample of Pure and Theta is played by a live engine slot. The song stores only the samples the
  intro stored.
- Per-sample parity at frame level (D7). A backward pass produces exactly the forward engine frames, reversed.
- Then the song rows and publication.

**Non-Goals:**
- Editing a record in the DAW: it is shown read-only.
- A general poespack sound designer: the engines cover the records of these two songs.
- Bit-exact song output: the resampler and the mix sit between the engine and the song.

## Decisions

### D1. Engine types with functional names, one feature each

| Position | Label | Feature / module | Map id | Theta | Pure (confirmed in task 2.3) |
|---|---|---|---|---|---|
| 11 | Phrase voice | `us-osc-phrase-voice` (77) | `phrase-voice` | 5, 7, 9–16, 19–27 | 5, 7–20, 22–30 |
| 13 | Additive pad | `us-osc-additive-pad` (78) | `additive-pad` | 4, 6, 8 | – |
| 15 | Sine chirp | `us-osc-sine-chirp` (79) | `sine-chirp` | 17 | 32 |
| 17 | Partial stack | `us-osc-partial-stack` (80) | `partial-stack` | – | 1–4 |
| 19 | Sine mix | `us-osc-sine-mix` (81) | `sine-mix` | – | 6 |
| 21 | Noise burst | `us-osc-noise-burst` (82) | `noise-burst` | – | 31 |

Pure's 0x13abe/0x13c53 are not pads but whole-buffer combs (D9), a post stage of the Pure kinds. Pure's instrument 32
is a `sine-chirp` with its own steps.

- **Names** follow the functional-names rule: no source name in features, modules, map ids or DAW labels.
  "Poespack" appears only in provenance, research and song credits.
- **Each feature enables `us-osc-clocked`**, as Fudge's do, and the features join `us-osc`. `is_gap` drops positions
  11, 13 and 15 (17 once named). `needs` and `module` name the new modules, and a missing feature fails at load with
  `UnsupportedModule`.
- **Clock, unused fields and the always-note path** follow Fudge's D2 unchanged. The clock `C` comes from the flow
  (`Engine::instrument(params, clock)`, the sample's playback rate at the track's class), as for Fudge.
- **The pad is a superset of Theta's three loops.** It takes a partial count, a waveform, a phase law (accumulated
  f32, carried across partials, or closed form), a vibrato source (none, sine, or filtered noise) and an optional post
  filter with a rise.
- **Gate 2.3:** if Pure's generators do not fit these kinds, this design *and* the spec deltas are amended
  (`doubt-driven-review`) before task 3. Until then, the spec deltas' Pure counts are provisional.

### D2. Steps live in the record; one note per run

- The phrase voice's state runs across step boundaries (filter, slide pitch, cutoff accumulator, LCG), and a backward
  pass would need the steps reversed. So steps are not unrolled as notes: the whole phrase is the engine's frame
  sequence, as the intro rendered it.
- The engines use the default `tone_events` and the default byte contract. `seekable(params)` is true, except for
  records with a comb stage (D9), where it is false: `tone_events` then plays a backward run forwards from its lowest
  frame, the loop start. `xmgen.rs` needs no new event code. The proposal's phrase events are dropped.

### D3. Records in the sample section, named by the raw sample index

- A record carries parameters, up to 16 steps and entry state: about 100–250 bytes. That is too much for shape
  values. It is stored as an entry of the chunk's existing sample section (`u32 size` + bytes).
- The slot names it with its **raw, structural `o::SAMPLE` index** (1-based), as a sampler slot names its sample. No
  automation can change it, and `need(chunk)` sizes from it at load.
- **Entry layout:**
  - magic `ER` (engine record);
  - version 1 (the only accepted version);
  - kind 1–6 (the type / 2 − 4: phrase, pad, chirp, stack, mix, burst), flags (Pure's build, comb), skip, frames;
  - the kind's fields. Floats are raw f32 bit patterns (f64 where the original used a double constant), so values
    come back exactly with no laws. Flags, modes and step bytes are u8.

  The layout is fixed in the unified-synth spec delta ("Record layout", task 3.1) and in `osc/record.rs`'s module
  docs; the converter's `xmgen/poes.rs` `encode` writes it.
- **Frame-major stacks:** Pure ran each stack partial by partial over the whole buffer. The engine runs them frame by
  frame, summing in the same order; each carried partial's start phase is replayed at load from the frames (the
  phases do not depend on the signal), each LFO partial's from its fill. Measured equal in the unit test.
- **`Chunk::parse`:**
  - an entry named by an engine slot is a record. It is checked for magic, version, kind = the slot's type, the
    kind's exact length, finite floats, and `frames` ≤ 65 536;
  - every other entry is GSM and is checked as today;
  - an entry named by both an engine and a sampler slot is an error;
  - GSM checks, and the `us-sample-gsm` requirement, apply only to GSM entries, so a chunk holding only records loads
    without `us-sample-gsm`.

  GSM-only chunks parse exactly as before. `needs()` mirrors this: `SAMPLE_GSM` only for GSM entries, plus the engine
  module of each engine slot.
- **`us-trusted`** keeps skipping validation. A baked build trusts its song; the index is structural, so it cannot
  change after load.
- **Entry state is part of the record**, written by the extraction at each sample's entry as the emulator sees it.
  Order and draw counts never need to be recomputed. It holds:
  - the LCG state;
  - the filter output, velocity and previous input;
  - the integrator value;
  - the phases carried from the previous call;
  - for the pad, per partial: its start phase, LCG state and filter state.
- **Rejected:**
  - shape value 0 as the index: it is automatable and has no 1-based law;
  - a new chunk version: the sample section already frames sized entries.

### D4. The checkpoint ring

Per voice and engine slot, from the pool, sized by the record's kind:

| Part | Size |
|---|---|
| Snapshot state | phrase: phase, slide pitch, cutoff accumulator, LFO phase, filter ×3, integrator, LCG, step and frame-in-step (≈ 48 B). Pad: per partial phase, vibrato phase or LCG + filter ×3 (≤ 20 × 24 B) + post filter (≈ 500 B). Chirp ≈ 16 B. |
| Snapshots | 64 × state |
| Blocks | 2 × 1024 i8 (engine output as made, 8-bit) |

At most about 34 kB per voice (pad), the order of a wavetable slot. Wavetables are not state: they are fixed per
record.

- **Where it lives:** a per-voice pool slice, like a wavetable slot's table. `Voice::note_on` resets the running state
  but not the ring. `UInstrument::reset` (seek to 0, rebuild) clears the watermark.
- **Forward:** the slot steps the state one engine frame at a time. At each frame index that is a multiple of
  S = 1024, it copies the state into snapshot `i/S` and raises a watermark (the highest valid snapshot). It also
  writes each frame it makes into the current block, so the block that holds the playing frame is always filled.
  Past the record's length the recurrence simply runs on; that only happens when a turn was dropped (D7.3).
- **Validity:** snapshots stay valid across note-ons of the same voice, because a voice's record never changes (the
  index is structural). A note-on whose start frame is ≤ the watermark's frames reuses them. Nothing invalidates
  them, because the recurrence from the entry state is deterministic. The converter gives every engine track
  capacity 1, so a turn (an off and an on at one frame) lands on the voice that holds the forward pass's snapshots.
- **Backward:** frames come from block `[b·S, (b+1)·S)`. A backward note-on at frame f (the turn at a loop end) finds
  f's block already filled by the forward pass. While block b is served top-down, block b−1 is filled in the other
  buffer by restoring snapshot `b−1` and stepping, paced with the frames consumed: about one replay step per engine
  frame played, at any clock. No render call takes a burst.
- **Turning forward** (a note-on forward at frame f, the turn at a loop start): f's block is the one the backward pass
  is serving. Frames f…(b+1)·S−1 come from it; then the slot restores snapshot `b+1` and runs live. No replay.
- **Fallback:** a note-on whose block is not filled (a dropped turn, a fresh voice past frame 0) replays from the
  snapshot below. That burst, up to S steps, is measured with the seeks.
- **Seek past the watermark** (`9xx`, a fresh voice): step forward from the highest valid snapshot, or from the
  entry state, writing snapshots on the way. It costs `start − watermark` steps, once per voice.
- **Exactness:** every frame comes from the same deterministic recurrence from the same entry state. So seek ≡ replay
  and backward ≡ reversed forward hold exactly, at the level of engine frames. The output also goes through the
  resampler, whose history clears at each note-on, as for Fudge's engines.
- **Rejected:**
  - inverting the recurrences: truncating f32 stores lose bits, and phases near 10⁷ have an ulp of 1;
  - rendering whole samples into the pool at load: offered, and the user chose live engines (2026-11-11);
  - a single block: a burst of 1024 pad steps in one render call.
- **Budget** (`performance-optimization`, task 4.6, release build on the reference machine):
  - a note-on from 0: O(1);
  - forward, backward and turns: no render call of one voice over 50 µs;
  - a seek past the watermark, and the fallback: measured and recorded. Only Pure's five `9xx` and dropped turns need
    them.

- **Measured** (task 4.6, `fast` profile, this machine; `render --features std,probe`):
  - generator step cost: phrase 0.13–0.18 µs, pad 0.34–0.88 µs, chirp 0.03 µs, stack 0.30–1.18 µs, sine mix
    0.16 µs, noise burst 0.05 µs. Whole songs: Theta (272 s) renders in 145 s, Pure (268 s) in 167 s; pool 19.6 MB
    and 45.5 MB (Pure's comb lines);
  - turns: at most 2 steps at the note-on and 8 per frame while a backward pass fills the block below (unit test
    `ping_pong_loops_stay_paced`; a turn a few frames past the last forward frame runs the live state on);
  - Theta: 5 327 note-ons, 170 replayed, the longest 26 steps (5 µs). 16 backward runs entering past the pads'
    last call frame need their block from its snapshot: about 850 steps (0.75 ms), the fallback;
  - Pure: 7 173 note-ons, 404 replayed. Comb records re-enter their loop forward: the first re-entry replays up to
    1 023 steps (stack: up to 915 steps, 1.1 ms), later ones start at the stored loop-start state (`anchor`, 0 steps).
    The longest, 21 440 phrase steps (3.4 ms), is a seek past the watermark (`9xx`).
  - **Deviations:** the fallback and a comb record's first re-entry exceed 50 µs once per run; the steady CPU load
    of Pure's stacks (up to 1.2 µs per engine frame) is the largest cost of both songs.

### D5. x87 semantics in the frame functions

- f32 stores truncate toward zero, as in Fudge's engines (CW 0x1F7F).
- Intermediates run in f64 where the original keeps 80 bits.
- Integer conversions truncate toward zero.
- `2^x` is `exp2` in f64.
- The pad sums its partials per frame in the original's order, each addition stored as f32.
- The tables are built at instrument load by the existing `tables::init()` mechanism (static, `no_std`), with the
  original's quirks: entries computed in f64 with 3.1427, stored as f32 truncating, last entries 0. Their size (3 ×
  4 kB) is gated with the features.

### D6. Converter

- `xmgen/fudge.rs`'s instrument values are reused: capacity 1, velocity 0, the master level, a 1 ms release, volume
  and pan on the voice. Slot 1 gets the type, the clock split and `o::SAMPLE` = the record's entry number. The output
  scale is the 8-bit value / 128; the slot gain restores the level against Fudge's 16-bit path.
- `xmgen/poes.rs` holds the engines (ids from D1). The source name stays in the converter's module name only.
- Each engine's `instrument` decodes and validates the map's record and errors name the instrument, sample and
  field. Record lengths are also checked in `xmgen::check` (> 65 536 frames is an error at map time).
- A new `Engine::record(params) -> Option<Vec<u8>>` (default `None`) supplies the record bytes. The v3 type patch in
  `xm/convert.rs` today re-encodes the chunk with an empty sample section (`chunk::encode(&v, &[])`). It becomes one
  re-encode that sets `o::TYPE` and keeps the chunk's existing entries and text, plus the record. Fudge's engines
  return `None`, and their songs stay byte-identical.
- The "holds no PCM" check counts GSM entries only.
- **The map** stays `xm-gen/1`. A generated entry's `params` holds `{kind, fields…, steps: [[note, gate, slide]…],
  state: {…}}` as numbers, f32 values as their u32 bit patterns: patch data only.

### D7. Parity

1. **Frame level** (Rust, `crates/unisynth`): each engine's frame function from its record, one engine frame per
   step, against `$ZENEKK_DIR/xm-gen/quad-{theta,pure}.reference.xm`. These hold the executable's generated samples:
   Theta's 4, 6, 7 and 8 are the compo build's. The test skips without the material.
   - **Windows:** an XM sample is a window into the module buffer. It starts `skip` frames into its generator call
     (the record's `skip`: 4 to 26 in Theta, growing by one per sample) and may end past the call, in frames another
     call wrote (up to 175). Parity compares the call's own frames; the engine plays silence past its call.
   - **Target, in Fudge's form:** at most 1 LSB of 8 bits on ≥ 99.9 % of each sample's frames, and none off by more
     than 8 LSB. f64 against 80-bit can flip a branch, and a filter can carry the difference for a while.
   - Also checked: the slot's backward frames from each ping-pong loop end ≡ the forward frames reversed, and a seek
     to every 1000th frame ≡ the forward run. Both exact, at engine-frame level.
2. **Voice level, forward only:** at a clock equal to the output rate, the slot's output equals the frame function
   delayed by 2 frames (Fudge's D6.2). A backward pass is exact at engine-frame level only; the resampler is causal
   and clears at each note-on.
3. **Song level:** the `quad-theta` and `quad-pure` rows in `tools/unisynth-parity/plain-xm.ts` turn from pending to
   judged, with the shared metrics. The report counts turns dropped by `LANE_LEAD` (a dropped turn plays on in the
   previous direction until the next note-on).

Unit tests that run without the material: the table quirks, the LCG, each filter mode against a hand-computed step,
the record round-trip and its parse errors, snapshot/backward/seek identities on synthetic records, and the
feature/module gating.

### D8. DAW

- Labels "Phrase voice", "Additive pad", "Sine chirp", "Partial stack", "Sine mix" and "Noise burst" for kinds 11–21. The fields shown follow
  `OSC_COMMON_BY_TYPE`: coarse, fine, octave, ratio, gain, mix and pan, as for Fudge's types. No shape fields: the
  record holds the sound.
- The record is summarised read-only (kind, frames, steps). A type change to one of these types writes no defaults.
  A slot whose index names no record fails at load, as the spec requires. The DAW only offers these types on
  converted songs.
- No engine drawing: the record summary replaces it.

### D9. Pure: a live comb stage, approximate (gate 2.3, decided 2026-11-11)

- **What Pure does** (measured in the emulation): its voice renders into a float buffer. Then one or two whole-buffer
  passes (0x13abe random delays, 0x13c53 a fixed delay) run 3–100 feedback combs `buf[x+D] += g·buf[x]` in place, with
  delays up to 32 506 frames and g 0.02–0.2. The output pass folds the tail past the sample's end onto its start:
  `out[x] = clip(buf[x] + buf[x+L])`. Frame 0 therefore depends on the sample's last frames, so no causal engine can
  produce it.
- **Decision (user, after realtime options were weighed):** Pure is played live and approximately.
  - The record engine runs the voice, then a comb stage of live delay lines, one per pass. Delays and gain come from
    the record (the extraction writes the delays the LCG drew).
  - The delay lines come from the pool, per voice, sized by the record: Σ D floats over the `pre` and main passes.
    Measured: 1 946 floats (8 kB, instrument 19) up to 276 192 floats (1.05 MiB, instrument 7); instrument 31 has
    209 843 floats (0.8 MiB).
  - **Bounds**, checked at load with overflow-checked sums: each delay ≤ 65 536, ≤ 128 passes per round, Σ D ≤ 2²⁰
    floats (4 MiB). `need()` adds Σ D × capacity.
  - **Keep or clear:** a note-on with the `FEEDBACK` byte ≥ 128 continues: the delay lines keep running. Comb engines
    never play backward, so the byte is free. Any other note-on (a fresh trigger, a seek) clears the lines, as the
    original rendered each call into a clean buffer. The converter sets the byte on loop re-entries (the off and on at
    one frame that `tone_events` emits), and `reset` clears.
  - **The drawn delays are entry state:** the LCG values drawn for each pass, stored as numbers, as the LCG state and
    filter memories are.
  - There is no fold.
  - **Loops:** a loop re-entry restarts the voice at the loop start, and the comb lines keep running. So from the
    second pass on, the previous pass's tail lands on the loop start, as the fold intended; only the first pass lacks
    it.
  - **Ping-pong becomes a forward loop** for these engines: a turn re-enters at the loop start, and a backward run
    plays forward. The engine is not seekable backward and needs no checkpoint ring for the combs. The voice part
    still seeks from its snapshots.
- **Parity:** Pure's songs are judged at song level (D7.3). Frame level checks each Pure generator *before* its
  combs, against the pre-comb buffers the local reference renderer exports. That renderer matches the emulator's float
  buffer exactly (`$ZENEKK_DIR/xm-gen/precomb/*.f32`, task 2.5).
- **Windows with negative `skip`:** engine frame f, in XM-sample coordinates, is call frame f + skip. Frames before
  the call's first frame or past its last are silent, as for Theta's tails.
- **Pure's generators** (task 2.3, all 31 records bit-exact in the local reference renderer, comb and fold
  included):
  - **`phrase-voice` (24: 5, 7–20, 22–30)** gains Pure's fields:
    - `filter_set` 2: Pure's modes 0, 3, 5, gain 2, `2^c − 0.6`;
    - `max_cutoff`, `integrator_div`;
    - `tables` 2: Pure's sine uses π, and its saw's last entry is −127;
    - the LFO form;
    - `comb`.
  - **New kinds:**
    - `partial-stack` (1–4): sums of table partials, with a per-partial filter or an LFO;
    - `sine-mix` (6): five sine reads of one phase through a rising low-pass;
    - `noise-burst` (31): the seeded noise table through a differentiating filter.
  - **`sine-chirp`** (32) gains its step fields.
  - **`comb`** = `{kind random|fixed, gain, length, bias, passes, pre}`. `pre` is the voice's own round, run before
    the main one.
  - **Instrument 1's oscillator** is a single cycle the executable stores: 1008 entries, plus two −128 entries the
    phase reaches only when it lands exactly on the wrap. It is a recorded cycle, not a formula, and the map holds
    patch data only.
    - **Decision (user):** approximate it. The record carries the cycle's mean and its 8 strongest harmonics (5, 6,
      7, 12, 17, 18, 19, 42; f32 bits) plus the two tail entries (`records.py` `harmonic_fit`). The engine rebuilds
      entry i as `floor(dc + Σ amp·cos(2π·h·i/1008 + phase) + 0.5)`.
    - The cycle fits at 27.7 dB SNR (max error 13 of ±128). The rendered sample matches the original within 0.01 dB
      in loudness and within 0.2 dB per octave up to 1 kHz; from 2 to 8 kHz it is 1.2–4.9 dB lower (the cycle's
      noise-like residual, about 40 dB below the sample's strongest band).
    - Instrument 1 is therefore judged at song level only, and its frame parity is skipped.
  - **Pure's windows** start before the generator's output (`skip` −109 … −78, drifting +1 per sample) and end
    before its last frames. Frames outside the generator's output are excluded from parity.
  - **Instrument 21** is empty in the XM (the program generates it): no entry.

### D10. Synth playback (listening, task 7.2, decided 2026-11-12)

Listening to the faithful build: the generators sounded sampled, as in the original, where the intro rendered each
sample once and the tracker resampled it, so pitch, filter sweeps, steps and envelopes moved together, at 8 bits. The
user chose to replace that with synth playback (no optional faithful mode, no song-level parity):

- **Reference rate.** Each record carries `f32` rate (Hz) in the header (layout version 2; version 1 is rejected): the
  playback rate its sample holds longest in the song (sum of tick frames per 0.01 Hz bin, converter). The generator
  always runs at that rate: `tick` = rate / song rate call frames per output frame, through the clocked resampler.
  The most-played note sounds as the original did, apart from the rounding.
- **Pitch.** `r` = slot pitch × 256 / rate (the note, transpose, bend and the slot's own tuning). It multiplies only the
  oscillators' phase steps: the phrase voice's phase step (`pitch·r`), the pad's per-partial step (closed form: a
  position advancing by `r`, in `Gen::b`), the chirp's `r/v`, the stack's partial steps, the sine mix's `32·r`, the
  noise burst's table read (position in `Gen::b`). Time state (steps, gates, slides, cutoff rises, LFO and vibrato
  phases, gains, comb delays) does not depend on `r`. The noise generators stay one draw per call frame.
- **No rounding.** The output is the generator's value clamped to the 8-bit range, / 128. The original's integer
  stores at the output (`clip8`'s return, the chirp's clamp) go; the clamps of the filter state stay. At `r` = 1 the
  values stored as the original stored them are its frames: the frame-level parity (D7.1) runs there, 54/54.
- **Forward only.** A run's state now depends on the pitch it ran at, so a backward pass cannot be served as the
  reversed forward run: every record plays its backward runs forward (as the comb records already did). The blocks and
  the paced backward fill go; the snapshots and the loop-start anchor stay (their time state is pitch-independent;
  their phases are the pitch they ran at). A seek replays at the note's pitch, given at the note-on.
- **Converter timing.** A record key's trigger paths are computed at its reference rate (every tick's rate replaced),
  so loop runs and sample ends keep the reference note's timing at every pitch; the pitch classes and bend lanes are
  unchanged and become `r`.
- **Consequences.** Song-level parity against the original no longer applies (the report keeps the rows for
  reading); frame parity holds at `r` = 1 only. Pool per voice shrinks by the 2 KB of blocks.

### D11. Key follow and the shared reverb bus (listening, 2026-11-15)

Listening to D10: the original had more bass, and the songs had many identical devices.

- **Key follow.** In the original a low note slowed the whole sample, its filters and formants too; D10 kept the
  filters at the reference rate, so low notes stayed bright (Theta: 125–250 Hz up to 0.8 dB under, 16 kHz 1.4 dB
  over the original). The record filters are two-pole loops `vel = (in − g·out)/den + k·vel; out += vel`, resonance
  about `√(g/den)`: at time scale `s` the denominator goes over `s²` (floored at `min(den, g/2)` for stability), the
  loss `1 − k` times `s`, a differentiator's factor and Pure's added velocity over `s`. `s = r^p` with `p` the slot's
  shape 0 (0–1, modulatable; the converter writes 1); the pad's vibrato filter (time, not pitch) does not follow.
  At `s` = 1 the original's arithmetic runs unchanged (the frame parity holds). Published Theta: 125 Hz −0.41 dB,
  16 kHz +1.02 dB (tilt 2.1 → 1.4 dB).
- **Shared reverb bus.** The compact layout gives every layered track the same freeverb (`compact::REVERB`, 12 %
  wet): Theta 28, Pure 29. Freeverb is linear (no freeze), so `(1 − w)·x + w·W(x)` per track equals the track to the
  master at `1 − w` plus a fully wet bus receiving it at `w`: `compact::share_reverb`, every XM conversion with two or
  more such tracks (Fudge, the three TBL songs too: renders within one 16-bit step, TBL identity re-recorded, the
  layered layout unchanged). Tracks that overlap in time stay apart: their volume, pan and bend lanes are per track.

### D12. Fewer tracks: silent tails and louder doubles (listening, 2026-11-16)

Too many devices in Quad: the extra tracks per instrument (Theta 21, Pure 24) came from notes overlapping on other
channels. Measured (a packing probe): Theta 2 blocked by a silent tail (a pad chord at volume 0, still held), 8 by
the same note restarted on another channel 0.1–0.2 s later (louder, or both fading in from silence, which the
"lower first-tick volume" echo rule missed), 11 real chords/octaves; Pure 0, 8, 16.

- `compact::trim_silent` (compact layout only): a note ends at its last heard tick when silent from there. Exact.
- `compact::layers`: a same-note copy on another channel while the kept one sounds (≤ 2.5 s) is an echo tap at any
  level, its gain the first-tick ratio (or the loudest ticks' when the kept one starts silent). Approximate, as the
  TBL taps: the track's tap pattern is its most common one.
- Theta 52 → 40 tracks, 73 → 57 devices; Pure 63 → 55, 90 → 82; TBL and Fudge also lose doubles (release layout;
  TBL identity re-recorded, the layered layout unchanged). Release renders vs the original: Theta −0.71 → −0.95 dB,
  Pure +0.64 → +0.60 dB.
- Real chords stay on their own tracks: their volume, pan and bend lanes are per XM channel.

### D13. Ping-pong passes play backward (listening, 2026-11-16)

D10 played a backward pass forward from its lowest frame: on Theta's pads (ping-pong loops over nearly the whole
50 000-frame sample) every turn restarted the sweep at the loop start, the bright part, where the original's sweep ran
back down. A record without a comb now plays backward again: the run keeps two blocks of `S` (1024) output values per
voice (`run_need`: 8 KiB); a forward run writes what it plays, so a turn reads the last frames reversed and replays
nothing; going down, the next lower block fills ahead from its snapshot, two steps per frame (one block's fill
finishes at once only when a backward run starts in a block's last frames). Comb records stay forward (D9). The
converter marks those records seekable again (`tone_events` writes the backward byte at the pass's top).

### D14. Time follow (listening, 2026-11-16)

D10 fixed the time base (only the oscillators followed the note); the original slowed or sped up the whole sample:
Theta's pad, playing octaves apart, swept twice as fast as the original on the low notes, its loop turning twice as
often (heard as restarts) and brighter. A record slot's shape 1 is now **time follow** `q` (0–1,
`shape::REC_TIME_FOLLOW`): with `r` the slot pitch over the reference rate, the run's clock is `tick·r^q`
(`osc::record_clock`), the generator's pitch `r^(1−q)` (key follow then applies to that pitch). At `q` = 1 the pitch is
exactly 1: the original's sample at the note's speed, unrounded, through the clocked resampler (its reconstruction
low-pass below one call frame per output frame). The converter writes `q` = 1 and times each trigger at its own
playback rate again (`reference_rates` still sets the header rate, the pitch-1 rate of `q` < 1). Theta's pad solo
against the original (34–36 s): spectral centroid 983/730 Hz against 985/741 (D10: 946/895, the strongest partial an
octave off).

### D15. The pitch-1 cache (CPU, 2026-11-16)

With time follow 1 (D14) every record runs at pitch exactly 1, so its values never depend on the note: each voice
recomputed the same sample on every note, loop turn and backward pass (profile: the truncating f32 stores `f32t`
and the filters, about 45 % of a Pure render). Each run now keeps a cache of its generator's values before the comb,
`frames` floats from the pool (Theta 14.4 MB pool, Pure 33.3 MB, from 10.5 and 23.1), filled as runs first reach them
(`front`, the state at the watermark `known`; a seek past it computes the frames between once). At pitch 1 a note-on
replays nothing and every frame reads the cache, forward or backward; a comb record's comb still runs live on the
cached values (its lines carry over, D9). Another pitch runs live as before. The renders are byte-identical.
Host (`release`, size): Theta 103 → 22 s, Pure 142 → 39 s for about 270 s of audio. The browser engine (`synth.wasm`,
first 60 s, cache still filling): Theta 21 → 10 % of a core, Pure 67 → 16 %. Building it for speed (`opt-level 3`)
would add 1.5–3 points for 240 KB more: it stays on `release`.

## Risks / Trade-offs

- **Frozen once published:** the positions, the record layout and the snapshot interval. Mitigation: this review
  (task 1.2) and the 3.1 layout review.
- **Pure is approximate by decision (D9):** the first loop pass lacks the folded tail, and ping-pong plays as a
  forward loop. Judged at song level.
- **x87 drift** (phases near 10⁷, long filters). Mitigation: the D5 discipline, the Fudge-form target, per-engine
  debugging.
- **Turn positions round to 16 frames** (the byte contract). Loop ends at frames that are not a multiple of 16 turn
  up to 8 frames off. Accepted, as for Fudge: song metrics bound it.
- **Turns dropped by `LANE_LEAD`** play on in the old direction until the next note-on. Counted in the report;
  accepted if rare.
- **Pool growth:** about 34 kB per voice for the ring. A comb record adds Σ D floats per voice, up to 1.05 MiB
  (Pure instrument 7), bounded at 4 MiB.
- **The chunk sample section takes a second meaning.** Mitigation: the naming slot's type decides, the magic and kind
  are checked, and GSM-only chunks parse exactly as before (TBL identity, goldens).
