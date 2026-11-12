## Why

Minidisk (TBC, The Meltdown 2007, pouet 32742) is a 4k musicdisk with three songs by Puryx (Presence, Ambivalence,
Last Minute Hack) on an earlier generation of Mentor's synth. Change add-tbc-4k-songs found that it does not fit the
tree carve used for Receptor, Sincere, Haumea and Nucleophile, and moved it out (user decision, 2026-11-12).

## What we know (research/elevated-synth.md §13)

- Unpacked: `~/Downloads/zenekk/TBC-Minidisk/Minidisk.unpacked.bin`, base 0x410000, no call transform.
- A streaming renderer at 0x420322 keeps its state at 0x4301AC and renders 0x11B0-frame chunks through a chunk table
  at 0x420B04.
- Its machine list at 0x420CBC holds `[opcode][u16 size][params]` records whose state persists between blocks; the
  machine table has 7 entries at 0x420AD4 and the synth machine differs from the later builds.
- Keys 1–3 select the track; how (separate data per track, or a parameter) is still to read.
- Capture: YouTube `D-60ld8Spdw` (pouet's link).

## What Changes

- Read the streaming format and the per-track selection; carve `minidisk-1`…`minidisk-3`.
- A reference harness that runs the intro's own renderer per track (as `dump-ref.c`).
- `synth-convert elevated --build minidisk` (or a sibling reader) once the machines map onto the engine; a gap
  beyond the engine is recorded and stops the song.
- Parity with solos and capture; publication like the other TBC songs.

## Discipline Skills

`systematic-debugging`, `doubt-driven-review`.
