// tools/elevated-parity/carve.py on synthetic dumps (change add-tbc-4k-songs 1.1): a song carved at a build's addresses,
// and a tree that does not walk (named, exit 1, nothing written). No intro bytes here.
import { expect, test } from "bun:test";
import { existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const CARVE = join(import.meta.dir, "carve.py");
const BASE = 0x410000;
// Sincere's addresses (carve.py BUILDS)
const S = { tree: 0x421638, seq: 0x421b98, pat: 0x421f40, step: 5410, rows: 116, stepAt: 0x42026c, rows16At: 0x420255 };

/** A dump with one synth (`tree` bytes after it), one pattern of `notes`, the build's constants in place. */
function dump(after: number[], notes: number[]): Uint8Array {
  const d = new Uint8Array(S.pat + 16 - BASE);
  const v = new DataView(d.buffer);
  v.setUint32(S.stepAt - BASE, S.step, true);
  v.setUint32(S.rows16At - BASE, S.rows * 16, true);
  d.set([...new Array(72).fill(0), ...after], S.tree - BASE);
  d.set(notes, S.pat - BASE);
  return d;
}

function carve(d: Uint8Array) {
  const dir = mkdtempSync(join(tmpdir(), "carve-"));
  writeFileSync(join(dir, "dump.bin"), d);
  const p = Bun.spawnSync(["python3", CARVE, "sincere", join(dir, "dump.bin"), dir], { stdout: "pipe", stderr: "pipe" });
  return { dir, code: p.exitCode, err: p.stderr.toString() };
}

test("a song is carved at the build's addresses", () => {
  const r = carve(dump([0xff], [60, 0, 0, 0x7f]));
  expect(r.code).toBe(0);
  const asm = readFileSync(join(r.dir, "music.asm"), "utf8");
  expect(asm).toContain("_tempo_data:\n\tdd 5410\n\tdb 116");
  expect(asm).toContain("_pattern_data:\n\tdb 60, 0, 0, 127, 0");
  expect(readFileSync(join(r.dir, "music.h"), "utf8")).toContain("NUM_ROWS equ 116;");
});

test("a tree that does not walk is named and nothing is written", () => {
  const r = carve(dump([4, 0, 0, 0, 0, 0, 0, 0, 0, 0xff], [60])); // a mixer with one track
  expect(r.code).toBe(1);
  expect(r.err).toContain("carve sincere: stack underflow");
  expect(existsSync(join(r.dir, "music.asm"))).toBe(false);
});

test("a constant the code does not hold is named", () => {
  const d = dump([0xff], [60]);
  new DataView(d.buffer).setUint32(S.stepAt - BASE, 4010, true);
  const r = carve(d);
  expect(r.code).toBe(1);
  expect(r.err).toContain("carve sincere: the step is not where the build's synth reads it");
});
