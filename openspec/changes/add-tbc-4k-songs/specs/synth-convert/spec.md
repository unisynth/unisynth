## ADDED Requirements

### Requirement: Carved TBC 4k songs
`tools/elevated-parity` SHALL accept the songs `sincere`, `nucleophile` and `haumea`
alongside `receptor`, through one build table per tool. `build-ref.sh <song>` SHALL:
- unpack the intro's exe once (`crinkler-unpack.py`)
- carve the song (`carve.py`)
- render the reference with the build's own `generateMusic` (`dump-ref.c` under Wine, x87 at 24 bits, `--solo k`)

`parity.ts` SHALL judge each song with the Elevated song-parity tolerances.

#### Scenario: Acceptance
- **WHEN** `parity.ts --solo --capture sincere` runs with the exe present
- **THEN** the converted song and its solos pass against the reference, and against the capture

#### Scenario: Receptor unchanged
- **WHEN** `build-ref.sh receptor` runs before and after this change
- **THEN** `music.asm`, `music.h` and `receptor.wav` are byte-identical

### Requirement: Carve checks
`carve.py` SHALL fail, naming the song and the check, and write nothing, unless:
- the tree walks to its terminator under the build's machine table
- every sequence index names a pattern
- the step and rows match what the build's code reads

#### Scenario: Bad address
- **WHEN** a build table names a tree address that does not walk to its terminator
- **THEN** `carve.py` names the song and the failing check, exits non-zero and writes nothing

### Requirement: Carved songs captures and material
`captures.sh` SHALL fetch the captures that exist: Sincere `G7O0NmA_dDo`, Nucleophile `89_lx_8hW2s` and Haumea
`LTX2ILzTL6Y`. The exes, dumps, carved files and WAVs SHALL stay outside the repo. When a song's exe or
capture is absent, the tools SHALL skip it with a message and exit 0.

#### Scenario: Exe absent
- **WHEN** `~/Downloads/zenekk/TBC-Haumea` holds no `Haumea.exe`
- **THEN** `build-ref.sh haumea` and `parity.ts haumea` print a skip message and exit 0

### Requirement: Elevated build rules
`synth-convert elevated` SHALL accept `--build <name>` (`atrium`, `elevated`, `receptor`, `sincere`, `nucleophile`,
`haumea`). The flag selects the machine table and each build-specific rule found in that build's code.
Each rule SHALL be documented, with its code address, in `docs/synth/elevated.md` and
`research/elevated-synth.md`. Without `--build`, the converter SHALL behave as before.

#### Scenario: Existing songs unchanged
- **WHEN** Atrium, Elevated and Receptor are converted before and after this change, with and without their `--build`
- **THEN** the song blobs are byte-identical

#### Scenario: Unknown build
- **WHEN** `--build foo` is given
- **THEN** the converter lists the known builds, exits non-zero and writes nothing

### Requirement: Builds beyond the engine
A build whose synth needs behaviour the unified engine cannot express SHALL NOT be accepted by `--build`. Its
difference SHALL be recorded in `research/elevated-synth.md` for a separate proposal.

#### Scenario: Engine gap
- **WHEN** a build's synth machine or song format differs beyond the engine or the carve (Minidisk's streaming
  renderer and `[opcode][u16 size][params]` machine records)
- **THEN** it is not a `--build` value, and the research notes name the difference and its code address

## MODIFIED Requirements

### Requirement: Elevated note rules
Synth machine k SHALL read its rows from `_sequence_data[k·rows …]`. Row r, step s SHALL be at frame
`(16·r + s)·step`. A note byte n in 1–126 SHALL start MIDI note n − 1: the synth's first frequency is
`note_freq_start` = 1.749869973·10⁻⁴ cycles per sample (7.7168 Hz, a semitone below MIDI 0) multiplied `2n` times by
`2^(1/24)`. Each channel SHALL be monophonic: a new note cuts the sounding one at once. Notes `0x7F` and `0xFF` SHALL
cut the sounding note without starting one: the converter emits a note-off, which ends a linear envelope at once.
Notes 0 and `0x80` SHALL leave the sounding note playing. A note's envelope SHALL be the linear timed envelope (attack,
decay, hold = the machine's sustain frames, release; sustain level ½), so it ends on its own after
`attack + decay + sustain + release` frames with no note-off.

A note byte `0x80 | n` (n in 1–126, the Receptor build's glide flag) SHALL start MIDI note n − 1 and slide its pitch
linearly in frequency towards the note of the next non-empty byte of the same pattern (byte m: MIDI m − 1; a cut: 126),
searched cyclically from the following step, at the rate that reaches it after that many steps. The slide SHALL run
until the next non-empty step in time or the note's envelope end. The converter SHALL carry it as a pitch-bend lane on
the track (within 0.05 semitones of the curve, byte 128 outside glides) with the instrument's bend range set to the
largest offset needed; a glide whose end is more than 24 semitones away SHALL play its note shifted by whole semitones
so both ends fit.

#### Scenario: Long note over empty steps
- **WHEN** a channel holds a note whose envelope lasts 3 steps, followed by two empty steps
- **THEN** the note plays its whole envelope

#### Scenario: Cut
- **WHEN** the step after a note holds `0x7F` or `0xFF`
- **THEN** the note is silent from that step's frame

#### Scenario: Pitch
- **WHEN** a step holds note byte 70
- **THEN** the note sounds at MIDI 69, 440 Hz, as the original's `note_freq_start · 2^(140/24) · 44 100`

#### Scenario: Glide
- **WHEN** step 0 holds `0x80 | 58` and step 2 holds 70
- **THEN** the pitch rises from 220 Hz to 440 Hz linearly in frequency over the two steps (330 Hz half way)
