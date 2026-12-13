# Plan: easy start, calmer design, PDF summary

Status: done, December 13, 2026.

## 1. Start page: one place for every file

Today the start page is a large card with three promises, a heading, a paragraph listing providers, two buttons, a guide and a large empty mark. Dropping files works anywhere, but nothing says so.

New start page, top to bottom:

1. Headline and one sentence: what Roots Local does and that the file stays on the device.
2. One drop area: "Drop your file here" with the button "Open DNA file". The whole area is clickable. It accepts raw data (TXT, CSV, ZIP) from every supported provider and, together or later, CRAM with FASTA and the indexes. Below the button, the providers as plain words and one line for whole-genome files.
3. One line below the area: "No file yet? View example" and the collapsed guide "How to get your raw data".
4. The three promises as one quiet row: runs in this browser, with sources and PDF, not a diagnosis (more).

The large mark goes away. Above the button sit ten empty letter slots; while a file is over the page (or the pointer over the area) they fill in the four base colours. It is the page's one moving element and answers what the person does.

## 2. Calmer app

- The note about hidden medical results is a quiet outlined line instead of a tinted card.
- Sidebar in three groups by what people want: Results (overview, chapters, medicine pass, PDF report), Your data (data sources), For experts (atlas, variants).
- No change to results, wording of results, or the order of the overview.

## 3. PDF: everything on a few pages, each with a link

A new chapter "All results at a glance" right after the contents (and at the start of the short report): every result that the report shows, grouped by chapter. Each row: the result's title as a link to its detailed card, the result in a few words, the evidence dots, and the page number. Scores sit in their own compact group. Chapter titles link to their chapters. Topics without a result and hidden medical topics are counted below the list.

## 4. Medicine pass QR code

The QR code held the pass as plain text, so phone cameras offered a web search. It now holds `https://rootslocal.maximilianauer.at/#pass=…`: the pass sits after `#`, which a browser never sends to a server, and the page shows it on its own without loading DNA data.

## Checks

- Unit, Rust, parity, Playwright on Chromium, Android, WebKit and iPhone; `scripts/verify_pdf.py` in both languages.
- Every link in the new summary resolves to a label in the PDF (Typst fails the build on a missing label).
- Phone layout budget unchanged or smaller.
