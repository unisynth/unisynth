# Spec Delta

## ADDED Requirements

### Requirement: Packed lanes
With feature `packed-lanes`, the const constructor for generated songs SHALL accept a packed lane section: per lane its
event count, then all deltas (unsigned LEB128), all note bytes, all note-on velocities, each stream in lane order. The
decoder SHALL yield the interleaved lane's `(delta, event)` sequence. Without the feature the build SHALL NOT contain
the packed decoder; `Song::parse` and the blob are unchanged.

#### Scenario: Same events as the interleaved lane
- **WHEN** the lanes of a song are packed and decoded
- **THEN** every lane yields exactly the deltas, notes and velocities of the interleaved lane

#### Scenario: Plain build unchanged
- **WHEN** a song is built without `packed-lanes`
- **THEN** the build holds no packed decoder, and its size and output equal those before this change

### Requirement: Packed lane deltas on a tempo grid
A packed song SHALL state its delta unit: samples, or ticks of `rate·60 / (tempo·R)` samples with rounding down or to
nearest. Tick `k` SHALL map to sample `k·N / D` (down) or `(2k·N + D) / (2D)` (nearest), with `N = rate·60`,
`D = tempo·R`, in 64-bit integer division.

#### Scenario: Grid in integer arithmetic
- **WHEN** turtles (tempo 230, rate 44 100) is packed on the 1/960-beat grid, rounding to nearest
- **THEN** every decoded event position equals the original sample position

#### Scenario: Grid rounding down
- **WHEN** Global Groove (tempo 120) is packed on the 1/12-beat grid, rounding down
- **THEN** every decoded event position equals the original sample position
