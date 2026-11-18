# Spec Delta

## ADDED Requirements

### Requirement: Record engine type fields
The oscillator panel SHALL label kinds 11, 13, 15, 17, 19 and 21 "Phrase voice", "Additive pad", "Sine chirp",
"Partial stack", "Sine mix" and "Noise burst". It SHALL show
coarse, fine, octave, ratio, gain, mix and pan, shape fields "key follow" and "time follow", and a read-only summary of the slot's record (kind,
frames, reference rate, step count), or why it does not load (missing, another kind, another version). Changing a slot to one of these types SHALL write no defaults.

#### Scenario: Converted Theta
- **WHEN** the converted Theta is opened and a phrase track's device is shown
- **THEN** slot 1 reads "Phrase voice" with its record summary, and no tracking, fixed-Hz, PM-out, feedback or shape
  knobs
