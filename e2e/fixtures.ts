// Every test page records its console output and that of its workers. When a
// test fails, the lines are written next to its page snapshot, so a failure
// on a CI machine shows what the app reported.
import { test as base, expect } from "@playwright/test";
import { writeFileSync } from "node:fs";

export const test = base.extend({
  page: async ({ page }, use, info) => {
    const lines: string[] = [];
    const start = Date.now();
    const stamp = () => `${((Date.now() - start) / 1000).toFixed(1)}s`;
    page.on("console", (m) => lines.push(`${stamp()} ${m.type()}: ${m.text()}`));
    page.on("pageerror", (e) => lines.push(`${stamp()} pageerror: ${e.message}`));
    page.on("worker", (w) => lines.push(`${stamp()} worker: ${w.url()}`));
    page.on("crash", () => lines.push(`${stamp()} page crashed`));
    await use(page);
    if (info.status !== info.expectedStatus) {
      writeFileSync(info.outputPath("console.txt"), lines.join("\n") + "\n");
    }
  },
});
export { expect };
