import { test } from "node:test";
import assert from "node:assert/strict";
import { sortFiles } from "../src/files.ts";

const files = (...names) => names.map((name) => ({ name }));

test("a single raw data file", () => {
  assert.deepEqual(sortFiles(files("kit.zip")), { dna: { name: "kit.zip" } });
});

test("raw data with a CRAM set in any order, with or without .crai", () => {
  const sorted = sortFiles(files("ref.fa.fai", "kit.CSV", "s.cram.crai", "ref.fa", "s.cram"));
  assert.equal(sorted.dna.name, "kit.CSV");
  assert.deepEqual(sorted.cram.map((f) => f.name), ["s.cram", "ref.fa", "ref.fa.fai", "s.cram.crai"]);
  assert.deepEqual(
    sortFiles(files("s.cram", "ref.fasta", "ref.fasta.fai")).cram.map((f) => f.name),
    ["s.cram", "ref.fasta", "ref.fasta.fai"],
  );
});

test("names what is missing or ambiguous", () => {
  assert.deepEqual(sortFiles(files("s.cram", "ref.fa")), { problem: "cram-incomplete", names: [".fai"] });
  assert.equal(sortFiles(files("a.txt", "b.txt")).problem, "several-dna");
  assert.equal(sortFiles(files("a.cram", "b.cram", "r.fa", "r.fa.fai")).problem, "cram-duplicate");
  assert.deepEqual(sortFiles(files("a.txt", "photo.jpg")), { problem: "unknown", names: ["photo.jpg"] });
  assert.equal(sortFiles(files("s.cram", "ref.fa.gz", "ref.fa.gz.fai")).problem, "fasta-compressed");
  assert.equal(sortFiles([]).problem, "nothing");
});
