# Design

## Context

- Material stays local in `~/Downloads/zenekk/TBC-<Name>/`: zips, exes, `*.unpacked.bin` dumps, carved `music.asm`
  and WAVs. The dumps are already made by `crinkler-unpack.py` (unicorn), base 0x410000:

  | Song | Dump | Size |
  |---|---|---|
  | Sincere | `Sincere.unpacked.bin` | 0x1224d |
  | Nucleophile | `Nucleophile1024x768.unpacked.bin` | 0x1200f |
  | Haumea | `Haumea.unpacked.bin` | 0x126d5 |
  | Minidisk | `Minidisk.unpacked.bin` | 0x135d0 |

- `add-receptor-import` established the pattern this change generalises:
  - unpack the exe
  - carve `music.asm`/`music.h` at the build's addresses, checked against immediates in its code
  - render the reference by mapping the dump into `dump-ref.c`'s `.bss` and calling the build's own `generateMusic`,
    with the x87 at 24 bits
  - convert with `synth-convert elevated`
  - compare with `parity.ts` (Elevated tolerances) and the capture check
- Machine tables found, and the first byte comparison of each routine with Receptor's (ratio of matching bytes over a
  crude routine span; the spans overrun, so low ratios on long spans are not conclusive):

  | Build | Entries | Identical to Receptor | Differs |
  |---|---|---|---|
  | Sincere | 8 | delay, compressor, sine, allpass; mixer 0.95 | synth, filter, entry 6 (atan?) |
  | Haumea | 7 (no atan, like Elevated) | delay, compressor, sine, allpass; mixer 0.90 | synth, filter |
  | Nucleophile | 8 | sine, atan | synth, delay, filter, compressor, mixer, allpass |
  | Minidisk | 7 | sine 0.93, compressor 0.97 | synth, delay 0.78, filter 0.76, mixer, entry 6 |

- The step size (`MAX_NOTE_SAMPLES`) is not an `imul` immediate in Sincere, Nucleophile, Haumea or Minidisk, unlike
  Receptor (4010 at three sites). Tempo may be in `_tempo_data`, as in Elevated, or computed. It is read per build.

## Goals / Non-Goals

**Goals**
- Each song carved, converted and passing the Elevated song-parity tolerances against its intro's own code.
- Every new rule is selected by the build. Atrium, Elevated and Receptor convert byte-identically.
- One build table per song in the tooling, with no per-song copies of the scripts.

**Non-Goals**
- New engine features. A difference that needs one stops that song and goes to its own proposal.
- Bit-exact output (as before: noise order, x87 precision, control grid).
- The visuals' sync counters.

## Decisions

1. **Build table, one place per language.** `carve.py` `BUILDS` gains the song's addresses and checks. `dump-ref.c`
   reads `GENERATE`, `TREE` and the span from a small per-song table chosen by its first argument, instead of
   `#define`s. Alternative: one `dump-ref` per song. Rejected: four copies of the same harness.
2. **Order: Sincere, Haumea, Nucleophile, Minidisk.** Sincere and Haumea share most machines with Receptor, so their
   differences are smallest and give the cheapest early result. Nucleophile and Minidisk drift more. Each song is its
   own task group, so a song that stops does not block the rest.
3. **Converter rules by build.** `synth-convert elevated` keeps reading the tree. A behaviour that differs is chosen by
   `--build <name>`, defaulting to the current detection. The tree alone cannot tell the builds apart: the same
   opcodes can mean different code. Alternative: detect from the data. Rejected: ambiguous, as Receptor's glide flag
   already showed.
4. **Minidisk's three tracks.** The musicdisk switches tracks with keys 1–3. Two models are possible:
   - per-track tree, sequence, patterns and tempo, carved as three songs (`minidisk-1..3`)
   - one generator with a track argument, rendered three times

   Which one is read from its code. Either way the result is three `music.asm` files and three songs.
5. **Reference trust.** As with Receptor, the reference is the intro's own `generateMusic`. Each carve is
   cross-checked:
   - the tree walks to its terminator under the build's table
   - every sequence index names a pattern
   - step and rows match what the code reads

   Each reference render also passes its capture check where a capture exists. Haumea and Minidisk may have no
   capture. Then the reference stands on the code alone, and that is noted in the report.

## Risks / Trade-offs

- [The synth machine differs in ways the unified instrument cannot express, for example another envelope shape or
  oscillator] → stop that song, record the difference, propose the engine change separately.
- [Minidisk's older generation differs in most machines] → it is last. It may become its own change.
- [Address errors when carving] → the carve's checks, and the reference rendered from the same dump, catch them.
- [No capture for Haumea or Minidisk] → acceptance rests on the reference parity alone. The report says so.
- [Permission for publication] → same authors as Atrium and Elevated. Publish as adapted versions, pending
  permission, as before. NOTICE and the permission record name the new songs.
