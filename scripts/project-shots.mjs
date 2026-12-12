// Screenshots for the project page on maximilianauer.at, taken from the real
// web app with the synthetic example profile and the English interface.
// Usage: node scripts/project-shots.mjs <output dir> [base URL]
import { chromium, devices } from "@playwright/test";
import { mkdirSync } from "node:fs";

const out = process.argv[2] ?? "output/project";
const base = process.argv[3] ?? "http://127.0.0.1:4173/";
mkdirSync(out, { recursive: true });
const shot = (target, name) =>
  target.screenshot({ path: `${out}/${name}.jpg`, type: "jpeg", quality: 84, caret: "initial" });

async function open(browser, options, scheme) {
  const context = await browser.newContext({ ...options, colorScheme: scheme, locale: "en-US" });
  const page = await context.newPage();
  await page.goto(base);
  await page.waitForSelector("html[data-pdf=ready]", { timeout: 120_000 });
  await page.getByRole("button", { name: "View example" }).first().click();
  await page.getByRole("heading", { name: "What your DNA means for your everyday life" }).waitFor();
  await page.waitForTimeout(600);
  return { context, page };
}

const browser = await chromium.launch();
const wide = { viewport: { width: 1200, height: 750 }, deviceScaleFactor: 1.8 };
for (const scheme of ["light", "dark"]) {
  const { context, page } = await open(browser, wide, scheme);
  // Light: the top with the strip of your own letters. Dark: the file check.
  if (scheme === "dark") {
    await page.evaluate(() => {
      const content = document.querySelector(".content");
      const target = document.querySelector(".file-check");
      if (content && target) content.scrollTop += target.getBoundingClientRect().top - 84;
    });
  }
  await page.waitForTimeout(scheme === "light" ? 900 : 300);
  await shot(page, `rootslocal-desktop-${scheme}`);
  if (scheme === "light") {
    await shot(page.locator(".ancestry-panel"), "rootslocal-ancestry");
    await shot(page.locator(".areas, .area-grid").first(), "rootslocal-areas").catch(() => undefined);
    const couple = page.getByRole("region", { name: "Couple check" });
    await page.getByRole("button", { name: /Show/ }).first().click().catch(() => undefined);
    await page.getByRole("button", { name: /I understand, show them/ }).click().catch(() => undefined);
    await couple.getByRole("button", { name: "Load example partner" }).click();
    await couple.getByRole("table").first().waitFor();
    await shot(couple, "rootslocal-couple");
  }
  await context.close();
}
for (const scheme of ["light", "dark"]) {
  const { context, page } = await open(browser, devices["iPhone 15"], scheme);
  if (scheme === "dark") {
    await page.evaluate(() => {
      const content = document.querySelector(".content");
      const target = document.querySelector(".ancestry-panel");
      if (content && target) content.scrollTop += target.getBoundingClientRect().top - 84;
    });
    await page.waitForTimeout(300);
  }
  await shot(page, `rootslocal-iphone-${scheme}`);
  await context.close();
}
await browser.close();
