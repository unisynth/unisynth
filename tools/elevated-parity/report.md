# Elevated parity (change add-elevated-import)

Generated 2026-11-12 by `bun tools/elevated-parity/parity.ts`. Reference: the original synth.asm + music.asm (`build-ref.sh`); ours: `synth-convert elevated` → `unisynth` (`--profile fast`). Tolerances as tools/unisynth-parity's song parity: loudness 1 dB, octave bands 3 dB (bands 24 dB under the loudest skipped), timing by onset-strength alignment (correlation ≥ 0.5); peak-picked onsets listed, not judged; renders cut to the shorter one. Songs and audio stay outside the repository (`research/elevated-synth.md`).

58 of 67 pass.

| render | result | loudness Δ dB | worst band Δ dB | alignment corr | pitch st (ref / capture) | capture | notes |
|---|---|---:|---:|---|---|---|---|
| atrium | PASS | 0.06 | 0.78 @ 1000 | 0.99 | 0.00 / 0.00 | PASS |  |
| atrium/solo0 | PASS | -0.00 | -0.46 @ 63 | 0.98 | 0.00 |  |  |
| atrium/solo1 | PASS | -0.00 | 0.02 @ 16000 | 0.98 | 0.00 |  |  |
| atrium/solo2 | PASS | -0.28 | 3.78 @ 63 | 1.00 | no pitch |  |  |
| atrium/solo3 | PASS | 0.00 | 0.01 @ 1000 | 0.99 | 0.00 |  |  |
| atrium/solo4 | PASS | -0.00 | 0.26 @ 63 | 0.94 | 0.00 |  |  |
| atrium/solo5 | PASS | -0.00 | -0.03 @ 63 | 1.00 | 0.00 |  |  |
| atrium/solo6 | PASS | 1.00 | 1.45 @ 1000 | 0.98 | 0.00 |  |  |
| atrium/solo7 | PASS | -0.00 | 1.01 @ 16000 | 1.00 | no pitch |  |  |
| elevated | PASS | -0.01 | -0.04 @ 16000 | 0.94 | 0.00 / 0.00 | PASS |  |
| elevated/solo0 | PASS | -0.21 | 1.18 @ 63 | 1.00 | no pitch |  |  |
| elevated/solo1 | PASS | 0.02 | 3.10 @ 63 | 0.93 | no pitch |  |  |
| elevated/solo2 | PASS | -0.00 | -0.01 @ 63 | 0.99 | 0.00 |  |  |
| elevated/solo3 | PASS | -0.00 | -0.05 @ 63 | 0.98 | 0.00 |  |  |
| elevated/solo4 | PASS | -0.01 | -1.17 @ 8000 | 1.00 | no pitch |  |  |
| elevated/solo5 | PASS | -0.00 | -0.00 @ 1000 | 0.99 | 0.00 |  |  |
| elevated/solo6 | FAIL | 0.00 | 0.01 @ 125 | 0.39 | 0.00 |  |  |
| elevated/solo7 | PASS | -0.00 | 0.01 @ 8000 | 0.72 | 0.00 |  |  |
| elevated/solo8 | PASS | 0.00 | 0.01 @ 125 | 0.74 | 0.00 |  |  |
| elevated/solo9 | PASS | 0.02 | -0.84 @ 63 | 0.58 | no pitch |  |  |
| elevated/solo10 | PASS | 0.00 | -0.00 @ 8000 | 0.78 | 0.00 |  |  |
| elevated/solo11 | PASS | -0.00 | -0.00 @ 4000 | 0.85 | 0.00 |  |  |
| receptor | PASS | 0.03 | -0.23 @ 16000 | 0.99 | no pitch | PASS | 1 converter warning(s) |
| receptor/solo0 | PASS | -0.52 | 3.47 @ 63 | 0.99 | no pitch |  | 1 converter warning(s) |
| receptor/solo1 | PASS | 0.26 | 5.13 @ 125 | 0.99 | no pitch |  | 1 converter warning(s) |
| receptor/solo2 | PASS | 0.04 | 0.76 @ 63 | 1.00 | no pitch |  | 1 converter warning(s) |
| receptor/solo3 | PASS | 0.04 | -0.31 @ 1000 | 1.00 | 0.00 |  | 1 converter warning(s) |
| receptor/solo4 | PASS | 0.01 | 0.06 @ 63 | 0.98 | 0.00 |  | 1 converter warning(s) |
| receptor/solo5 | PASS | -0.00 | -0.08 @ 1000 | 0.97 | 0.00 |  | 1 converter warning(s) |
| receptor/solo6 | FAIL | -0.01 | -0.31 @ 2000 | 0.41 | 0.00 |  | 1 converter warning(s) |
| receptor/solo7 | FAIL | 0.10 | 0.14 @ 125 | 0.58 | 0.06 |  | 1 converter warning(s) |
| receptor/solo8 | PASS | -0.00 | -0.11 @ 8000 | 0.58 | 0.00 |  | 1 converter warning(s) |
| receptor/solo9 | PASS | -0.01 | -0.21 @ 16000 | 0.81 | 0.00 |  | 1 converter warning(s) |
| receptor/solo10 | PASS | 0.00 | -0.10 @ 16000 | 0.83 | 0.00 |  | 1 converter warning(s) |
| receptor/solo11 | PASS | 0.00 | 0.66 @ 16000 | 1.00 | no pitch |  | 1 converter warning(s) |
| receptor/solo12 | PASS | 0.17 | 0.47 @ 8000 | 1.00 | 0.00 |  | 1 converter warning(s) |
| receptor/solo13 | PASS | 0.04 | 0.22 @ 4000 | 1.00 | 0.00 |  | 1 converter warning(s) |
| receptor/solo14 | PASS | 0.03 | 0.12 @ 125 | 0.94 | 0.00 |  | 1 converter warning(s) |
| receptor/solo15 | PASS | -0.00 | -0.72 @ 2000 | 0.82 | no pitch |  | 1 converter warning(s) |
| sincere | PASS | 0.08 | -0.35 @ 1000 | 0.74 | 0.00 / 0.00 | PASS | 4 converter warning(s) |
| sincere/solo0 | FAIL | -0.91 | -6.65 @ 125 | 0.41 | 0.00 |  | 4 converter warning(s) |
| sincere/solo1 | FAIL | 0.52 | 2.91 @ 63 | 0.30 | 0.00 |  | 4 converter warning(s) |
| sincere/solo2 | PASS | -0.00 | -0.67 @ 63 | 0.97 | 0.00 |  | 4 converter warning(s) |
| sincere/solo3 | PASS | 0.26 | 0.58 @ 63 | 0.89 | no pitch |  | 4 converter warning(s) |
| sincere/solo4 | FAIL | 0.15 | 0.37 @ 250 | 0.46 | no pitch |  | 4 converter warning(s) |
| sincere/solo5 | PASS | 0.01 | -0.07 @ 8000 | 0.85 | 0.00 |  | 4 converter warning(s) |
| sincere/solo6 | PASS | 0.01 | -0.07 @ 8000 | 0.77 | 0.00 |  | 4 converter warning(s) |
| sincere/solo7 | PASS | 0.00 | 0.09 @ 63 | 1.00 | 0.00 |  | 4 converter warning(s) |
| haumea | FAIL | -0.03 | 0.29 @ 8000 | 0.96 | 0.00 / 0.00 | FAIL | 2 converter warning(s) |
| haumea/solo0 | PASS | -0.06 | 0.44 @ 8000 | 0.81 | 0.00 |  | 2 converter warning(s) |
| haumea/solo1 | PASS | 0.02 | 0.12 @ 8000 | 0.99 | 0.00 |  | 2 converter warning(s) |
| haumea/solo2 | FAIL | 0.00 | 0.54 @ 63 | 0.50 | 0.00 |  | 2 converter warning(s) |
| haumea/solo3 | PASS | 0.11 | 0.06 @ 63 | 0.55 | 0.01 |  | 2 converter warning(s) |
| haumea/solo4 | FAIL | 0.17 | 1.80 @ 63 | 0.41 | 0.00 |  | 2 converter warning(s) |
| haumea/solo5 | PASS | 0.05 | 0.57 @ 4000 | 0.70 | no pitch |  | 2 converter warning(s) |
| haumea/solo6 | PASS | 0.00 | 0.64 @ 16000 | 1.00 | no pitch |  | 2 converter warning(s) |
| haumea/solo7 | PASS | -0.04 | 0.49 @ 16000 | 0.97 | no pitch |  | 2 converter warning(s) |
| haumea/solo8 | PASS | -0.01 | -0.35 @ 4000 | 1.00 | no pitch |  | 2 converter warning(s) |
| haumea/solo9 | PASS | 0.03 | 0.97 @ 63 | 0.98 | 0.00 |  | 2 converter warning(s) |
| nucleophile | PASS | 0.00 | 0.08 @ 1000 | 0.97 | 0.00 / 0.00 | PASS |  |
| nucleophile/solo0 | PASS | 0.06 | 0.40 @ 1000 | 1.00 | 0.00 |  |  |
| nucleophile/solo1 | PASS | -0.00 | 0.22 @ 2000 | 1.00 | no pitch |  |  |
| nucleophile/solo2 | PASS | -0.15 | 2.06 @ 63 | 1.00 | no pitch |  |  |
| nucleophile/solo3 | PASS | -0.00 | -0.05 @ 16000 | 0.98 | 0.00 |  |  |
| nucleophile/solo4 | PASS | 0.03 | -2.36 @ 16000 | 0.90 | no pitch |  |  |
| nucleophile/solo5 | PASS | 0.01 | -0.11 @ 16000 | 0.95 | 0.00 |  |  |
| nucleophile/solo6 | PASS | 0.01 | -0.05 @ 16000 | 0.89 | 0.00 |  |  |
