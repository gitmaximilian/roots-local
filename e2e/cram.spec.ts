// CRAM coverage in the browser: the CRAM, FASTA, .fai and optional .crai are
// picked together and read in slices by the worker. The synthetic files come
// from the roots-core unit test run with ROOTS_KEEP_CRAM=fixtures/cram.
import { type Page } from "@playwright/test";
import { expect, test } from "./fixtures";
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

async function pick(page: Page, button: string, files: string[]) {
  const chooser = page.waitForEvent("filechooser");
  await page.getByRole("button", { name: button }).first().click();
  const picker = await chooser;
  expect(picker.isMultiple()).toBe(true);
  await picker.setFiles(files);
}

const checklist = (page: Page) => page.getByRole("region", { name: "Prepare CRAM" });
const item = (page: Page, name: string) => checklist(page).getByRole("listitem").filter({ hasText: name });

for (const indexed of [false, true]) {
  test(`decodes a local CRAM with its FASTA ${indexed ? "and .crai " : ""}without any request`, async ({ page }) => {
    await started(page);
    const requests = local(page);
    await page.getByRole("button", { name: "View example" }).first().click();
    await expect(page.getByRole("heading", { name: "What your DNA means for your everyday life" })).toBeVisible();
    await dataSources(page);
    await pick(page, "Open CRAM", indexed ? [crai, ...cram] : cram);
    // With every file, the .crai included, coverage starts at once. Without
    // the .crai the checklist waits, because the whole CRAM would be read.
    if (!indexed) {
      await expect(item(page, "CRAM index (.crai)")).toContainText("Optional");
      await checklist(page).getByRole("button", { name: "Measure coverage" }).click();
    }
    // Without an index every read is decoded. With the .crai only the reads
    // at catalog markers are, and the synthetic reads lie elsewhere.
    await expect(page.getByText(indexed ? /Reference GRCh37, 0 reads used/ : /Reference GRCh37, 4 reads used/)).toBeVisible({ timeout: 30_000 });
    expect(requests).toEqual([]);
  });
}

test("opens raw data and a CRAM set in one selection", async ({ page }) => {
  await started(page);
  const requests = local(page);
  await pick(page, "Open DNA file", [...cram, raw, crai]);
  await expect(page.getByText("CRAM coverage added.")).toBeVisible();
  await expect(page.getByText(/Reference GRCh37, 0 reads used/)).toBeVisible();
  expect(requests).toEqual([]);
});

test("collects a CRAM set over several selections and builds the .fai", async ({ page }) => {
  await started(page);
  const requests = local(page);
  // A CRAM alone, as it comes from the testing service.
  await pick(page, "Open DNA file", [cram[0]]);
  await expect(item(page, "CRAM file")).toContainText("Ready");
  await expect(item(page, "Raw data")).toContainText("Missing");
  await expect(item(page, "Reference genome (FASTA)")).toContainText("Missing");
  // The header of the synthetic CRAM names GRCh37 with chr-prefixed names.
  await expect(item(page, "Reference genome (FASTA)")).toContainText(
    "Your CRAM was made with this reference: GRCh37, chromosomes are named „chr1“.",
  );
  await expect(item(page, "Reference genome (FASTA)")).toContainText("hg19.fa (UCSC)");
  const measure = checklist(page).getByRole("button", { name: "Measure coverage" });
  await expect(measure).toBeDisabled();
  await pick(page, "Add files", [raw]);
  await expect(item(page, "Raw data")).toContainText("Ready");
  await pick(page, "Add files", [cram[1]]);
  await expect(item(page, "FASTA index (.fai)")).toContainText("Optional");
  await measure.click();
  await expect(page.getByText(/Reference GRCh37, 4 reads used/)).toBeVisible({ timeout: 30_000 });
  await expect(checklist(page)).toHaveCount(0);
  expect(requests).toEqual([]);
});

test("takes several dropped files", async ({ page }) => {
  await started(page);
  const drop = async (paths: string[]) => {
    const files = paths.map((path) => ({ name: path.split("/").pop()!, data: readFileSync(path).toString("base64") }));
    await page.evaluate((files) => {
      const transfer = new DataTransfer();
      for (const { name, data } of files) {
        // A plain loop: Uint8Array.from with a callback per character took
        // over 30 s for the 3 MB example in WebKit on the CI runner.
        const text = atob(data);
        const bytes = new Uint8Array(text.length);
        for (let i = 0; i < text.length; i++) bytes[i] = text.charCodeAt(i);
        transfer.items.add(new File([bytes], name));
      }
      for (const type of ["dragenter", "dragover", "drop"]) {
        window.dispatchEvent(new DragEvent(type, { dataTransfer: transfer, bubbles: true, cancelable: true }));
      }
    }, files);
  };
  await drop([cram[0], cram[1]]);
  await expect(item(page, "Raw data")).toContainText("Missing");
  await drop([raw, crai]);
  // Reading the raw file and the CRAM takes a few seconds on a shared runner.
  await expect(page.getByText(/Reference GRCh37, 0 reads used/)).toBeVisible({ timeout: 30_000 });
});
