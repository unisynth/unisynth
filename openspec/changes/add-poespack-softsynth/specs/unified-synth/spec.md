# Spec Delta

## ADDED Requirements

### Requirement: Record engine types
The oscillator-type choice SHALL hold six record engine types, each with its own feature: 11 "Phrase voice", 13
"Additive pad", 15 "Sine chirp", 17 "Partial stack", 19 "Sine mix" and 21 "Noise burst". They SHALL follow the
engine-type rules of the Shaper tone and Sweep drum, and fail at load without their feature, naming the module.

#### Scenario: Existing songs unchanged
- **WHEN** the existing golden songs and Alien Sex Clone render in a build with the six features
- **THEN** they are byte-identical to their goldens

#### Scenario: Feature names
- **WHEN** the build features are listed
- **THEN** they include `us-osc-phrase-voice`, `us-osc-additive-pad`, `us-osc-sine-chirp`, `us-osc-partial-stack`,
  `us-osc-sine-mix` and `us-osc-noise-burst`

#### Scenario: Missing module
- **WHEN** a patch with a Phrase voice slot loads without `us-osc-phrase-voice`
- **THEN** the load fails with `UnsupportedModule` naming the phrase voice oscillator

#### Scenario: Feature list
- **WHEN** the feature list of a song whose instruments use a Phrase voice and only records in their sample sections
  is computed
- **THEN** it names `us-osc-phrase-voice` and not `us-sample-gsm`, and a build with exactly those features loads and
  renders the song

### Requirement: Engine records
A record engine slot SHALL name its record by its raw sample index (1-based), an entry of
the sample section. The index SHALL be structural.

#### Scenario: Missing record
- **WHEN** a Phrase voice slot names entry 2 and the sample section holds 1 entry
- **THEN** loading returns an error

#### Scenario: Not automatable
- **WHEN** a song automates the sample index of a Phrase voice slot
- **THEN** the slot keeps playing the record it loaded with

### Requirement: Record layout
A record SHALL be, little-endian: `"ER"`, `u8` version 2, `u8` kind (1 phrase voice, 2 additive pad, 3 sine chirp, 4
partial stack, 5 sine mix, 6 noise burst: the oscillator type / 2 − 4), `u8` flags (bit 0 Pure's build, bit 1 comb; no
other bit), `i32` skip, `u32` frames (1–65 536), `f32` reference rate (Hz, 1–1 000 000), the kind's body, and the comb
block when flagged. Any other version SHALL be rejected.

#### Scenario: Unknown flag
- **WHEN** a record's flags byte has bit 2 set
- **THEN** loading returns an error

#### Scenario: Version 1 record
- **WHEN** a record's version byte is 1
- **THEN** loading returns an error

### Requirement: Record bodies
Each kind's body SHALL hold its fields in the order of the scenario below, and a record's length SHALL be exactly that
of its fields: the counts it holds (steps, partials, stacks, harmonics, segments, passes) fix it. Floats SHALL be f32 or
f64 bit patterns and finite.

