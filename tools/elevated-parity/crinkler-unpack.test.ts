// crinkler-unpack.py's detransform (change add-tbc-4k-songs): Crinkler's call-transform stub, run on a synthetic image.
// No intro bytes here.
import { expect, test } from "bun:test";
import { join } from "node:path";

const PY = `
import importlib.util, sys
spec = importlib.util.spec_from_file_location("cu", ${JSON.stringify(join(import.meta.dir, "crinkler-unpack.py"))})
cu = importlib.util.module_from_spec(spec); spec.loader.exec_module(cu)
base, entry = 0x410000, 0x420000
img = bytearray(0x10200)
stub = bytes.fromhex("89d729c9b102b0e8ae75fb8b07983b0775f429f898abe2ee")  # n = 2
img[0x10000:0x10000 + len(stub)] = stub
def call(at, v): img[at - base] = 0xE8; img[at - base + 1:at - base + 5] = v.to_bytes(4, "little")
call(0x420100, 0x12345678)  # does not fit 16 bits: left alone, not counted
call(0x420110, 0x0306)      # transformed: low 16 bits of target - 4
call(0x420120, 0x0306)
out = cu.detransform(bytes(img), base, entry, entry)
rel = lambda at: int.from_bytes(out[at - base + 1:at - base + 5], "little", signed=True)
print(hex(rel(0x420100) & 0xFFFFFFFF), hex(0x420115 + rel(0x420110)), hex(0x420125 + rel(0x420120)))
print(cu.detransform(bytes(img[:0x10000]) + bytes(0x200), base, entry, entry) == bytes(img[:0x10000]) + bytes(0x200))
`;

test("transformed calls point at their targets again; other E8 bytes and stubless images stay", () => {
  const p = Bun.spawnSync(["python3", "-c", PY], { stdout: "pipe", stderr: "pipe" });
  expect(p.stderr.toString()).toBe("");
  // both calls reach 0x42030a (low 16 bits 0x0306 + 4), wherever they sit
  expect(p.stdout.toString().trim().split("\n")).toEqual(["0x12345678 0x42030a 0x42030a", "True"]);
});
