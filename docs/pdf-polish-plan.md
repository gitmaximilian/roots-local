# Plan: a PDF report that reads as one piece

Status: built, December 13, 2026. Full example report 42 → 40 pages with no split card.

## What is wrong today

Checked page by page on the synthetic example, full report (42 pages) and short report with medical topics (64 pages):

1. **Result cards break across pages.** A card's title and first rows sit at the bottom of one page, the rest on the next (e.g. "Green or hazel eyes", "How much coffee you drink", "Earwax and body odour"). The technical part of almost every card lands on a different page than its title. Cause: `card()` and the plain-words box are `breakable: true`.
2. **Headings stand alone at the bottom of a page.** "Your next steps" with "If it applies to you" ends page 3 while the steps start on page 4; in the short report chapter headings ("09 · Heart…") end pages. Cause: the custom heading show rules wrap headings in a plain `block`, which drops Typst's default stickiness; the overview's own titles are plain text.
3. **Nearly empty pages.** In the full report every chapter starts a new page, so the chapters without a shown result (10, 13–17 in the example) are six pages with two lines each.
4. **No sense of place in print.** The running header says "DNA report" on every page; when you flip through, nothing tells you which chapter you are in.
5. **Cards are hard to scan.** Between the reader box and the technical rows sits a grey paragraph of technical text without a label, so the card has no clear end between "for you" and "for experts".

## Design decisions

Kept: the identity of the app (Figtree, indigo `#1f3a8a`, sun yellow `#ffd166` as the single highlight, the life-area tints, A/C/G/T base colours), the cover, the overview pages, the order of chapters and every text. The complaint is the flow of the pages, not the look, and the app was just refreshed; a new look would split the PDF from the app.

Rules for the page flow:

| Rule | How |
|---|---|
| A result card is one unit and never breaks | `block(breakable: false)` for the whole card. A card taller than the page body (only possible with very long texts) is measured and split once, between the reader part and the technical part, never inside either. |
| A heading never ends a page | Every heading and title block is `sticky`: chapter → section → first card, "Your next steps" → first group → first step, summary groups → first row. |
| Pages are used, not wasted | A chapter starts a new page only if it shows a result; chapters without one follow each other on the same page. |
| You always know where you are | The running header names the current chapter ("07 · Nutrition, tolerance & metabolism"); the overview pages keep "DNA report". |
| A card has one job | The card keeps what a reader needs: status, how sure, the four-step evidence scale (now in the card's top line), title, result and the plain-language rows. The technical part (technical paragraph, technical finding, evidence, study population, limits, markers, sources) moves to a new appendix "Technical details" in two columns, in card order, each entry unbreakable. The card ends with "Technical details, markers and sources: page n", the entry links back to the card. |

Changed during the build: the first version kept the technical rows inside the unbreakable card. Cards then filled about 60 % of a page, so only one fitted per page and the full report grew from 42 to 48 pages, half of them half empty. With the technical part in the appendix two cards fit on a page.

Added on request: the summary "All results at a glance" shows meaning by colour. Each row carries the life-area colour of the overview, rows with a next step are tinted sun yellow and say what to do, medicine rows show the dose chip of the medicine table, and scores get the line with the middle and the person's dot. A legend at the top explains colour, yellow and dots.

Rejected after review:

- *Always unbreakable without a size check:* a card taller than a page would run off the page and lose text. The measured split costs one `layout` call per card.
- *A new chapter opener (large tinted band per chapter):* chapters do not map to the eight life areas, so the colours would mean nothing; the cover already carries the one bold element.
- *Justified text:* German compounds in the narrow card column would leave wide gaps.

## Check that it stays that way

The template marks the start and end of every card and every heading with metadata. A new function in `roots-pdf` lays out the report and lists every card whose start and end are on different pages and every heading whose next card starts on a later page. A Rust test runs it on the full, short and medical reports in both languages and requires an empty list (a card too tall for a page would be reported as such and must not occur in the example). A heading counts as alone when less than 30 mm of the page lies below it and the next card or heading starts on a later page. The check was confirmed to fail when cards are made breakable again.

## Acceptance

- The layout check passes for all six reports; `scripts/verify_pdf.py` passes in both languages.
- Page count of the full example report goes down (no empty chapter pages).
- Every page checked by eye in the full and medical reports: no split card, no lone heading.
- Unit, Rust, parity and Playwright suites green; deployed from the main CI artifact.
