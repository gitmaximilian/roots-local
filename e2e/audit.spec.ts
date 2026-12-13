import { expect, test } from "./fixtures";
import { started } from "./startup";

test("finding can be closed by its button and by Escape without losing focus", async ({ page, hasTouch }) => {
  await started(page);
  await page.getByRole("button", { name: "View example", exact: true }).click();
  await expect(page.getByRole("heading", { name: "What your DNA means for your everyday life" })).toBeVisible();
  await page.getByPlaceholder(/Can I drink milk/).fill("Can I drink milk?");
  await page.getByRole("button", { name: "Ask", exact: true }).click();
  const details = page.getByRole("button", { name: "Details and sources" });
  const close = page.getByRole("button", { name: "Close details" });
  await details.focus();
  await details.press("Enter");
  await expect(close).toBeFocused();
  const target = await close.boundingBox();
  expect(target?.width).toBeGreaterThanOrEqual(44);
  expect(target?.height).toBeGreaterThanOrEqual(44);
  if (hasTouch) await close.tap();
  else await close.click();
  await expect(close).toHaveCount(0);
  await expect(details).toBeFocused();
  await details.press("Enter");
  await expect(close).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(close).toHaveCount(0);
  await expect(details).toBeFocused();
});

test.describe("first visit with German browser preferences", () => {
  test.use({ locale: "de-DE" });

test("starts in German, preserves the profile on language switch, and restores focus", async ({ page }) => {
  await started(page);
  await expect(page.locator("html")).toHaveAttribute("lang", "de");
  const search = page.getByRole("button", { name: "Suchen", exact: true });
  await search.focus();
  await search.press("Enter");
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByRole("combobox")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(search).toBeFocused();
  await page.getByRole("button", { name: "Beispiel ansehen", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Was deine DNA für deinen Alltag bedeutet" })).toBeVisible();
  const mobileMenu = page.getByRole("button", { name: "Menü", exact: true });
  if (await mobileMenu.isVisible()) await mobileMenu.click();
  const english = page.getByRole("button", { name: "English", exact: true });
  await english.focus();
  await english.press("Enter");
  await expect(english).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  const closeMenu = page.getByRole("button", { name: "Close menu" });
  if (await closeMenu.isVisible()) await closeMenu.click();
  await expect(page.getByRole("heading", { name: "What your DNA means for your everyday life" })).toBeVisible();
  const menu = page.getByRole("button", { name: "Menu", exact: true });
  if (await menu.isVisible()) {
    await menu.focus();
    await menu.press("Enter");
    await expect(page.getByRole("button", { name: "Close menu" })).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(menu).toHaveAttribute("aria-expanded", "false");
    await expect(menu).toBeFocused();
    await page.setViewportSize({ width: 320, height: 630 });
    await menu.click();
    await page.getByRole("navigation").getByRole("button", { name: /^Chapters/ }).first().click();
    expect(await page.locator(".content").evaluate((content) => content.scrollWidth - content.clientWidth)).toBeLessThanOrEqual(1);
  }
  // The explicit choice wins over the browser language.
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
});
});

test("first visit with English browser preferences starts in English", async ({ page }) => {
  await started(page);
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  await expect(page.getByRole("button", { name: "View example", exact: true }).first()).toBeVisible();
});

test("catalog questions abstain on misleading wording and PDF medical content is opt-in", async ({ page }) => {
  await started(page);
  await page.getByRole("button", { name: "View example", exact: true }).click();
  await page.getByPlaceholder(/Can I drink milk/).fill("Does milk raise my risk of melanoma?");
  await page.getByRole("button", { name: "Ask", exact: true }).click();
  await expect(page.locator(".ask-answer")).toContainText(/no (catalog )?rule|no rule.*catalog/i);
  const menu = page.getByRole("button", { name: "Menu", exact: true });
  const go = async (name: string) => {
    if (await menu.isVisible()) await menu.click();
    await page.getByRole("navigation").getByRole("button", { name, exact: true }).click();
  };
  await go("Medicine pass");
  await page.getByRole("button", { name: "Show", exact: true }).click();
  await expect(page.getByRole("dialog", { name: "Before you show medical topics" })).toBeVisible();
  await page.getByRole("button", { name: "I understand, show them" }).click();
  await go("PDF report");
  await expect(page.getByRole("checkbox", { name: /Include medical findings/ })).not.toBeChecked();
  await go("Data sources");
  await page.getByRole("button", { name: "Close session" }).click();
  await expect(page.getByRole("button", { name: "View example" })).toBeVisible();
});

test("checksum navigation returns the manifest after the worker takes control", async ({ page }) => {
  await started(page);
  const response = await page.goto("/SHA256SUMS");
  expect(response?.ok()).toBe(true);
  expect(await response?.text()).toMatch(/^[0-9a-f]{64} {2}_headers/m);
});

test("phone dock, first-use guide, and first-tap controls", async ({ page }, info) => {
  test.skip(!info.project.use.hasTouch, "requires a touch browser profile");
  await started(page);
  await page.setViewportSize({ width: 320, height: 650 });
  const dock = page.getByRole("navigation", { name: "Quick navigation" });
  await expect(dock).toBeInViewport();
  await expect(page.getByRole("button", { name: "Open DNA file", exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Deutsch", exact: true }).tap();
  await expect(page.getByRole("button", { name: "DNA-Datei öffnen", exact: true })).toBeVisible();
  await page.getByRole("button", { name: "English", exact: true }).tap();
  const search = page.getByRole("button", { name: "Search", exact: true });
  await search.tap();
  const input = page.getByRole("dialog").getByRole("combobox");
  await expect(input).toBeFocused();
  await input.fill("chapters");
  await page.getByRole("option", { name: /^Chapters/ }).first().tap();
  await expect(input).toBeHidden();
  await dock.getByRole("button", { name: "Overview", exact: true }).tap();
  await page.getByRole("button", { name: "View example", exact: true }).tap();
  await expect(page.getByRole("heading", { name: "What your DNA means for your everyday life" })).toBeVisible();
  await expect(page.locator(".topbar")).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Deutsch", exact: true })).toHaveCount(0);
  await dock.getByRole("button", { name: "Menu", exact: true }).tap();
  await expect(page.getByRole("region", { name: "Settings" })).toBeVisible();
  await page.getByRole("button", { name: "Deutsch", exact: true }).tap();
  await expect(page.locator("html")).toHaveAttribute("lang", "de");
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(320);
});

test("stacked chapter navigation scrolls above the chapter text", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 720 });
  await started(page);
  const dock = page.getByRole("navigation", { name: "Quick navigation" });
  await dock.getByRole("button", { name: "Chapters", exact: true }).click();
  const list = page.locator(".chapter-list");
  await expect(list).toHaveCSS("position", "static");
  const endBefore = (await list.boundingBox())!.y;
  await page.locator(".content").evaluate((element) => element.scrollTop = 400);
  await expect.poll(async () => (await list.boundingBox())!.y).toBeLessThan(endBefore);
});

test("overview shows the file check, ancestry, search, couple check and the medicine pass QR", async ({ page }) => {
  await started(page);
  await page.getByRole("button", { name: "View example", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Your file" })).toBeVisible();
  await expect(page.getByRole("figure", { name: "Positions read per chromosome" })).toBeVisible();
  const ancestry = page.getByRole("region", { name: "Where your ancestors come from" });
  await expect(ancestry.getByRole("img").first()).toBeVisible();
  await expect(ancestry.getByText("%").first()).toBeVisible();

  const finder = page.getByRole("region", { name: "Search all results" });
  await finder.getByRole("searchbox", { name: "Topic, gene or medicine" }).fill("milk");
  await expect(finder.getByRole("button").filter({ hasText: /milk/i }).first()).toBeVisible();

  const isPhone = (page.viewportSize()?.width ?? 1000) < 700;
  if (isPhone) await page.getByRole("button", { name: "Menu", exact: true }).click();
  await page.getByRole("navigation").getByRole("button", { name: /Medicine pass/ }).first().click();
  await page.getByRole("button", { name: "Show", exact: true }).first().click();
  await page.getByRole("button", { name: /I understand, show them/ }).click();
  await expect(page.locator(".pass-qr-card svg")).toBeVisible();

  if (isPhone) await page.getByRole("button", { name: "Menu", exact: true }).click();
  await page.getByRole("navigation").getByRole("button", { name: /Overview/ }).first().click();
  const couple = page.getByRole("region", { name: "Couple check" });
  await couple.getByRole("button", { name: "Load example partner" }).click();
  await expect(couple.getByRole("table").first()).toBeVisible();
  await expect(couple.getByText("25 %").first()).toBeVisible();
});

test.describe("PDF engine recovery", () => {
  // Without the service worker every engine download goes to the network, so
  // the test can make the first one fail.
  test.use({ serviceWorkers: "block" });
  test("a PDF engine that failed to start is replaced and the preview still renders", async ({ page, context }) => {
    let failed = 0;
    await context.route(/roots_pdf_wasm_bg-[^/]+\.wasm$/, (route) => {
      if (failed++ === 0) return route.abort();
      return route.continue();
    });
    await page.goto("/");
    await expect(page.locator("html")).toHaveAttribute("data-analysis", "ready", { timeout: 60_000 });
    await page.getByRole("button", { name: "View example", exact: true }).click();
    await expect(page.getByRole("heading", { name: /What your DNA means for your everyday life/ })).toBeVisible();
    const menu = page.getByRole("button", { name: "Menu", exact: true });
    if (await menu.isVisible()) await menu.click();
    await page.getByRole("navigation").getByRole("button", { name: "PDF report", exact: true }).click();
    await page.getByRole("button", { name: "Create preview", exact: true }).click();
    await expect(page.locator("canvas[aria-label^='PDF preview, page']")).toBeVisible({ timeout: 90_000 });
    expect(failed).toBe(2);
    await expect(page.getByRole("alert")).toHaveCount(0);
  });
});

test("a scanned medicine pass opens as a readable page without any DNA data", async ({ page }) => {
  const text = "Roots Local · Medicine pass\nCYP2C19: Have the dose checked – Clopidogrel\nFrom consumer raw data. For information only.";
  const b64 = Buffer.from(text, "utf8").toString("base64").replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
  const requests: string[] = [];
  page.on("request", (r) => requests.push(r.url()));
  await page.goto(`/#pass=${b64}`);
  await expect(page.getByRole("heading", { name: "Roots Local · Medicine pass" })).toBeVisible();
  await expect(page.getByText("CYP2C19")).toBeVisible();
  await expect(page.getByText("Have the dose checked – Clopidogrel")).toBeVisible();
  expect(requests.some((u) => u.includes(b64))).toBe(false);
});
