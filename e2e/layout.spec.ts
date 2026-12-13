// Layout regressions found in the design review.
import { expect, test } from "./fixtures";
import { started } from "./startup";

async function example(page: import("@playwright/test").Page) {
  await started(page);
  await page.getByRole("button", { name: /^(View example|Beispiel ansehen)$/ }).first().click();
  await expect(page.getByRole("heading", { name: /What your DNA means for your everyday life|Was deine DNA für deinen Alltag bedeutet/ })).toBeVisible();
}

test("life area cards keep their height and open their list", async ({ page }, info) => {
  if (!info.project.use.isMobile) await page.setViewportSize({ width: 1440, height: 900 });
  await example(page);
  const cards = page.locator(".area-card");
  expect(await cards.count()).toBeGreaterThan(1);
  for (const card of await cards.all()) {
    await card.scrollIntoViewIfNeeded();
    await expect(card).toBeVisible();
    expect((await card.boundingBox())!.height).toBeGreaterThanOrEqual(100);
  }
  // The full list appears only for a chosen area, and only with that area.
  await expect(page.locator(".result-list:not(.finder *)")).toHaveCount(0);
  const looks = page.locator('.area-card[data-area="looks"]');
  await looks.locator(".area-open").click();
  await expect(page.getByRole("heading", { name: "Looks & senses", exact: true })).toBeVisible();
  const rows = page.locator(".result-list:not(.finder *) li");
  expect(await rows.count()).toBeGreaterThan(0);
  for (const row of await rows.all()) await expect(row).toHaveAttribute("data-area", "looks");
});

test("search marks stay inline and the active result stays readable", async ({ page }) => {
  await example(page);
  const search = page.getByRole("button", { name: "Search", exact: true }).first();
  await search.click();
  await page.getByRole("dialog").getByRole("combobox").fill("milk");
  const option = page.getByRole("dialog").getByRole("option").first();
  await expect(option).toHaveAttribute("aria-selected", "true");
  const label = option.locator(".palette-label > span").first();
  const mark = label.locator("mark").first();
  await expect(mark).toBeVisible();
  // A mark inside a line has the line's height, not a row of its own.
  const [line, marked] = [await label.boundingBox(), await mark.boundingBox()];
  expect(marked!.width).toBeLessThan(line!.width);
  expect(line!.height).toBeLessThan(marked!.height * 1.8);
  // Detail text on the active result uses the result's own text colour.
  const colours = await option.evaluate((button) => {
    const small = button.querySelector("small");
    return [getComputedStyle(button).color, small && getComputedStyle(small).color];
  });
  if (colours[1]) expect(colours[1]).toBe(colours[0]);
});

test("positions use the number format of the interface language", async ({ page }) => {
  await example(page);
  const menu = page.getByRole("button", { name: "Menu", exact: true });
  if (await menu.isVisible()) await menu.click();
  await page.getByRole("navigation").getByRole("button", { name: "Atlas", exact: true }).click();
  if (await menu.isVisible()) {
    await page.getByRole("group", { name: "Choose chromosome" }).getByRole("button", { name: /^Chromosome 2,/ }).click();
  } else {
    await page.locator(".atlas-side select").selectOption("2");
  }
  await expect(page.locator(".atlas-side")).toContainText("136,608,646");
  await expect(page.locator(".atlas-side")).not.toContainText("136.608.646");
});

test("overview counts consistently and keeps medical results behind a notice", async ({ page }) => {
  await example(page);
  // The hero counts what the area cards show; the three columns list them by what to do.
  const counted = Number(await page.locator(".hero-sum b").first().textContent());
  const perArea = (await page.locator(".area-count").allTextContents()).map(Number);
  expect(perArea.reduce((a, b) => a + b, 0)).toBe(counted);
  expect(await page.locator(".priority-item").count()).toBeGreaterThan(0);
  expect(await page.locator(".priority-item").count()).toBeLessThanOrEqual(counted);
  // The medical notice is neutral and keeps the confirmation step.
  const notice = page.locator(".medical-hint");
  await expect(notice).toContainText("results about health and medicines are hidden");
  const background = await notice.evaluate((el) => getComputedStyle(el).backgroundColor);
  const danger = await page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue("--danger-soft").trim());
  expect(background).not.toBe(danger);
  await notice.getByRole("button", { name: "Show" }).click();
  await expect(page.getByRole("dialog", { name: "Before you show medical topics" })).toBeVisible();
});

