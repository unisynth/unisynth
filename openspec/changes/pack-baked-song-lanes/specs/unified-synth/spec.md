# Spec Delta

## MODIFIED Requirements

### Requirement: A song can be compiled into the build as Rust
`synth-convert rust` SHALL write a unified song as Rust source that a compo build embeds instead of the blob. It SHALL
load the song with the player on the host first and refuse a song the player would refuse. The source SHALL fail to
compile in a build that lacks a module the song needs. The device and track sections SHALL keep the blob's bytes
unchanged. The lane section SHALL be either the blob's bytes or the packed lane layout (`synth-mix`, "Packed lanes"):
`--lanes plain` keeps the bytes, `--lanes packed` packs them, and `--lanes auto` (the default) packs only when the
estimated packed size saving exceeds the decoder's measured cost. A build of a generated song MAY leave out load-time
validation (`us-trusted`); it SHALL render bit for bit what the blob renders.

#### Scenario: Same output as the blob
- **WHEN** a reference song is rendered from its blob with every module and from its generated Rust with exactly its features and `us-trusted`
- **THEN** the f32 output from frame 0 and the i16 output after seeks are identical, for sub-block sizes 100 and 77

#### Scenario: Same output with packed lanes
- **WHEN** a reference song is generated with `--lanes packed` and rendered as in "Same output as the blob"
- **THEN** the outputs are identical to the blob's

#### Scenario: Missing module does not compile
- **WHEN** the generated Rust of a song that needs `us-voice-lfo` is built without that feature
- **THEN** compilation fails on the generated module assert

#### Scenario: Packed lanes need the decoder
- **WHEN** a song generated with packed lanes is built without `synth-core/packed-lanes`
- **THEN** compilation fails, naming the feature

#### Scenario: Auto keeps a sparse song plain
- **WHEN** `synth-convert rust` runs with `--lanes auto` on a song whose packed lanes would save less than the decoder costs (Global Groove, 63 events)
- **THEN** the generated song keeps the blob's lane bytes and needs no `packed-lanes` feature

#### Scenario: Auto packs an event-heavy song
- **WHEN** `synth-convert rust` runs with `--lanes auto` on turtles
- **THEN** the lanes are packed, and the compo probe packs at least 1 024 B smaller with squishy 0.1.3 than with `--lanes plain`, decoder included
