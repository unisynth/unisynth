# Spec Delta

## ADDED Requirements

### Requirement: Quad map records
`tools/xm-gen/extract.py` SHALL write a record for every generated sample of Pure and Theta: a functional engine id,
the parameters, up to 16 steps of (note, gate %, slide flag), and the generator state at the sample's entry as the
emulator sees it. f32 values SHALL be written as their u32 bit patterns. No `poespack` entry SHALL remain, and the
records SHALL hold patch data only.

#### Scenario: Theta records
- **WHEN** Theta's map is extracted
- **THEN** its 23 generated samples carry records: `phrase-voice` for 5, 7, 9–16 and 19–27, `additive-pad` for 4, 6
  and 8, `sine-chirp` for 17

### Requirement: Record engines in the converter
The converter SHALL play `phrase-voice`, `additive-pad`, `sine-chirp`, `partial-stack`, `sine-mix` and `noise-burst`
entries with the matching engine types. They
SHALL be seekable, take capacity 1 and the note byte contract, and write their record into the track's instrument
chunk sample section, named by slot 1's sample index. A record that is out of range, longer than 65 536 frames, or of
the wrong kind SHALL be an error naming the instrument, sample and field.

#### Scenario: Comb records loop forward
- **WHEN** a Pure comb record with a ping-pong loop is held past its loop end
- **THEN** it re-enters at the loop start going forward, as a forward loop

#### Scenario: Converted song
- **WHEN** Theta converts with its map
- **THEN** the song loads, every generated track's slot 1 has its engine type, and its record entry parses

#### Scenario: Fudge unchanged
- **WHEN** Alien Sex Clone converts after this change
- **THEN** its song is byte-identical to before

### Requirement: Quad per-sample parity
Each record SHALL render, one engine frame per step, frames within 1 LSB of 8 bits of the reference sample (the
executable's, for Theta's compo build) on at least 99.9 % of its frames, none off by more than 8 LSB. The test SHALL
skip when `$ZENEKK_DIR` is absent.

#### Scenario: Sample parity
- **WHEN** the parity test runs with the material present
- **THEN** all 23 Theta generated samples are within target, and the Pure records' generators before their combs are
  within target where the emulation exposes the float buffer, except Pure's instrument 1, whose stored cycle the record
  approximates by harmonics (judged at song level)

#### Scenario: Song rows
- **WHEN** `tools/unisynth-parity/plain-xm.ts` runs
- **THEN** the `quad-theta` and `quad-pure` rows are judged, and the report names Theta's instruments 4, 6, 7 and 8 as
  following the compo executable, and counts the turns dropped by `LANE_LEAD`
