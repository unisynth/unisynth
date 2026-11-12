# Plain-XM parity (1998 softsynth intros)

Generated 2026-11-12 by `bun tools/unisynth-parity/plain-xm.ts`. Reference: `openmpt123` (44.1 kHz) of each intro's XM with every generated sample as the build its generator map was extracted from generated it (`tools/xm-gen`); ours: `synth-convert xm <xm> <map> --keep-layers --split-pitches --exact-chain` → `unisynth` (`--profile fast`). Loudness within 1 dB, octave bands within 3 dB, onset alignment. "Received XM" compares the XM as received with the reference, for reading. Audio stays in `$ZENEKK_DIR/xm-gen/parity`.

| Intro | Status | Ours vs reference | Received XM vs reference | Note |
|---|---|---|---|---|
| fudge-asc | pass | -0.18 dB, bands ≤ 0.62 dB, within tolerance | -0.00 dB, bands ≤ 0.00 dB, within tolerance |  |
| quad-theta | pass | -0.03 dB, bands ≤ 0.85 dB, within tolerance | -0.05 dB, bands ≤ 2.05 dB, within tolerance |  |
| quad-pure | pass | 0.12 dB, bands ≤ 0.84 dB, within tolerance | 0.00 dB, bands ≤ 0.00 dB, within tolerance |  |
