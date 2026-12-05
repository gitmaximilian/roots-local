// Sorts the files of one selection or drop by name into the raw data file and
// the parts of a CRAM set. Parts can arrive in several selections, for files
// in different folders. Nothing is read here: only the names decide.

export const OPEN_ACCEPT =
  ".csv,.tsv,.txt,.zip,.cram,.crai,.fa,.fasta,.fna,.fai";

export type Role = "dna" | "cram" | "fasta" | "fai" | "crai";
export type FileSet<F> = Partial<Record<Role, F>>;

export type Problem = "several" | "unknown" | "fasta-compressed";

export interface Sorted<F> {
  files: FileSet<F>;
  problem?: Problem;
  /** The names a problem refers to. */
  names?: string[];
}

const patterns: [Role, RegExp][] = [
  ["dna", /\.(csv|tsv|txt|zip)$/i],
  ["cram", /\.cram$/i],
  ["fasta", /\.(fa|fasta|fna)$/i],
  ["fai", /\.fai$/i],
  ["crai", /\.crai$/i],
];

export function roleOf(name: string): Role | undefined {
  return patterns.find(([, pattern]) => pattern.test(name))?.[0];
}

export function sortFiles<F extends { name: string }>(list: F[]): Sorted<F> {
  const compressed = list.filter((f) => /\.(fa|fasta|fna)\.(gz|bgz)$/i.test(f.name));
  if (compressed.length) {
    return { files: {}, problem: "fasta-compressed", names: compressed.map((f) => f.name) };
  }
  const unknown = list.filter((f) => !roleOf(f.name));
  if (unknown.length) return { files: {}, problem: "unknown", names: unknown.map((f) => f.name) };
  const files: FileSet<F> = {};
  for (const file of list) {
    const role = roleOf(file.name)!;
    if (files[role]) {
      const names = list.filter((f) => roleOf(f.name) === role).map((f) => f.name);
      return { files: {}, problem: "several", names };
    }
    files[role] = file;
  }
  return { files };
}

export function hasCram<F>(files: FileSet<F>): boolean {
  return !!(files.cram || files.fasta || files.fai || files.crai);
}

/** The required parts still missing before coverage can be measured. */
export function missing<F>(files: FileSet<F>, profileOpen: boolean): Role[] {
  return (["dna", "cram", "fasta"] as const).filter(
    (role) => !files[role] && !(role === "dna" && profileOpen),
  );
}
