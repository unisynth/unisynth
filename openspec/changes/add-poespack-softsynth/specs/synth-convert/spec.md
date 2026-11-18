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
SHALL take capacity 1 and the note byte contract, play their backward runs backward, and write their record into the
track's instrument chunk sample section, named by slot 1's sample index. A record that is out of range, longer than 65 536 frames, or of
the wrong kind SHALL be an error naming the instrument, sample and field.

#### Scenario: Ping-pong loops play backward
- **WHEN** a record without a comb, with a ping-pong loop, is held past its loop end
- **THEN** its next note-on starts at the sample's top with the backward byte (a comb record's goes forward)

#### Scenario: Converted song
- **WHEN** Theta converts with its map
- **THEN** the song loads, every generated track's slot 1 has its engine type, and its record entry parses

#### Scenario: Fudge unchanged
- **WHEN** Alien Sex Clone converts after this change
- **THEN** its song is byte-identical to before

### Requirement: Record key follow in the converter
The converter SHALL write key follow 1 on every record slot, so the filters follow the note as the original's
resampled sample did.

#### Scenario: Converted key follow
- **WHEN** Theta converts with its map
- **THEN** every record slot's shape field 0 is 1

### Requirement: Silent tails free the track
In the compact layout the converter SHALL end a trigger at its last heard tick (volume and frequency above 0) when it is silent from there to its end, so a later note of the same record can share its track.

#### Scenario: Silent tail
- **WHEN** a note is at volume 0 from its 8th tick and the same record's next note starts on another channel at its 10th
- **THEN** both play on one track, the first ending after 8 ticks

### Requirement: Shared reverb bus
When two or more tracks of an XM conversion end in the ambience reverb with no lane on it, the converter SHALL move it to
one bus track before the master: the same reverb fully wet, receiving each such track at the reverb's wet share, the
master taking those tracks at the dry share and the bus at 1. The bus SHALL be named "Reverb (shared)".

#### Scenario: Same mix
- **WHEN** a song with two reverb tracks and one without converts
- **THEN** it holds one reverb, and its render equals the per-track reverbs' within float rounding

#### Scenario: One reverb track
- **WHEN** only one track carries the reverb
- **THEN** the song is unchanged

### Requirement: Record reference rate
Each record's reference rate SHALL be the playback rate its sample holds longest in the song (0.01 Hz bins). The
converter SHALL write time follow 1 on every record slot and time each trigger's runs (loops, ends) at its own playback
rate, as the original's sample.

#### Scenario: A note an octave up lasts half as long
- **WHEN** a record's sample without a loop is played once an octave above its reference rate and three times at it
- **THEN** that note ends after the sample's frames at twice the reference rate, the others at the reference rate

### Requirement: Quad per-sample parity
Each record SHALL render at pitch 1, one call frame per step and each value stored to 8 bits as the original stored
it, frames within 1 LSB of the reference sample (the executable's, for Theta's compo build) on at least 99.9 % of its
frames, none off by more than 8 LSB. The test SHALL skip when `$ZENEKK_DIR` is absent.

#### Scenario: Sample parity
- **WHEN** the parity test runs with the material present
- **THEN** all 23 Theta generated samples are within target, and the Pure records' generators before their combs are
  within target where the emulation exposes the float buffer, except Pure's instrument 1, whose stored cycle the record
  approximates by harmonics (judged at song level)

#### Scenario: Song rows
- **WHEN** `tools/unisynth-parity/plain-xm.ts` runs
- **THEN** the `quad-theta` and `quad-pure` rows are judged, and the report names Theta's instruments 4, 6, 7 and 8 as
  following the compo executable, and counts the turns dropped by `LANE_LEAD`

## MODIFIED Requirements

### Requirement: Layered triggers dropped
By default the converter SHALL drop a trigger that repeats a kept one (same instrument, sample, XM note and sample offset, on another channel) when it starts at the same tick, or later while the kept one still sounds (before its sample ends, at most 2.5 s after it), at any level: a later copy is an echo tap at its first-tick volume over the kept one's, or at their loudest ticks' ratio when the kept one starts silent. Triggers are taken in time order. The converter SHALL print `layers N dropped (P same-tick, E echoes)` on stderr.

#### Scenario: Stereo pair
- **WHEN** one note plays at full volume hard left on one channel and hard right on another at the same tick
- **THEN** one trigger remains

#### Scenario: Echo tap
- **WHEN** a note at volume 64 is followed 3 rows later by the same note at volume 32 on another channel while the first still sounds
- **THEN** the later trigger is dropped and the first is unchanged

#### Scenario: Louder double
- **WHEN** the same note follows 10 ticks later on another channel at 1.5 times the volume while the first still sounds
- **THEN** it is dropped as an echo tap of gain 1.5

#### Scenario: A louder or later note stays
- **WHEN** the same note follows on another channel after the first has ended (louder or not), or another sample or the same channel follows
- **THEN** both triggers remain

