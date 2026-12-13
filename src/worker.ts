/// <reference lib="webworker" />
// Runs the Rust analysis off the main thread; pdf-worker.ts lays out the PDF.
// Files arrive as File objects through postMessage and are read here with
// FileReaderSync. This worker has no network code: the only requests it makes
// are for the app's own WebAssembly and font files, from the same origin.

import init, { Session, cram_reference } from "./generated/roots_wasm.js";
import analysisUrl from "./generated/roots_wasm_bg.wasm?url";
import type { Request, Response } from "./protocol";

declare const self: DedicatedWorkerGlobalScope;

let cancelFlag: Int32Array | undefined;
let lastProgress = 0;

Object.assign(globalThis, {
  rootsCancelRequested: () =>
    cancelFlag !== undefined && Atomics.load(cancelFlag, 0) === 1,
  rootsProgress: (read: number, total: number) => {
    const now = performance.now();
    if (now - lastProgress < 100 && read < total) return;
    lastProgress = now;
    post({ type: "progress", read, total });
  },
});

function post(message: Response, transfer: Transferable[] = []) {
  self.postMessage(message, transfer);
}

// Linear memory only grows, so its size is the peak use of each module.
const memories: Record<string, WebAssembly.Memory> = {};
Object.assign(globalThis, {
  rootsMemory: () =>
    Object.fromEntries(
      Object.entries(memories).map(([name, memory]) => [name, memory.buffer.byteLength]),
    ),
});

// The modules bypass the HTTP cache (see sw.js); the service worker still
// answers these requests from its own cache once it controls the page.
const wasm = (url: string) => fetch(url, { cache: "no-store" });

const ready = init({ module_or_path: wasm(analysisUrl) }).then((exports) => {
  memories.analysis = exports.memory;
  return new Session();
});

void ready
  .then(() => post({ type: "ready", part: "analysis" }))
  .catch((error: unknown) => console.error("engine start-up failed:", error));

async function handle(request: Request): Promise<unknown> {
  const session = await ready;
  session.begin();
  switch (request.method) {
    case "importDna":
      return JSON.parse(session.import_dna(request.file ?? undefined));
    case "variants":
      return JSON.parse(
        session.variants(
          request.query,
          request.chromosome ?? undefined,
          request.quality ?? undefined,
          request.offset,
        ),
      );
    case "importExtra":
      return JSON.parse(session.import_extra(request.kind, request.files));
    case "assumeBuild":
      return JSON.parse(session.assume_build(request.build));
    case "setContext":
      return JSON.parse(session.set_context(request.context));
    case "saveOrigins":
      return JSON.parse(session.save_origins(request.entries));
    case "cramReference":
      return JSON.parse(cram_reference(request.file));
    case "loadCatalog":
      return JSON.parse(session.load_catalog(request.file, request.key));
    case "reset":
      session.reset();
      return null;
    case "preparePdf":
      return session.prepare_pdf(JSON.stringify(request.options));
  }
}

self.onmessage = (event: MessageEvent<Request | { type: "cancel-flag"; flag: SharedArrayBuffer }>) => {
  const message = event.data;
  if ("type" in message) {
    cancelFlag = new Int32Array(message.flag);
    return;
  }
  handle(message).then(
    (value) => {
      const transfer = value instanceof Uint8Array ? [value.buffer] : [];
      post({ type: "result", id: message.id, ok: true, value }, transfer);
    },
    (error: unknown) => {
      // Strings are messages for the reader; anything else is a fault in an
      // engine, kept in the console for diagnosis.
      if (typeof error !== "string") console.error(`${message.method} failed:`, error);
      post({
        type: "result",
        id: message.id,
        ok: false,
        error: typeof error === "string" ? error : "",
      });
    },
  );
};
