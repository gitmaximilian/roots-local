// Sorts the files of one selection or drop into the DNA raw data file and a
// CRAM set. Nothing is read here: only the names decide.

export const OPEN_ACCEPT =
  ".csv,.tsv,.txt,.zip,.cram,.crai,.fa,.fasta,.fna,.fai";
export const CRAM_ACCEPT = ".cram,.crai,.fa,.fasta,.fna,.fai";

export type Problem =
  | "several-dna"
  | "unknown"
  | "cram-incomplete"
  | "cram-duplicate"
  | "fasta-compressed"
  | "nothing";

export interface Sorted<F> {
  dna?: F;
  /** CRAM, FASTA, .fai and, when given, the .crai index, in this order. */
  cram?: F[];
  problem?: Problem;
  /** The names a problem refers to. */
  names?: string[];
}

const DNA = /\.(csv|tsv|txt|zip)$/i;
const parts = {
  cram: /\.cram$/i,
  fasta: /\.(fa|fasta|fna)$/i,
  fai: /\.fai$/i,
  crai: /\.crai$/i,
};

export function sortFiles<F extends { name: string }>(files: F[]): Sorted<F> {
  if (files.length === 0) return { problem: "nothing" };
  const compressed = files.filter((f) => /\.(fa|fasta|fna)\.(gz|bgz)$/i.test(f.name));
  if (compressed.length) {
    return { problem: "fasta-compressed", names: compressed.map((f) => f.name) };
  }
  const unknown = files.filter(
    (f) => !DNA.test(f.name) && !Object.values(parts).some((p) => p.test(f.name)),
  );
  if (unknown.length) return { problem: "unknown", names: unknown.map((f) => f.name) };
  const dna = files.filter((f) => DNA.test(f.name));
  if (dna.length > 1) return { problem: "several-dna", names: dna.map((f) => f.name) };
  const found = Object.fromEntries(
    Object.entries(parts).map(([key, pattern]) => [key, files.filter((f) => pattern.test(f.name))]),
  ) as Record<keyof typeof parts, F[]>;
  const duplicate = Object.values(found).find((list) => list.length > 1);
  if (duplicate) return { problem: "cram-duplicate", names: duplicate.map((f) => f.name) };
  const sorted: Sorted<F> = { dna: dna[0] };
  if (Object.values(found).some((list) => list.length)) {
    const missing = (["cram", "fasta", "fai"] as const).filter((key) => !found[key].length);
    if (missing.length) {
      return { problem: "cram-incomplete", names: missing.map((key) => `.${key}`) };
    }
    sorted.cram = [found.cram[0], found.fasta[0], found.fai[0], ...found.crai];
  }
  return sorted;
}
