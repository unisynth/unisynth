# Proposal

Follows `add-plain-xm-import` (generator maps, the shared conversion flow, the note byte contract) and
`add-fudge-softsynth` (engine oscillator types: the clock from pitch, start and backward bytes, the v3 type patch).

## Why

Quad's Pure (The Party 1998, music by Darkxceed) and Theta (Wired 1998, 1st PC 64K, music by G-Day) synthesized all
but three or four samples with Darkxceed's "poespack". Their maps (`tools/xm-gen/maps/quad-*.json`) mark those samples
`poespack` with their generation slot only. No engine plays them, so neither song can be converted, and the plain-XM
parity reports both as pending.

Unlike Fudge's generators, every poespack sample carries state across tens of thousands of frames: a feedback filter,
an f32 phase that grows to about 10⁷ (its rounding is part of the sound), and a random generator shared by all
samples. Both songs play these samples backward for long stretches: Theta about 820 s of ping-pong backward passes
(instruments 4–8), Pure about 1000 s (1–4, 7, 8, 17, 23). Fudge's seeks (closed form, or a replay of a few hundred
frames) do not scale to that.

## What Changes

- **Extraction:** `tools/xm-gen/extract.py` hooks poespack's generator entries in both executables. For each
  generated sample it writes a record: the engine id, the voice's parameters, the 16 steps of note, gate and slide,
  and the generator state at the sample's entry (filter memory, phases, random seed). `poespack` is split into
  functional engine ids: `phrase-voice`, `additive-pad` and `sine-chirp`. Pure's extra generators and its
  instrument-32 loop are mapped onto these, or into a new type by a design amendment (position 17 reserved).
- **Engine oscillator types** "Phrase voice", "Additive pad" and "Sine chirp" at free odd positions 11, 13 and 15,
  each behind its own feature (`us-osc-phrase-voice`, `us-osc-additive-pad`, `us-osc-sine-chirp`), run through the
  clocked machinery as Fudge's are.
- **Record entries in the chunk:** an engine slot's record is too large for shape values. It is stored as an entry of
  the instrument chunk's sample section and named by the slot's raw, structural sample index, as a sampler slot
  names its sample.
- **Checkpoint ring per voice:** while a voice plays forward, it stores a snapshot of the engine state every 1024
  engine frames in a per-voice pool buffer. Backward passes, loop re-entries and seeks restart from the nearest
  snapshot and replay into a double-buffered 1024-frame block. Every frame is exact, and the cost is about one replay
  step per output frame.
- **Converter:** `xmgen/poes.rs` implements the engines. They take capacity 1, are seekable, and keep the default one-note-per-run
  events and the byte contract. The phrase voice's steps live in its record, so the proposed phrase events and lanes
  are dropped (design D2).
- **Parity:** per sample against the reference renders, then the song rows. Theta follows the 1998 compo
  executable: its instruments 4, 6, 7 and 8 differ from the later-build XM, and the report records it.
- **DAW:** labels for the new types. A record is shown read-only, not edited.
- **Publication:** the `quad-pure` and `quad-theta` songs (meta from `research/xm-softsynth-intros.md` §6), NOTICE,
  the songs-page group "GUS 64K intros, 1998", and a site rebuild.

## Discipline Skills

`doubt-driven-review` (record format in the chunk, positions, the checkpoint ring), `performance-optimization`
(note-on and backward-pass budget), `systematic-debugging` (x87 parity gaps).

## Capabilities

### Modified Capabilities
- `unified-synth`: record engine types (phrase voice, additive pad, sine chirp), record entries in the sample
  section, the checkpoint ring.
- `synth-convert`: the Quad maps' records, the poespack engines, per-sample and song parity.
- `synth-daw`: labels for the record engine types and the read-only record.
