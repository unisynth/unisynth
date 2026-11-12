// pitch.ts (change add-tbc-4k-songs 7.3): the log-frequency LTAS shift between two renders.
import { expect, test } from "bun:test";
import type { Audio } from "../synth-parity/metrics.ts";
import { PITCH_MIN_CONTRAST, pitchDetail, pitchShift, PITCH_TOL } from "./pitch.ts";

/** Two seconds of a few harmonic notes (sawtooth-like partials), every frequency scaled by `ratio`. */
function tones(ratio: number, rate = 44100): Audio {
  const n = 2 * rate, x = new Float32Array(n);
  for (const f0 of [110, 146.83, 196, 261.63])
    for (let h = 1; h <= 6; h++) for (let i = 0; i < n; i++) x[i] += Math.sin((2 * Math.PI * f0 * h * ratio * i) / rate) / (h * 8);
  return { rate, ch: [x, x] };
}

test("a render a semitone sharp reads +1, the same render 0", () => {
  const ref = tones(1);
  expect(pitchShift(tones(2 ** (1 / 12)), ref)).toBeCloseTo(1, 1);
  expect(pitchShift(tones(2 ** (-0.5 / 12)), ref)).toBeCloseTo(-0.5, 1);
  expect(Math.abs(pitchShift(ref, ref))).toBeLessThanOrEqual(PITCH_TOL);
  expect(pitchDetail(tones(2 ** (1 / 12)), ref).contrast).toBeGreaterThan(PITCH_MIN_CONTRAST);
});

test("shaped noise has no pitch to judge: low contrast", () => {
  // two takes of low-passed noise (a smooth spectrum, as a noise or hat solo): every shift correlates about as well
  const noise = (seed: number): Audio => {
    let s = seed, y = 0;
    const x = new Float32Array(20 * 44100).map(() => (y += 0.05 * (((s = (s * 16807) % 2147483647) / 2147483647) * 2 - 1 - y)));
    return { rate: 44100, ch: [x, x] };
  };
  expect(pitchDetail(noise(7), noise(11)).contrast).toBeLessThan(PITCH_MIN_CONTRAST);
});