test("chapters fold topics without a matching rule into one line", async ({ page }) => {
  await example(page);
  const menu = page.getByRole("button", { name: "Menu", exact: true });
  if (await menu.isVisible()) await menu.click();
  await page.getByRole("navigation", { name: "Main navigation" }).getByRole("button", { name: /^Chapters/ }).click();
  await expect(page.getByText("No applicable trait rule", { exact: false })).toHaveCount(0);
  const folded = page.locator(".empty-sections summary");
  await expect(folded).toContainText(/more topics? without a matching rule/);
  // The sidebar no longer repeats the chapter list.
  await expect(page.locator(".sidebar nav .group")).not.toContainText(["Chapters"]);
});

test("phone layout: language below the intro, nothing under the dock, list atlas", async ({ page }, info) => {
  test.skip(!info.project.use.isMobile, "phone layout");
  await started(page);
  const heading = await page.getByRole("heading", { name: "Your DNA, explained clearly." }).boundingBox();
  const language = await page.getByRole("button", { name: "Deutsch", exact: true }).boundingBox();
  expect(language!.y).toBeGreaterThan(heading!.y);
  await page.getByRole("button", { name: "View example", exact: true }).first().click();
  await expect(page.getByRole("heading", { name: "What your DNA means for your everyday life" })).toBeVisible();
  // The last element of the page can be scrolled above the dock.
  const content = page.locator(".content");
  await content.evaluate((el) => el.scrollTo(0, el.scrollHeight));
  const dock = (await page.getByRole("navigation", { name: "Quick navigation" }).boundingBox())!;
  const last = (await page.locator(".quality-note").boundingBox())!;
  expect(last.y + last.height).toBeLessThanOrEqual(dock.y);
  // The overview stays short enough to scan: file check, three columns,
  // ancestry with six regions and its regional split, the short maternal and
  // paternal line, areas, search, the folded own-context form and the steps
  // fit in twelve screens for the example, which has a result for every
  // catalog rule.
  await page.evaluate(() => document.fonts.ready);
  const height = await content.evaluate((el) => el.scrollHeight);
  expect(height).toBeLessThan(page.viewportSize()!.height * 12);
  // Atlas: chromosomes as a list with large targets.
  await page.getByRole("button", { name: "Menu", exact: true }).click();
  await page.getByRole("navigation", { name: "Main navigation" }).getByRole("button", { name: "Atlas" }).click();
  const chromosomes = page.getByRole("group", { name: "Choose chromosome" }).getByRole("button");
  await expect(chromosomes).toHaveCount(24);
  for (const box of await chromosomes.evaluateAll((items) => items.map((i) => i.getBoundingClientRect().height))) {
    expect(box).toBeGreaterThanOrEqual(44);
  }
  await page.getByRole("button", { name: /^Chromosome 2,/ }).click();
  await expect(page.locator(".atlas-side")).toContainText("Chromosome 2");
  await page.locator(".atlas-side button").first().click();
  // Marker rows in the inspector are blocks, not a squeezed table.
  await expect(page.locator(".inspector .marker-table thead")).toBeHidden();
  // Data sources stay reachable from the phone menu.
  await page.getByRole("button", { name: "Close details" }).click();
  await page.getByRole("button", { name: "Menu", exact: true }).click();
  await expect(page.getByRole("navigation", { name: "Main navigation" }).getByRole("button", { name: "Data sources" })).toBeInViewport();
});

