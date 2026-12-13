export type Confidence = "high" | "moderate" | "low";
export type Status = "personal" | "research" | "missing";
export type Section = { id: string; title: string; scope: string };
export type Chapter = {
  id: string;
  title: string;
  part: string;
  sections: Section[];
};
export type MarkerCheck = {
  id: string;
  gene: string;
  coordinate: string | null;
  call: string | null;
  status: string;
};
export type Finding = {
  id: string;
  section: string;
  title: string;
  summary: string;
  status: Status;
  message: string;
  conclusion: string | null;
  meaning?: string | null;
  /** The result as a short everyday sentence. */
  headline?: string | null;
  /** Share of people of European ancestry with the same result, 0 to 1. */
  share?: number | null;
  /** A recommendation for this result, when it calls for action. */
  tip?: string | null;
  area?: "medicines" | "prevention" | "nutrition" | "everyday";
  gene?: string;
  plain?: { about: string; action: string; background?: string; numbers?: string };
  confidence: Confidence | null;
  dosage: number | null;
  effect?: { marker: string; allele: string; clinical: boolean };
  clinical?: boolean;
  questions?: string[];
  evidence: string;
  population: string;
  limits: string;
  checks: MarkerCheck[];
  sources: [string, string][];
  cross: string[];
  method?: string;
  score?: {
    matched: number;
    total: number;
    percentile: number | null;
    z: number | null;
    disease: boolean;
    release: string;
    /** Compared with people of the same ancestry mix instead of the study population. */
    ancestry?: boolean;
  };
  study?: {
    reported_trait: string;
    accession: string;
    p_value: string;
    effect: string;
    effect_context: string;
  };
};
export type Report = {
  scores: {
    id: string;
    title: string;
    population: string;
    source: string;
    matched: number;
    total: number;
    raw: number | null;
  }[];
  catalog_version: string;
  gwas_total: number;
  example: boolean;
  chapters: Chapter[];
  findings: Finding[];
  summary: {
    format: string;
    source: string | null;
    assumed_build: boolean;
    build: string | null;
    rows: number;
    skipped: number;
    no_call: number;
    conflicts: number;
    duplicates: number;
    strand: string;
    chromosomes: [string, number][];
    sex_check: {
      x_called: number;
      x_heterozygous: number;
      y_called: number;
      pattern: "xx" | "xy" | null;
    };
  };
  external: {
    origins: { label: string; percent: number | null }[];
    matches: { name: string; cm: number; relationship: string | null }[];
    segments: {
      name: string;
      chromosome: string;
      start: number;
      end: number;
      cm: number;
    }[];
  };
  maternal_lineage: {
    tool_version: string;
    tree: string;
    covered_positions: number;
    candidates: { haplogroup: string; quality: number }[];
    warnings: number;
    errors: number;
  } | null;
  family: {
    compared: number;
    compatible: number;
    discordant: number;
    identical: number;
    kinship: number | null;
    kinship_markers: number;
  } | null;
  trio: {
    compared: number;
    phased_heterozygous: number;
    ambiguous: number;
    homozygous: number;
    inconsistent: number;
    assignments: {
      marker: string;
      chromosome: number;
      position: number;
      first: string;
      second: string;
    }[];
  } | null;
  clinical: {
    build: string;
    release: string;
    gene_validity: {
      date: string;
      records: {
        gene: string;
        hgnc: string;
        disease: string;
        mondo: string;
        inheritance: string;
        classification: string;
        evidence_url: string;
      }[];
    } | null;
    variants: {
      id: number;
      marker: string;
      chromosome: string;
      position: number;
      copies: number;
      alternate: string;
      classifications: string;
      conflicting_classifications: string;
      review_status: string;
      conditions: string;
    }[];
  } | null;
  sequence: {
    reads: number;
    build: string;
    targets: {
      id: string;
      coordinate: string;
      depth: number;
      bases: number[];
      call: string | null;
      quality: number;
    }[];
    sites: number;
    called: number;
    median_depth: number;
    merge: { filled: number; confirmed: number; conflicts: number; applied: boolean };
  } | null;
  overview: Overview;
  couple: Couple | null;
  medicines: MedicineEntry[];
  ancestry: AncestryView | null;
  lineages: Lineages;
  painting?: Painting | null;
  context: Context;
  context_medicines: [Medicine, string][];
};
export type CoupleKind = "severe" | "mild" | "situational" | "carrier" | "none";
export type Couple = {
  results: {
    id: "sickle-cell" | "alpha-1" | "haemochromatosis" | "bche";
    first: string[] | null;
    second: string[] | null;
    outcomes: { copies: [string, string]; chance: number; kind: CoupleKind }[];
    affected: number;
  }[];
};
export type MedicineLevel = "usual" | "check" | "strong" | "unclear";
export type MedicineEntry = {
  id: string;
  gene: string;
  drugs: [string, string][];
  level: MedicineLevel;
  /** Single-gene results this combined result speaks for. */
  covers: string[];
};
export type Lineage = {
  haplogroup: string;
  /** Larger groups above it, oldest first. */
  path: string[];
  /** mtDNA: Kulczynski score. Y: derived calls on the path as a share of all calls there. */
  quality: number;
  tested: number;
  found: number;
  expected: number;
  extra: number;
  release: string;
};
export type Lineages = {
  maternal: Lineage | null;
  paternal: Lineage | null;
  mt_calls: number;
  y_calls: number;
  pattern: "xx" | "xy" | null;
};
export type AncestryRegion = { id: string; share: number; low: number; high: number };
export type Painting = {
  markers: number;
  lengths: [string, number][];
  segments: { chromosome: string; start: number; end: number; first: string; second: string; certainty: number }[];
  shares: [string, number][];
  accuracy: number;
};
export type AncestryView = {
  markers: number;
  regions: AncestryRegion[];
  /** Largest error per person in simulations, on average, 0 to 1. */
  error?: number | null;
  /** The parts of the dominant world region. */
  detail?: { parent: string; regions: AncestryRegion[]; error?: number | null } | null;
};
export type LifeArea =
  | "food"
  | "heart"
  | "mind"
  | "body"
  | "medicines"
  | "looks"
  | "origins"
  | "health";
export type When = "now" | "checkup" | "yearly" | "situation" | "habit";
export type Step = {
  id: string;
  area: LifeArea;
  when: When;
  who: "self" | "doctor" | "pharmacy";
  clinical: boolean;
  title: string;
  short: string;
  reasons: string[];
  rank: number;
  /** Why the step fits the reader's own context (German catalog text). */
  fits: string[];
};
export type Medicine = string;
/** What the reader tells about themself; kept only in this tab. */
export type Context = {
  age: "under-30" | "30-49" | "50-69" | "70-plus" | null;
  sex: "female" | "male" | null;
  smoking: boolean | null;
  medicines: Medicine[];
};
export type Overview = {
  findings: { id: string; area: LifeArea; rank: number; action: string | null; clinical: boolean }[];
  steps: Step[];
};
export type Variant = {
  id: string;
  chromosome: string;
  position: number;
  alleles: string | null;
  quality: VariantQuality;
};
export type VariantQuality = "present" | "no_call" | "conflict";
export type VariantPage = {
  total: number;
  offset: number;
  page_size: number;
  rows: Variant[];
};
export type Page =
  | "home"
  | "chapters"
  | "atlas"
  | "variants"
  | "report"
  | "pass"
  | "data"
  | "privacy";
export type Options = {
  short: boolean;
  name: string | null;
  include_calls: boolean;
  include_relatives: boolean;
  include_clinical: boolean;
  include_lineage: boolean;
};
