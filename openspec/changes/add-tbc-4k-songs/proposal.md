# Proposal

## Why

Five songs on Mentor's 4k synth already play in unisynth: Atrium, Elevated and Receptor (`add-receptor-import`). A
survey of TBC's whole pouet list (group 1623, 2026-11-11; `~/Downloads/zenekk/TBC-4k-inventory.md`) found four more
Crinkler 4ks from 2007–2008 that carry the same synth, with music by Puryx and synth by Mentor. None released its
source. Together they hold six songs:

| Intro | Release | Songs | Machine table (unpacked image, base 0x410000) |
|---|---|---|---|
| Sincere | Solskogen 2008, 2nd combined intro, pouet 51003 | 1 | 8 entries @0x421618 |
| Nucleophile (with Portal Process) | Assembly 2008, pouet 51114 | 1 | 8 entries @0x4217c8 |
| Haumea (with Loonies, Excess) | Function 2008, pouet 51775 | 1 | 7 entries @0x421fa8 |
| Minidisk | The Meltdown 2007 4k, musicdisk, pouet 32742 | 3 (Presence, Ambivalence, Last Minute Hack) | 7 entries @0x420ad4 |

All four images hold the synth's filter cutoff scale (`0x38156592`, Receptor's) and a machine tree in the known
format. A first byte comparison against Receptor finds:
- delay, compressor, mixer, sine and allpass identical, or nearly so, in Sincere and Haumea
- the synth machine and filter differing in every build
- Nucleophile drifting further
- Minidisk, the oldest, drifting the most

## What Changes

- **Generalised dump tooling.** `carve.py` and `dump-ref.c` take a per-build table instead of Receptor's constants:
  addresses of `generateMusic`, the tree, sequence and patterns, step and rows, and Minidisk's per-track selection.
  `build-ref.sh`, `parity.ts`, `captures.sh` and `make-demos.py` accept the new songs.
  Receptor's output stays byte-identical.
- **Per-build reverse engineering.** For each build, the synth machine and filter are compared with Atrium's and
  Receptor's at instruction level, and the differences are recorded in `research/elevated-synth.md`.
- **Converter rules.** Each difference that changes the sound becomes a converter rule in `synth-convert elevated`,
  selected per song. A difference the unified engine cannot express stops that song: it is recorded and proposed
  separately.
- **Parity.** Each song is checked against the intro's own `generateMusic` under Wine, plus its YouTube capture where
  one exists (Sincere `G7O0NmA_dDo`, Nucleophile `89_lx_8hW2s`; Haumea and Minidisk still to find).
- **Publication.** Passing songs are published as adapted versions, like Atrium, Elevated and Receptor: DAW
  demos, the songs page's "TBC 4K intros" group, and `NOTICE.md`. The permission request already made to Puryx and
  Mentor is extended to name them.

Out of scope:
- The 2003 intros (Demobilization, Blue Light District): an older Mentor synth without this machine table.
- Clinkster songs (Wishful Twisting, Neuron).
- Maintenance (2017; newer Crinkler; unknown synth).
- Micropolis and Benitoite (other synths).

Depends on `add-receptor-import` (its tools and glide rule), which must be committed first.

## Discipline Skills

`systematic-debugging` (parity failures per build), `doubt-driven-review` (each new converter rule, and references
built from the intros' own binaries).

**Scope change (2026-11-12):** Minidisk moved to its own change, `add-minidisk-songs`: it is an earlier streaming
generation of the synth with its own machine-record format (`research/elevated-synth.md` §13).
