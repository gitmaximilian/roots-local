import { test } from "node:test";
import assert from "node:assert/strict";
import { hasCram, missing, sortFiles } from "../src/files.ts";

const files = (...names) => names.map((name) => ({ name }));
const names = (set) => Object.fromEntries(Object.entries(set).map(([role, f]) => [role, f.name]));

test("sorts raw data and CRAM parts by name in any order", () => {
  const { files: set, problem } = sortFiles(files("ref.fa.fai", "kit.CSV", "s.cram.crai", "ref.fa", "s.cram"));
  assert.equal(problem, undefined);
  assert.deepEqual(names(set), { fai: "ref.fa.fai", dna: "kit.CSV", crai: "s.cram.crai", fasta: "ref.fa", cram: "s.cram" });
  assert.equal(hasCram(sortFiles(files("kit.zip")).files), false);
});

test("a CRAM alone still needs the raw data and the FASTA; .fai and .crai are optional", () => {
  const { files: set } = sortFiles(files("s.cram"));
  assert.ok(hasCram(set));
  assert.deepEqual(missing(set, false), ["dna", "fasta"]);
  assert.deepEqual(missing(set, true), ["fasta"]);
  assert.deepEqual(missing(sortFiles(files("s.cram", "ref.fasta")).files, true), []);
});

test("names ambiguous or unknown files", () => {
  assert.equal(sortFiles(files("a.txt", "b.txt")).problem, "several");
  assert.deepEqual(sortFiles(files("a.cram", "b.cram")), { files: {}, problem: "several", names: ["a.cram", "b.cram"] });
  assert.deepEqual(sortFiles(files("a.txt", "photo.jpg")), { files: {}, problem: "unknown", names: ["photo.jpg"] });
  assert.equal(sortFiles(files("s.cram", "ref.fa.gz")).problem, "fasta-compressed");
});