test("sources are links and the inspector keeps the chosen entry in view", async ({ page }, info) => {
  test.skip(Boolean(info.project.use.isMobile), "desktop inspector");
  await page.setViewportSize({ width: 1280, height: 800 });
  await example(page);
  const entry = page.locator(".priority-item").last();
  await entry.scrollIntoViewIfNeeded();
  await entry.click();
  const inspector = page.locator(".inspector");
  await expect(inspector).toBeVisible();
  await expect(entry).toBeInViewport();
  // The answer keeps a readable width next to the open inspector.
  const answer = (await page.locator(".priority-text strong").first().boundingBox())!;
  expect(answer.width).toBeGreaterThan(240);
  expect((await inspector.boundingBox())!.width).toBeGreaterThanOrEqual(430);
  const link = inspector.locator(".sources a").first();
  await expect(link).toHaveAttribute("target", "_blank");
  await expect(link).toHaveAttribute("rel", /noreferrer/);
  await expect(inspector.getByRole("button", { name: "Copy address" }).first()).toBeVisible();
});

test("variant rows name medical findings only after the medical opt-in", async ({ page }) => {
  await example(page);
  const menu = page.getByRole("button", { name: "Menu", exact: true });
  if (await menu.isVisible()) await menu.click();
  await page.getByRole("navigation", { name: "Main navigation" }).getByRole("button", { name: "Variants" }).click();
  const table = page.locator(".variant-table");
  await expect(table).toContainText("Milk");
  await expect(table).not.toContainText("Factor V Leiden");
  await expect(table).toContainText("Medical finding, hidden");
  // Genotype letters are readable as text, not only as coloured chips.
  await expect(table.locator(".genotype .sr-only").first()).toHaveText(/^[ACGT]{2}$/);
});

test("keyboard focus stays visible", async ({ page }, info) => {
  test.skip(Boolean(info.project.use.isMobile), "keyboard");
  await example(page);
  // Safari reaches buttons with Option-Tab, other browsers with Tab.
  await page.locator(".priority-item").first().focus();
  await page.keyboard.press(info.project.name === "webkit" ? "Alt+Tab" : "Tab");
  expect(await page.evaluate(() => document.activeElement?.tagName)).toBe("BUTTON");
  const outline = await page.evaluate(() => {
    const style = getComputedStyle(document.activeElement!);
    return `${style.outlineStyle} ${style.outlineWidth}`;
  });
  expect(outline).not.toMatch(/^none|0px/);
});

test("the question field keeps its room, also with the inspector open", async ({ page }, info) => {
  test.skip(!!info.project.use.isMobile, "desktop widths");
  await example(page);
  for (const width of [1000, 1150, 1280, 1440, 1700]) {
    await page.setViewportSize({ width, height: 900 });
    for (const inspector of [false, true]) {
      if (inspector) await page.locator(".priority-item").first().click();
      const ask = (await page.locator(".hero-band .ask-field").boundingBox())!;
      const hero = (await page.locator(".hero-band").boundingBox())!;
      expect(ask.width, `${width}px, inspector ${inspector}`).toBeGreaterThan(280);
      expect(ask.x + ask.width, `${width}px, inspector ${inspector}`).toBeLessThanOrEqual(hero.x + hero.width);
      if (inspector) await page.keyboard.press("Escape");
    }
  }
});

test("own context moves fitting steps first and stays out of the results", async ({ page }) => {
  await example(page);
  await page.locator(".medical-hint").getByRole("button", { name: "Show" }).click();
  await page.getByRole("button", { name: "I understand, show them" }).click();
  const before = await page.locator(".finding-card, .priority-item").allTextContents();
  const form = page.locator(".context-form");
  await form.locator("summary").click();
  await form.getByRole("checkbox", { name: "Ibuprofen or celecoxib" }).check();
  // The example carries CYP2C9 *1/*3, so the medicine pass now fits and says why.
  const fitting = page.locator(".step-group li.fits");
  await expect(fitting).toHaveCount(1);
  await expect(fitting).toContainText("Fits what you told us: You are taking ibuprofen or celecoxib.");
  await expect(page.locator(".step-group").filter({ has: page.locator("li.fits") }).locator("li").first()).toHaveClass(/fits/);
  expect(await page.locator(".finding-card, .priority-item").allTextContents()).toEqual(before);
  await form.getByRole("checkbox", { name: "Ibuprofen or celecoxib" }).uncheck();
  await expect(fitting).toHaveCount(0);
});
