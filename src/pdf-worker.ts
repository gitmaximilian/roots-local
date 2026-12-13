/// <reference lib="webworker" />
// Lays out the PDF report with Typst. It runs in a worker of its own so that
// the page can replace it with a fresh one when the engine faults: a
// WebAssembly instance that has trapped cannot be trusted again, and WebKit
// sometimes miscompiles the engine (see platform.ts). Like the analysis
// worker, it only requests the app's own WebAssembly and font files.

import init, { load_fonts, render } from "./generated/roots_pdf_wasm.js";
import pdfUrl from "./generated/roots_pdf_wasm_bg.wasm?url";
import { fontUrls } from "./fonts";
import type { PdfReply, PdfRequest } from "./protocol";

declare const self: DedicatedWorkerGlobalScope;

// Linear memory only grows, so its size is the peak use of the engine.
let memory: WebAssembly.Memory | undefined;
Object.assign(globalThis, {
  rootsMemory: () => ({ pdf: memory?.buffer.byteLength ?? 0 }),
});

function post(message: PdfReply, transfer: Transferable[] = []) {
  self.postMessage(message, transfer);
}

// Load the engine and fonts up front, so that after start-up the app makes
// no further requests and PDF export works offline. The module bypasses the
// HTTP cache (see sw.js); the service worker answers from its own cache.
const ready = (async () => {
  memory = (await init({ module_or_path: fetch(pdfUrl, { cache: "no-store" }) })).memory;
  const fonts = await Promise.all(
    fontUrls.map(async (url) => {
      const response = await fetch(url);
      if (!response.ok) throw new Error("font");
      return new Uint8Array(await response.arrayBuffer());
    }),
  );
  load_fonts(fonts);
})();
ready.then(
  () => post({ type: "ready" }),
  (error: unknown) => console.error("PDF engine start-up failed:", error),
);

self.onmessage = async (event: MessageEvent<PdfRequest>) => {
  const { id, pass, data } = event.data;
  try {
    await ready;
    const value = render(pass, data);
    post({ type: "result", id, ok: true, value }, [value.buffer]);
  } catch (error) {
    // Strings are messages for the reader; anything else is a fault.
    if (typeof error === "string") {
      post({ type: "result", id, ok: false, error, fault: false });
    } else {
      console.error("PDF render failed:", error);
      post({ type: "result", id, ok: false, error: "", fault: true });
    }
  }
};
