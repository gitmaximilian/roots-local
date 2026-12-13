import qrcode from "qrcode-generator";

/** Where a scanned pass opens. The pass travels after "#", which a browser
 * never sends to a server: the page reads it on the phone that scanned it. */
export const PASS_ORIGIN = "https://rootslocal.maximilianauer.at";

const toBase64Url = (bytes: Uint8Array) =>
  btoa(String.fromCharCode(...bytes)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");

/** The address a phone camera opens for this pass. */
export function passUrl(text: string, origin = PASS_ORIGIN) {
  return `${origin}/#pass=${toBase64Url(new TextEncoder().encode(text))}`;
}

/** The pass text from an address made by passUrl, or undefined. */
export function readPass(hash: string): string | undefined {
  if (!hash.startsWith("#pass=")) return undefined;
  try {
    const b64 = hash.slice(6).replace(/-/g, "+").replace(/_/g, "/");
    const bytes = Uint8Array.from(atob(b64), (c) => c.charCodeAt(0));
    return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  } catch {
    return undefined;
  }
}

/** The QR modules for a text as rows of "0" and "1", encoded as UTF-8. */
export async function qrRows(text: string): Promise<string[]> {
  const bytes = new TextEncoder().encode(text);
  const qr = qrcode(0, "M");
  qr.addData(String.fromCharCode(...bytes), "Byte");
  qr.make();
  const n = qr.getModuleCount();
  return Array.from({ length: n }, (_, y) =>
    Array.from({ length: n }, (_, x) => (qr.isDark(y, x) ? "1" : "0")).join(""),
  );
}

