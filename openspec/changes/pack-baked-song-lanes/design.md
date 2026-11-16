# Design

## Context (measured, 2026-11, spikes `spike/const-fold` and `spike/mixer-attr`)

Compo probe (`research/us-size-probe`, baked, own feature list, LTO, opt-level z), split by PE section with xz -9e:

| song | `.text` xz | `.rdata` xz | `.rdata` items (raw) |
|---|---:|---:|---|
| turtles | 24 612 | 13 252 | lanes `S1` 91 780, devices `S0` 5 530, tracks `S2` 818, `PLAYER_DEFAULTS` 1 324 |
| Elysian | 29 436 | 25 076 | lanes 34 846, devices 25 438 (GSM samples), tracks 2 990 |
| Global Groove | 16 032 | 900 | |

Lane re-encodings, xz -9e of the lanes section alone (scripts in `research/us-size-probe/spike/` on branch
`spike/mixer-attr`):

| song | events | interleaved | varint, interleaved | column-wise | column-wise, ticks |
|---|---:|---:|---:|---:|---:|
| turtles | 16 672 | 10 708 | 10 320 | 6 564 | 5 308 (1/960 beat, nearest) |
| Elysian | 6 316 | 4 744 | 4 432 | 3 968 | no grid |
| Engage | 9 638 | 3 892 | 3 752 | 3 388 | no grid |
| Eladamri | 4 258 | 2 732 | 2 580 | 2 288 | no grid |
| no_remorse | 9 374 | 1 692 | 1 552 | 1 040 | no grid (gcd 512) |
| tf4testsong | 1 760 | 600 | 528 | 416 | no grid |
| Global Groove | 63 | 104 | 100 | 100 | 88 (1/12 beat, down) |

Squishy 0.1.3 on the compo exe with the lanes replaced in place by the column-wise stream (padded with zeros, no
decoder): turtles 29 184 → 27 648, ticks 27 136; Elysian 46 592 → 46 080. Squishy already models interleaved records
better than xz, so the gain is about a third of xz's. Splitting device chunks into index and f32 byte-plane streams packs
worse on every song (turtles 1 440 → 1 952 xz).

## Goals / Non-Goals

**Goals**
- Smaller compo builds for event-heavy songs: turtles at least −1 KB with squishy, decoder included.
- Bit-exact with the blob.
- No reference song grows.

**Non-Goals**
- Changing the blob, `Song::parse`, the DAW or the wasm hosts.
- Packing devices or tracks.
- Note-length or pattern encodings: possible follow-ups on the same layout.

## D1. Packed lanes exist only in generated songs

The blob stays the interchange format (DAW, site, converters, tests, goldens). Packing is a compile-time
representation, like `us-trusted`: `synth-convert rust` writes it, and `Song::from_packed(tempo, rate, length, devices,
lanes, tracks, grid)` (`#[doc(hidden)] const fn`, feature `packed-lanes`) takes it.

`Song` gains a lane-format field under the feature. `Song::parse` and `from_sections` set it to interleaved. In a compo
build the song is a `static`, so the compiler sees the format as a constant. A packed song therefore drops the
interleaved decoder, and a build without the feature has no packed code at all. The plain-build scenario checks that the
first claim holds; the size measurement checks the second.

Alternative rejected: one format for blob and build. That changes the DAW and site formats and every converter and
golden for a saving that matters only in compo builds.

## D2. Layout

```text
lanes section (packed):  count n (the section's count, as today)
  counts:  n × varint                      events per lane
  deltas:  Σ × varint                      lane 0's deltas, then lane 1's, …
  notes:   Σ × u8                          bit 7 = note-off, as today
  vels:    (note-ons) × u8
grid: const argument of from_packed:  None (samples) | Some { r: u16, nearest: bool }
```

Varints are unsigned LEB128. Deltas are never negative: `Song::parse` refuses negative event deltas, and
`synth-convert rust` loads the song through the player first. The streams have no per-lane offsets.
`Song::lane(i)` finds lane `i` by walking the counts and skipping varints and note-ons of the earlier lanes. That is
O(events) once per track at load (`BlobSource::new`); at 16 672 events it costs microseconds.

The grid goes in the constructor, not the bytes. It is a song-wide constant and costs nothing in the section.

## D3. Grid detection and exact positions

`synth-convert rust` tries R ∈ {1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 256, 384, 480, 960}
(ticks per beat), and for each R the rounding modes down and nearest. It takes the first (R, mode) that reproduces every
event's absolute sample position exactly. Positions are computed in 64-bit integers:
- down: `pos(k) = k·N / D`
- nearest: `pos(k) = (2k·N + D) / (2D)`
- with `N = rate·60` and `D = tempo·R`.

The decoder keeps the previous tick and the previous sample position, and returns `pos(k) − prev` as the sample delta.
The checks are the grid scenario plus the bake check.

Verified in the spike, integer form: turtles (tempo 230) is exact at R = 960 nearest; Global Groove at R = 12 down. The
WaveSabre reference songs and no_remorse fit no grid and use samples.

## D4. `--lanes auto`

The packed decoder has a fixed code cost C, measured once (task 2.4) and recorded as a constant in `synth-convert`.
`auto` packs when `xz(plain lanes) − xz(packed lanes) > C`. xz is the host-side estimate the generator can compute (the
`xz2` crate, or an LZMA implementation already in the tree if there is one; task 3.1 checks). Squishy gains run at about
a third of xz's, so the threshold uses `3·C`. The factor is recorded with the measurement, and the gate in task 4.2 checks
the actual squishy result.

## D5. `LaneEvents` stays a `Copy` cursor

`TrackSrc` copies the lane cursor to reset on seek (`self.events = self.lane`). The packed cursor holds:
- three `Rd` positions (deltas, notes, velocities);
- the events left;
- the previous tick and sample, for the grid.

All of it is `Copy`, so seek and reset need no change. With the feature on, `LaneEvents` is an enum of the two cursors.
In a compo build the variant is constant per song (D1), so LLVM should fold the match. The size gate verifies that.

## Risks / Trade-offs

- **The fold in D1 may not happen.** LLVM may not see the static's format through `Player::new`, and then both decoders
  are linked. Mitigation: measure in task 2.4. If they are, make the format a type parameter of `Song`/`LaneEvents`
  (the decoder chosen at compile time) instead of an enum. Decide this with `doubt-driven-review` before it lands.
- **Squishy gains are smaller than xz's.** The −1 KB gate is on squishy and decoder-inclusive; if it fails, the change
  stops after measuring (task 4.2) and is recorded as measured out.
- **A second layout in `synth-core`** that every compo build depends on. It is covered by the bake check and by a
  round-trip unit test over every reference song.
