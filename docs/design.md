# Design: life overview

Status: December 11, 2026. Replaces the "Sequence" look with the nucleus radar from November 2026.

## Principles

- **Graphics first.** Every result answers "what does this mean for me?" in one short sentence, next to a picture: an area colour, three dots for how sure it is, a dot on a line for where a person stands among 100 people.
- **No genetic terms on the surface.** Terms such as genotype, percentile, or read depth stay in the details and the reading guide.
- **One loud element.** The indigo block at the top is the only bold element. Its signature is your own letters: up to ten positions behind everyday results, two letters each (one from each parent) in the four base colours, each opening its result. The helix stands in when a file has too few such letters or the PDF hides genotypes. Everything below is calm: sections sit on the page, separated by a hairline, and tinted fields stay only where colour carries meaning (life areas, ancestry, notes).
- **Medical results stay opt-in.** A calm note says they are hidden, are not a diagnosis, and that only a lab test confirms them.

## Plain labels

| Instead of | The app says |
|---|---|
| High, moderate, or low confidence | Well proven, Likely, Just a hint (three, two, or one dot) |
| Percentile 80 | 80 of 100 people are below you |
| Recommendations by category | Your next steps: now, at your next doctor's visit, regularly, if it applies to you, every day |
| Chapters as the entry point | Eight areas of life |
| Reads and coverage of a CRAM | Places checked, how often each was read, gaps filled, values confirmed |

## Tokens

All colours are tokens at the top of `src/style.css`, in a light and a dark set. `tests/contrast.test.mjs` checks 4.5:1 for every text and background pair, including each area's ink on its tint and the hero text on indigo.

| Token | Light | Use |
|---|---|---|
| `--accent`, `--hero` | `#1f3a8a` indigo | Brand, links, the top block, the dot on the comparison line |
| `--sun` | `#ffd166` | The question button, the example badge, the spot on the helix |
| `--ink` | `#17181c` | Text |
| `--bg` | `#ffffff` | Page |

| Area | Tint | Ink |
|---|---|---|
| Food and drink | `#fff1e3` | `#9a4600` |
| Heart and circulation | `#ffe5ea` | `#a3122f` |
| Sleep and mind | `#e6e8ff` | `#2f3aa6` |
| Exercise and body | `#dcf5ee` | `#0b6352` |
| Medicines | `#e2efff` | `#0d4fa3` |
| Looks and senses | `#f4e9ff` | `#6b2fa0` |
| Origins | `#f6ecd6` | `#6f5200` |
| Health | `#eef1f4` | `#3d4a5c` |

An element with `data-area` gets `--tint` and `--tone` for its area. Tint and ink of an area are used together and nowhere else.

**Type.** [Figtree](https://github.com/erikdkennedy/figtree) in five weights (400 to 800), bundled in `fonts/` under the SIL Open Font License, used by the app and the PDF. Base size 15 px. Headings are extra bold with tight tracking.

**Shape.** Rounded corners by hierarchy: 28 px for the top block, 22 px for area cards, pills for chips and buttons. No shadows on cards.

## Overview page

`src/overview.tsx`, in this order:

1. **Top block.** The title, one counting sentence ("13 results in 7 areas of life, 2 suggestions for you"), the question field with suggested questions, and the strip of your own letters.
2. **Medical note**, when medical results are hidden.
3. **Most important first.** The five highest-ranked results, each with its area, sureness, a comparison line for scores, and the step it leads to.
4. **Your areas of life.** One card per area with results. Results not already shown at the top come first. The card shows the step that follows from its own results. *See all* opens the area's list; the medicines card opens the medicine pass.
5. **Your next steps**, grouped by when, each with *Because:* and links to the results behind it.
6. **Where you stand compared to others.** The most unusual scores as dots on a line.
7. **How sure is this?** The three sureness levels with their counts.

The ranking and the steps come from the core, see [insights-plan.md](insights-plan.md).

## PDF

`report/report.typ` opens with the same content:

- **Page 1.** The indigo block with the strip of your own letters (the helix when genotypes are hidden), three results per column, and the note that the report is not a diagnosis.
- **Following pages.** The area cards, the next steps, the comparison lines, and the sureness legend.

The full report then continues with the reading guide (with the text every score shares), a one-page contents list, and the chapters. Each result with an answer has a card that never breaks across pages (the evidence scale in its top line, the plain-language rows below), a score a compact card with its range; topics without a result, hidden medical topics and sections without a rule are listed once at the end of each chapter. Headings stay with what follows, chapters without a shown result share a page, and the running header names the current chapter. The technical part of every card sits in the appendix "Technical details" in two columns, linked both ways. The variant index runs in three columns. The short report goes straight to the data overview and the chapters with results. The medicine pass (`report/pass.typ`) use the same font and colours.
