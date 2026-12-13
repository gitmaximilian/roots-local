import { test } from "node:test";
import assert from "node:assert/strict";
import jsQR from "jsqr";
import { passUrl, qrRows, readPass } from "../src/pass-link.ts";

const text = [
  "Roots Local · Medikamentenpass",
  "CYP2C19: Dosis prüfen lassen – Clopidogrel; Citalopram",
  "DPYD: Vorher ärztlich klären – 5-Fluorouracil; Capecitabin",
  "Übliche Dosis: SLCO1B1, VKORC1",
  "Aus Verbraucher-Rohdaten, nicht im Labor bestätigt. Nur zur Information.",
].join("\n");

test("the pass address carries the text after # and reads back unchanged", () => {
  const url = passUrl(text);
  assert.match(url, /^https:\/\/rootslocal\.maximilianauer\.at\/#pass=[A-Za-z0-9_-]+$/);
  assert.equal(readPass(new URL(url).hash), text);
  assert.equal(readPass("#other"), undefined);
  assert.equal(readPass("#pass=%%%"), undefined);
});

test("a camera reads the QR code as that address, not as plain text", async () => {
  const rows = await qrRows(passUrl(text));
  const scale = 4, quiet = 4, n = rows.length, size = (n + 2 * quiet) * scale;
  const data = new Uint8ClampedArray(size * size * 4).fill(255);
  rows.forEach((row, y) => [...row].forEach((bit, x) => {
    if (bit !== "1") return;
    for (let dy = 0; dy < scale; dy++) for (let dx = 0; dx < scale; dx++) {
      const i = (((y + quiet) * scale + dy) * size + (x + quiet) * scale + dx) * 4;
      data[i] = data[i + 1] = data[i + 2] = 0;
    }
  }));
  const found = jsQR(data, size, size);
  assert.ok(found, "QR code not readable");
  assert.equal(found.data, passUrl(text));
});
