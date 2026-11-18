import { expect, test } from "bun:test";
import { readFileSync, readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";

// composers.json: composer credits found in public demoscene databases for V2 songs whose source names nobody (or only
// the group). make-demos.py applies them; these tests keep the table and the committed songs in step.
const DIR = fileURLToPath(new URL("../../project/music/released/v2/", import.meta.url));
const table: { key: string; slug: string; author: string; credit: string }[] = JSON.parse(readFileSync(new URL("./composers.json", import.meta.url), "utf8"));
const meta = (slug: string) => JSON.parse(readFileSync(DIR + slug + ".song.json", "utf8")).meta;

test("every credited song carries its composer, the credit sentence and the copyright", () => {
  expect(table.length).toBeGreaterThan(0);
  for (const c of table) {
    const m = meta(c.slug);
    expect(m.author, c.slug).toBe(c.author);
    expect(m.description, c.slug).toContain(c.credit);
    expect(m.description, c.slug).not.toContain("The source does not name the author.");
    expect(m.copyright, c.slug).toBe("© " + c.author);
  }
});

test("a credit always cites where it was found", () => {
  for (const c of table) expect(c.credit, c.slug).toMatch(/^Music credited to .+ (on|in|by) .+\.$/);
});

test("songs without a credit say so", () => {
  const credited = new Set(table.map((c) => c.slug));
  for (const f of readdirSync(DIR)) {
    const m = JSON.parse(readFileSync(DIR + f, "utf8")).meta;
    if (m.author === "not named") {
      expect(credited.has(f.replace(".song.json", "")), f).toBe(false);
      expect(m.description, f).toContain("The source does not name the author.");
    }
  }
});

test("Agoston (Teo and Vincenzo's joint alias) and Last Minute Tours (Teo's alias) are published with permission; every other song states its permission or the licence note", () => {
  for (const slug of ["agoston-female", "agoston-ag04-les-ters"]) {
    const m = meta(slug);
    expect(m.author, slug).toBe("Agoston");
    expect(m.description, slug).toContain("Agoston is the joint alias of Teo and Vincenzo");
    expect(m.description, slug).toContain("gave permission");
    expect(m.description, slug).not.toContain("while its authors are asked for permission");
  }
  const lmt = meta("last-minute-tours-good-bye-breakpoint");
  expect(lmt.author).toBe("Last Minute Tours");
  expect(lmt.description).toContain("Last Minute Tours is Teo's alias");
  expect(lmt.description).not.toContain("while its authors are asked for permission");
  for (const slug of ["izard-antiphore", "izard-dahlia"]) {
    expect(meta(slug).description, slug).toContain("Izard gave permission (2026-11-10)");
  }
  for (const slug of ["505-banjo-man", "505-geekcamp", "505-metro", "505-no-exit", "505-that-way"]) {
    expect(meta(slug).description, slug).toContain("505 (Nils Feske) gave permission (2026-11-16)");
    expect(meta(slug).description, slug).toContain("non-commercial");
  }
  for (const f of readdirSync(DIR)) {
    const d: string = JSON.parse(readFileSync(DIR + f, "utf8")).meta.description;
    expect(/gave permission \(\d{4}-\d\d-\d\d\)/.test(d) !== d.includes("while its authors are asked for permission"), f).toBe(true);
  }
});
