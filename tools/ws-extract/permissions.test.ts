import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

// make-demos.py PERMITTED: WaveSabre songs whose music author gave permission carry that sentence, not the licence note.
const DIR = fileURLToPath(new URL("../../project/music/released/", import.meta.url));
const desc = (slug: string): string => JSON.parse(readFileSync(DIR + slug + ".song.json", "utf8")).meta.description;

test("songs of authors who gave permission state it instead of the licence note", () => {
  const cases: [string, string][] = [
    ["hydra", "Teo gave permission (2026-11-09)"],
    ["electromagination", "Filippp gave permission (2026-11-10)"],
    ["4o4-instance", "MaV gave permission (2026-11-10)"],
    ["hold-da-bass-up", "MaV gave permission (2026-11-10)"],
  ];
  for (const [slug, sentence] of cases) {
    expect(desc(slug), slug).toContain(sentence);
    expect(desc(slug), slug).not.toContain("while its authors are asked for permission");
  }
});
