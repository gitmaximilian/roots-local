// CRAM coverage in the browser: the CRAM, FASTA, .fai and optional .crai are
// picked together and read in slices by the worker. The synthetic files come
// from the roots-core unit test run with ROOTS_KEEP_CRAM=fixtures/cram.
import { expect, test, type Page } from "@playwright/test";
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { started } from "./startup";

const fixtures = fileURLToPath(new URL("../fixtures/", import.meta.url));
const cram = ["synthetic.cram", "reference.fa", "reference.fa.fai"].map((name) => `${fixtures}cram/${name}`);
const crai = `${fixtures}cram/synthetic.cram.crai`;
const raw = `${fixtures}synthetic-myheritage.txt`;

function local(page: Page) {
  const requests: string[] = [];
  // WebKit reports reading slices of the picked files as blob: loads; those
  // are local reads, not network requests.
  page.context().on("request", (request) => {
    if (!/^(blob|data):/.test(request.url())) requests.push(request.url());
  });
  return requests;
}

async function dataSources(page: Page) {
  if ((page.viewportSize()?.width ?? 1000) < 700) await page.getByRole("button", { name: "Menu" }).click();
  await page.getByRole("navigation").getByRole("button", { name: "Data sources" }).click();
}

test.beforeEach(() => {
  test.skip(![...cram, crai].every(existsSync), "run the roots-core tests with ROOTS_KEEP_CRAM=fixtures/cram first");
});

for (const indexed of [false, true]) {
  test(`decodes a local CRAM with its FASTA ${indexed ? "and .crai " : ""}without any request`, async ({ page }) => {
    await started(page);
    const requests = local(page);
    await page.getByRole("button", { name: "View example" }).first().click();
    await expect(page.getByRole("heading", { name: "What your DNA says" })).toBeVisible();
    await dataSources(page);
    const chooser = page.waitForEvent("filechooser");
    await page.getByRole("button", { name: "Open CRAM" }).click();
    await (await chooser).setFiles(indexed ? [crai, ...cram] : cram);
    // Without an index every read is decoded. With the .crai only the reads
    // at catalog markers are, and the synthetic reads lie elsewhere.
    await expect(page.getByText(indexed ? /GRCh37 · 0 Reads · 0\/14/ : /GRCh37 · 4 Reads/)).toBeVisible();
    expect(requests).toEqual([]);
  });
}

test("opens raw data and a CRAM set in one selection", async ({ page }) => {
  await started(page);
  const requests = local(page);
  const chooser = page.waitForEvent("filechooser");
  await page.getByRole("button", { name: "Open DNA file" }).first().click();
  const picker = await chooser;
  expect(picker.isMultiple()).toBe(true);
  await picker.setFiles([...cram, raw, crai]);
  await expect(page.getByRole("heading", { name: "What your DNA says" })).toBeVisible();
  await expect(page.getByText("CRAM coverage added.")).toBeVisible();
  await dataSources(page);
  await expect(page.getByText(/GRCh37 · 0 Reads · 0\/14/)).toBeVisible();
  expect(requests).toEqual([]);
});

test("takes several dropped files and names what is missing", async ({ page }) => {
  await started(page);
  const drop = async (paths: string[]) => {
    const files = paths.map((path) => ({ name: path.split("/").pop()!, data: readFileSync(path).toString("base64") }));
    await page.evaluate((files) => {
      const transfer = new DataTransfer();
      for (const { name, data } of files) {
        const bytes = Uint8Array.from(atob(data), (c) => c.charCodeAt(0));
        transfer.items.add(new File([bytes], name));
      }
      for (const type of ["dragenter", "dragover", "drop"]) {
        window.dispatchEvent(new DragEvent(type, { dataTransfer: transfer, bubbles: true, cancelable: true }));
      }
    }, files);
  };
  await drop([cram[0], cram[1]]);
  await expect(page.getByText(/The CRAM still needs: \.fai/)).toBeVisible();
  await drop([raw, ...cram]);
  await expect(page.getByRole("heading", { name: "What your DNA says" })).toBeVisible();
  await dataSources(page);
  await expect(page.getByText(/GRCh37 · 4 Reads/)).toBeVisible();
});
