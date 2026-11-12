# src/needs.rs (sidecar: full detail of the AGENTS.md row)

Pull-only (not auto-injected).

- Host (`std`): modules a song needs.
- `instrument(chunk, reach)` = key set of `instrument_why` (modules with the parameters that call for each, `Why`); mirrors `check_modules`/`check_voice`/`check_v2`/`Kind::all`/`smp::pool_need` over the span each automated parameter reaches (a lane on a mod source/target reads every envelope and reaches noise; a routing or Add lane needs `MATRIX`/`MATRIX_ADD`;
- `CHUNK_WIDE` when `Chunk::wide()`;
- `SPEECH` with text;
- `STRIP` for the channel strip or an aux oscillator; clocked → `OSC_CLOCKED`; naive types, combine, filter forms, env law/curve/slopes, LFO and voice settings, quirks).
- DLS wave and instrument sources need `us-sample-dls`.
- `effect(kind, chunk)` → `fx::module_of`;
- `feature(id)` → `module::feature`.

## History

- See change: add-unified-synth, shrink-unified-synth, add-v2-import, add-cauldron-xm-import, unify-v2-algorithms 6.5–6.8
- RBJ / notch slots whose `form` can be 1 (stored or by a lane) also report `us-flt-feedback` ("Tunefish 3's form"; add-tf3-import 6.4).
- Reports `us-osc-pair` (type), `us-voice-drop` (`drop.rate` reach > 0), `us-env-linear` (`envN.linear` reach on); the fields' two-byte indices bring `us-chunk-wide`. See change: add-elevated-import.
- Types 7/9 → `OSC_SHAPER_TONE`/`OSC_SWEEP_DRUM`. See change: add-fudge-softsynth.

- add-poespack-softsynth: record engine types (`osc::record`); see the directory row and `docs/synth/unisynth.md` "Record types". See change: add-poespack-softsynth.
