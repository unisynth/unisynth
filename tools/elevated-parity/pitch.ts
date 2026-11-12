// Pitch check for the Elevated parity (change add-tbc-4k-songs 7.3): the shift, in semitones, that best aligns our
// render's long-term spectrum with the reference's on a log-frequency grid (1/100 semitone, 40 Hz – 4 kHz). Octave bands
// and onset alignment barely see a uniform semitone shift (every Mentor-synth conversion played a semitone sharp
// before this check); this sees it. A mix dominated by noise or drums can read 0 while its tonal parts are shifted:
// judge tonal solos too.
import { type Audio, fft, mono } from "../synth-parity/metrics.ts";

/** Largest |shift| that passes, semitones. */
export const PITCH_TOL = 0.05;
/** Least contrast a render needs for its shift to be judged: noise and drum solos read 0.001–0.012, tonal ones
 * 0.14–0.62 (Atrium, Elevated, Receptor, Sincere, 2026-11-12). */
export const PITCH_MIN_CONTRAST = 0.05;
const N = 65536, LO = 40, HI = 4000, CENTS = 100, MAX = 200; // ±2 semitones searched

/** Log power spectrum averaged over (at most) the first 120 s, resampled onto the log grid, mean removed. */
function logLtas(a: Audio): Float64Array {
  const x = mono(a), win = new Float64Array(N).map((_, i) => 0.5 - 0.5 * Math.cos((2 * Math.PI * i) / N));
  const acc = new Float64Array(N / 2 + 1), end = Math.min(x.length, 120 * a.rate);
  const re = new Float64Array(N), im = new Float64Array(N);
  for (let s = 0; s + N <= end; s += N / 2) {
    for (let i = 0; i < N; i++) [re[i], im[i]] = [x[s + i] * win[i], 0];
    fft(re, im);
    for (let k = 0; k <= N / 2; k++) acc[k] += re[k] * re[k] + im[k] * im[k];
  }
  const cells = Math.floor(12 * Math.log2(HI / LO) * CENTS);
  const g = new Float64Array(cells);
  for (let c = 0; c < cells; c++) {
    const k = (LO * 2 ** (c / (12 * CENTS)) * N) / a.rate, k0 = Math.floor(k), t = k - k0;
    g[c] = Math.log(acc[k0] * (1 - t) + acc[k0 + 1] * t + 1e-12);
  }
  const m = g.reduce((s, v) => s + v, 0) / cells;
  return g.map((v) => v - m);
}

/** The best shift (semitones, positive: `ours` sharp) and its contrast: the normalised correlation at that shift less
 * the median over every shift tried (±2 semitones). A render without pitch (noise, drums) has a smooth spectrum that
 * correlates about as well at every shift: a low contrast. */
export function pitchDetail(ours: Audio, ref: Audio): { shift: number; contrast: number } {
  const A = logLtas(ours), B = logLtas(ref);
  const cs: number[] = [];
  let best = 0, bestC = -Infinity;
  for (let s = -MAX; s <= MAX; s++) {
    let d = 0, na = 0, nb = 0;
    for (let i = Math.max(0, s); i < A.length + Math.min(0, s); i++) {
      d += A[i] * B[i - s];
      na += A[i] * A[i];
      nb += B[i - s] * B[i - s];
    }
    const c = d / Math.sqrt(na * nb || 1);
    cs.push(c);
    if (c > bestC) [best, bestC] = [s, c];
  }
  cs.sort((x, y) => x - y);
  return { shift: best / CENTS, contrast: bestC - cs[cs.length >> 1] };
}

/** Semitones by which `ours` sits above `ref` (positive: sharp). */
export const pitchShift = (ours: Audio, ref: Audio) => pitchDetail(ours, ref).shift;