#### Scenario: Body fields
- **WHEN** a record of each kind is read
- **THEN** its fields come in this order:
  - phrase: `u8` mode, integrator (0 direct, 1 leaky, 2 held), clip bias, three table ids, steps (1–16); `u32` step
    length; `u16` cutoff maximum; `f32` integrator divisor, res, rise, slide, base, noise, three ratios, three gains;
    51 track bytes (17 notes `i8`, 17 gate % ≤ 100, 17 slide flags); LFO `u8` on, table, `i8` sign, `f32` depth, rate,
    start phase; entry state `f32` cutoff, input, output, phase, previous input, velocity, `u32` LCG state (155
    bytes);
  - pad (Theta's build only): `u8` table, law, vibrato, filter, first-frame overflow, partials (1–20), noise shift;
    `i16` noise scale; `u16` index multiplier; `f32` gain, div, base, mul, depth, vibrato cutoff, vibrato res; `f64`
    rise; post filter `u8` mode, bias, `f32` cutoff, res, output, velocity, previous input; per partial four 32-bit
    words (phase, rate or LCG state, output, velocity);
  - chirp: `f32` velocity, phase, gain; `f64` velocity step, gain step;
  - stack (Pure only): `u8` stacks (1–4), each: `u8` form, table (4 = formula), partial count, the partial numbers, `f32`
    gain; filtered `u8` carry, `u16` position divisor, eight `f32` (cutoff, res, vibrato divisor, n and mul, wrap limit
    and step, start phase), `u8` ramp on, two `f64`; LFO `u32` fill, four `f32` (depth, div, LFO div, add), `f64` rate
    multiplier; formula `u16` length ≤ 1022, `f32` mean, `u8` harmonics ≤ 16 of (`u16`, `f32`, `f32`), two `i8` tail
    entries; at most 32 partials in all;
  - sine mix (Pure only): five `f32` (cutoff, res, output, velocity, phase);
  - noise burst (Pure only): `u32` seed, three `f32` (res, velocity, previous input), `u8` segments (1–8) of (`f32`
    gain, `f32` cutoff, `u32` last position, rising, below frames);
  - comb (Pure only): `f32` gain, `u8` bias (< 128), pre passes, main passes (≥ 1), then each `u32` delay.

#### Scenario: Exact length
- **WHEN** a record has one byte more or one byte less than its fields
- **THEN** loading returns an error

#### Scenario: Records round-trip
- **WHEN** the converter encodes each of the 54 committed Quad records
- **THEN** each parses as its kind

### Requirement: Record frame functions
A record engine SHALL compute its frames from its record alone: parameters, steps and entry state. Every f32 store and
integer conversion inside the generator SHALL truncate toward zero. The output SHALL NOT be rounded to 8 bits: it SHALL
be the generator's value clamped to the original's 8-bit range, divided by 128.

#### Scenario: Pitch 1 is the original
- **WHEN** a record runs at pitch 1
- **THEN** each value, stored to 8 bits as the original stored it, equals the original's frame

### Requirement: Record synth playback
A record engine slot's ratio `r` SHALL be the slot pitch × 256 over the record's reference rate. The generator's
pitch (`r^(1−q)`, [Record time follow]) SHALL scale only the oscillators' phase steps (the phrase voice's oscillators,
the pad's partials, the chirp's `1/v` step, the stack's partials, the sine mix's phase, the noise burst's table read).

#### Scenario: An octave up, fixed time base
- **WHEN** a Phrase voice record plays one octave above its reference at time follow 0
- **THEN** its oscillators run at twice the phase step and its steps change at the same call frames as at the reference

#### Scenario: Timing at another note
- **WHEN** a record slot plays note 72 at a song rate equal to its reference rate, at time follow 0
- **THEN** it renders one call frame per output frame

### Requirement: Record time follow
A record slot's shape field 1 SHALL be its time follow `q` (0–1): its run SHALL advance `r^q` call frames per
reference-rate frame (steps, gates, slides, sweeps and loop turns follow the note) and its generator's pitch SHALL be
`r^(1−q)`. At `q` = 1 the pitch SHALL be exactly 1 (the original's arithmetic at the note's speed); at `q` = 0 the time
base SHALL stay the reference rate's.

#### Scenario: Time follow 1
- **WHEN** a Phrase voice record plays an octave below its reference at time follow 1
- **THEN** it runs at pitch 1, one call frame per two output frames, its first gate closing at twice the frames

### Requirement: Record key follow
A record slot's shape field 0 SHALL be its key-follow amount `p` (0–1). The generator's filters SHALL run at time scale
`s = r^p`: resonance `s` times higher (the denominator over `s²`, not below `min(den, g/2)`), the velocity's loss per
frame `s` times larger, a differentiator's factor over `s`. At `s` = 1 they SHALL be the original's arithmetic.

#### Scenario: Ringing an octave up
- **WHEN** an impulse enters a record filter at `s` = 2
- **THEN** it rings at twice the rate and dies in about half the frames, and stays bounded at `s` = 8

#### Scenario: No follow
- **WHEN** key follow is 0
- **THEN** the filters are those at pitch 1, whatever the note

#### Scenario: Table quirks
- **WHEN** the record engines' tables are built
- **THEN** each of Theta's tables (sine, saw, square) has entry 1023 = 0, the square's entry 511 is 0, Theta's sine
  entry 256 equals `trunc_f32(sin(512·3.1427/1024)·127)`, and Pure's saw entry 1023 is −127

#### Scenario: Random generator
- **WHEN** the generator steps from any 32-bit state `s`
- **THEN** its new state is `s·0x13A4E35 + 1` (mod 2³²) and its output `(s >> 16) & 0x7fff` of the new state

### Requirement: Record engine checkpoints
A record engine slot SHALL take from the pool, per voice, 64 state snapshots, and store its state at every multiple of
1024 call frames while it plays. A seek SHALL replay forward, at the note's pitch, from the nearest valid snapshot at or
below the needed frame, from the state at the last note-on's frame, or from the record's entry state. At one pitch
throughout, the frames SHALL equal those of a run from frame 0 exactly; a snapshot taken at another pitch carries that
pitch's oscillator phases.

#### Scenario: Seek equals replay
- **WHEN** an Additive pad note starts at frame 20 000 on a fresh voice
- **THEN** its frames equal frames 20 000 onward of a run from frame 0 at the note's pitch

### Requirement: Record pitch-1 cache
A record slot SHALL compute each of its generator's values at pitch 1 once per voice and load: a run SHALL keep its
values before the comb as it first reaches them (`frames` floats from the pool), and every later note-on, loop turn and
backward pass at pitch 1 SHALL read them; a comb SHALL run live on them. The output SHALL equal the live run's.

#### Scenario: Computed once
- **WHEN** a Phrase voice at pitch 1 plays frames 0–3 999 forward, 3 999–2 000 backward, then 1 000–3 999 forward
- **THEN** its generator steps once per call frame up to 3 999 in all, and every pass gives the run's values

### Requirement: Records play backward
A note-on with the backward byte SHALL play a record without a comb backward from its frame: the run's values in
reverse order, from two blocks of 1024 values per voice that a forward run writes as it plays and a backward run fills
ahead from its snapshots, at most a few generator steps per frame. A comb record SHALL play forward.

#### Scenario: Ping-pong turn
- **WHEN** a Phrase voice plays frames 0 to 3 699 forward, then a note-on with the backward byte at 3 699
- **THEN** it plays the same values in reverse order, replaying nothing at the turn

#### Scenario: Backward byte on a fresh voice
- **WHEN** a Phrase voice note-on at frame 3 500 carries the backward byte
- **THEN** it plays frames 3 500, 3 499, … of a run from frame 0

### Requirement: Record length
A record declaring more than 65 536 frames SHALL be rejected at load.

#### Scenario: Too long
- **WHEN** a Sine chirp record declares 70 000 frames
- **THEN** loading returns an error naming the entry

### Requirement: Record engine budget
No render call of one record-engine voice SHALL take more than 50 µs while it plays (reference machine, release
build). Seeks past the snapshots are measured and recorded.

#### Scenario: Playing budget
- **WHEN** the converted Theta renders
- **THEN** no render call of a record-engine voice that seeks nothing exceeds 50 µs

### Requirement: Record comb stage
A record whose generator ran feedback combs SHALL be played through live delay lines, one per comb pass of both
rounds, with the record's delays and gain, from the pool per voice. A note-on with the backward byte set SHALL keep the
lines running; any other note-on and `reset` SHALL clear them. The folded tail of the original SHALL NOT be reproduced.

#### Scenario: Fresh trigger
- **WHEN** a comb record's voice gets a note-on without the backward byte after an earlier note
- **THEN** its delay lines start empty

#### Scenario: Comb bounds
- **WHEN** a record declares a delay of 70 000 frames, 129 passes, or delays summing past 2²⁰
- **THEN** loading returns an error naming the entry

#### Scenario: Second loop pass
- **WHEN** a comb record with a forward loop over its whole length re-enters the loop
- **THEN** the delay lines carry the previous pass's tail into the loop start

## MODIFIED Requirements

### Requirement: Sample section
The sample section SHALL hold up to 255 entries, each with its own size. An entry named by a record engine slot SHALL
parse as a record: magic `ER`, version 1, a kind matching the slot's type, the kind's exact length, and finite floats.
Every other entry SHALL parse as a WaveSabre GSM sample chunk with no bytes after its compressed data and a size that
fits the remaining chunk. An entry named by both a record engine slot and a sampler slot SHALL be an error. Slots
SHALL refer to entries by 1-based number. A chunk without records SHALL parse exactly as before.

#### Scenario: Bad entries
- **WHEN** an entry has size 0, a size past the end of the chunk, a bad GSM header, or bytes after its compressed data
- **THEN** loading returns an error and does not panic

#### Scenario: Index past the section
- **WHEN** a GSM sampler slot refers to sample 3 and the section holds 1 sample
- **THEN** loading returns an error

#### Scenario: Record of the wrong kind
- **WHEN** an Additive pad slot names an entry whose record kind is the phrase voice
- **THEN** loading returns an error naming the entry

#### Scenario: Records without GSM
- **WHEN** a chunk whose only entry is a record loads in a build without `us-sample-gsm`
- **THEN** it loads

#### Scenario: Entry named twice
- **WHEN** a Phrase voice slot and a sampler slot both name entry 1
- **THEN** loading returns an error naming the entry

#### Scenario: Sampler names a record
- **WHEN** a sampler slot names an entry that starts with the record magic and no record engine slot names it
- **THEN** loading returns an error (it is checked as GSM) and does not panic
