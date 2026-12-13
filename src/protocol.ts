// Messages between the page and its two workers: analysis and PDF.

export type ExtraKind =
  | "relatives"
  | "family"
  | "trio"
  | "partner"
  | "clinical"
  | "gene_validity"
  | "maternal_lineage"
  | "cram";

export type PdfOptions = {
  short?: boolean;
  name?: string | null;
  include_calls?: boolean;
  include_relatives?: boolean;
  include_clinical?: boolean;
  include_lineage?: boolean;
  language: "en" | "de";
  pass?: boolean;
  qr?: string[] | null;
};

type Call =
  | { method: "importDna"; file: File | null }
  | { method: "assumeBuild"; build: "GRCh37" | "GRCh38" }
  | {
      method: "variants";
      query: string;
      chromosome: string | null;
      quality: string | null;
      offset: number;
    }
  | { method: "importExtra"; kind: ExtraKind; files: File[] }
  | { method: "saveOrigins"; entries: string }
  | { method: "setContext"; context: string }
  | { method: "loadCatalog"; file: File; key: string }
  | { method: "cramReference"; file: File }
  | { method: "reset" }
  | { method: "preparePdf"; options: PdfOptions };

export type Request = Call & { id: number };
export type Method = Call["method"];
export type Args<M extends Method> = Omit<Extract<Call, { method: M }>, "method">;

export type Response =
  | { type: "ready"; part: "analysis" }
  | { type: "progress"; read: number; total: number }
  | { type: "result"; id: number; ok: true; value: unknown }
  | { type: "result"; id: number; ok: false; error: string };

export type PdfRequest = { id: number; pass: boolean; data: Uint8Array };

export type PdfReply =
  | { type: "ready" }
  | { type: "result"; id: number; ok: true; value: Uint8Array }
  | { type: "result"; id: number; ok: false; error: string; fault: boolean };
