# Implementation and test status

Roots Local is a web app. The macOS desktop app (v0.2.0) was retired on 2026-11-15; its verification history is in the git log up to commit `d654f65`.

| Check | Result |
|---|---|
| Rust core and PDF renderer | 52 tests (30 unit, 22 integration) including PDF content checks across 16 language, length, and privacy combinations, rendered with the same Typst crate and fonts as the browser |
| Web ↔ native parity | `scripts/parity.mjs`: the analysis model from the shipped WebAssembly is byte-identical to the native core; full report EN and DE, summary report, and medicine pass have identical text |
| 0.2.0 ↔ 0.3.0 | Model JSON for the synthetic fixture byte-identical in EN and DE; PDF text identical on all pages except the version number |
| Privacy suite | `e2e/privacy.spec.ts`, 8 runs: Chromium, WebKit, iPhone 15 and Pixel 7 emulation, each online and offline |
| CRAM in the browser | `e2e/cram.spec.ts`: synthetic CRAM, FASTA, and `.fai` decoded in the worker with and without the `.crai` index, opened from the Data sources card, together with raw data in one picker, and by multi-file drop, in all four configurations without any request |
| Python | 5 tests for the GWAS importer and Haplogrep helper |

## Verification log

**2026-12-12, clear results release.** The ancestry release above was merged but failed CI and never went live: 40 bootstrap refits needed over 90 s in WebKit on the runner, and 480 CRAM queries over 30 s. The range now comes from the Fisher information (about 20 ms for a full chip file instead of 4.3 s natively), recalibrated with `build_ancestry.py calibrate 300`: largest error per person on average 2.0 points for the world set (scale 0.85), 13.7 for Europe (2.3), 10.8 for Africa (2.1), 11.1 for East Asia (2.05) and 17.0 for South Asia (2.9); for people from one part only the split was again shown and right in all 48 cases per region. CRAM queries are grouped over 2 Mb gaps (42 instead of 480). The example now covers all 72 rules (121,051 rows). Rust: 30 unit and 22 integration tests passed. Unit tests: 13 passed. Parity: 5 identical comparisons. `scripts/verify_pdf.py` passed in German (54 pages, before 195) and English (52 pages). Playwright in Chromium, WebKit, iPhone and Android: 97 passed, 15 skipped. The phone overview budget is now ten screens, because the example has a result for every rule.

**2026-12-12, ancestry release.** Rust: 30 unit and 22 integration tests passed. New in `ancestry.rs`: the estimate reaches the likelihood optimum for three close groups (gradient check), every part of all four world regions is found by its split, and the data check covers the regional sets. `build_ancestry.py calibrate` simulated 300 people per set with half of the markers read: largest error per person on average 1.9 points for the world set (20,000 markers, scale 1.1), 14.8 for Europe, 11.8 for Africa, 11.7 for East Asia and 16.9 for South Asia (10,000 markers each, scale 2.4 to 3.2). The previous EM stopped after 200 to 300 steps far from the optimum for similar groups (for example 64 % instead of 96 %), which the old figures included. Unit tests: 13 passed. Parity: 5 identical comparisons. Playwright in Chromium, WebKit, iPhone and Android: 97 passed, 15 skipped. The PDF keeps the file check and the ancestry card with its split on page 2, checked by eye in German.

**2026-12-12, insights release.** Rust: 29 unit and 22 integration tests passed, including the medicine pass on one page with full starter coverage in both languages, and `ancestry.rs` with a new test that the Europe split finds the right region (5 tests). `scripts/calibrate_ancestry.py` simulated 300 people for the world set (4,260 markers, half read): the largest error per person was 5.0 points on average, the plain bootstrap range covered 48 %, with scale 1.5 it covers 92 %. For the Europe set (2,586 markers) the error was 16.7 points and the scale 2.2; the split is therefore shown only when its range is narrower than 60 points. Unit tests: 13 passed. Parity: 5 identical comparisons. Playwright in Chromium, WebKit, iPhone and Android: 97 passed, 15 skipped; the new audit test covers file check, ancestry, search, medicine pass QR and couple check. Preview `01c1a45d` and the custom domain (deployment `309facb8`): 94 passed, 18 skipped each. CI gave the full PDF download and CRAM decoding without an index more time after two timeouts on the shared runner. `scripts/verify_pdf.py` now checks the three columns and the file and ancestry page.

**2026-12-11, full reading: ancestry, diversity, catalog 1.9.0.** Rust: 22 unit and 22 integration tests passed. New: `genome.rs` (5 tests: run detection, gap and heterozygous breaks, thresholds, too few calls) and `ancestry.rs` (4 tests: data consistency, EM recovers a known mixture, each reference group is found from its most likely genotypes, small files stay unresolved). A simulation from the reference frequencies gave 94–99 % for pure groups and mixtures within about 5 points (50/50 Europe/East Asia: 48/46). The synthetic example now holds the seven new rule markers and 400 synthetic ancestry markers; all provider layouts give identical findings. Unit tests: 13 passed. Parity: 5 identical comparisons. Playwright in Chromium, WebKit, iPhone and Android: 93 passed, 15 skipped. The German PDF (with medical content) has 134 pages and 17 chapters and contains the ancestry, diversity, NAT2 and HbS results.

**2026-12-11, full reading release.** Build `45d275338e8e8902`: preview `98a6d338` and the custom domain each 90 passed, 18 skipped; all 27 files matched the checksums. One CI run of #25 timed out on the WebKit offline PDF preview; the same test passed 8 of 8 locally and on the rerun.

**2026-12-11, life overview release.** Branch `claude/fervent-hopper-wao5m8` in all four profiles locally, then on preview `57170836` (90 passed, 18 skipped) and on the custom domain (45 passed, 18 skipped). Headers and 26 of 27 asset checksums matched; see the edge cache incident in [deployment](deployment.md).

**2026-12-11, life overview, next steps, whole-genome genotypes.** The core ranks personal results by how sure and how unusual they are and links them to 27 plain actions in `catalog/actions.json` (`overview.rs`, 4 tests: every rule with a tip leads to a step, every score trigger exists, every action has an English text). A CRAM now yields genotypes (Phred-scaled genotype quality, at least 8 reads and quality 20) at catalog markers and score variants; they fill gaps in the raw data, a disagreeing raw call wins (`cram.rs`, 2 new tests). Rust: 13 unit and 22 integration tests passed. Parity: 5 identical comparisons. Unit tests: 13 passed, with the contrast test extended to the eight life-area colour pairs, the hero and the sun accent. Playwright in Chromium (20 passed, 7 skipped) and Pixel 7 emulation (18 passed, 9 skipped) with the preinstalled Chromium; WebKit and iPhone were not run in this environment.

**2026-12-05, CRAM checklist.** `roots-core` checks that a FASTA without `.fai` is indexed on the fly with the same counts. `e2e/cram.spec.ts` adds a CRAM-alone → raw data → FASTA sequence over three selections. Locally 93 passed and 15 skipped; on the preview and the custom domain 64 passed and 12 skipped.

**2026-12-05, several files and CRAM index.** `roots-core` checks that indexed and full CRAM reads give the same depth and bases. `tests/files.test.mjs` covers how a selection is sorted (unit tests: 13 passed). The full Playwright suite passed locally (89 passed, 15 skipped), and the privacy, CRAM, score, and layout suites passed on the preview and on the custom domain (60 passed, 12 skipped each).

**2026-11-27, icons, PDF palette, overview overlap.** `e2e/layout.spec.ts` gained a check that the ask card and the radar never overlap and the ask card stays wider than 320 px at 1000 to 1700 px, with and without the inspector. Unit tests passed 10 cases; Playwright passed per project in Chromium (21), WebKit (19), iPhone (18), and Android (19), with intentional skips. Against production, the privacy, score, and layout suites passed in all four profiles.

**2026-11-27, UI/UX review.** 28 Rust tests and parity (5 identical comparisons) passed. `npm run test:unit` passed 10 cases, including the new `tests/contrast.test.mjs`, which checks WCAG AA (4.5:1) for every text and background token pair in the light and dark scheme and now runs in CI. The new `e2e/layout.spec.ts` covers the overview figures at 1440×900 and on iPhone 15, inline search highlights, number format per language, single appearance of each conclusion and consistent counts, folded empty chapter topics, the phone layout (language below the intro, nothing under the dock, overview under five screen heights, chromosome list with 44 px targets, marker blocks, Data sources in the menu), source links and the inspector width, medical titles in the variant index only after opt-in, and visible keyboard focus. `e2e/audit.spec.ts` now expects German for a German browser and English for an English one. Playwright passed per project in Chromium (19), WebKit (17), iPhone (18), and Android (19), with intentional skips.

**2026-11-20, built-in genetic scores.** 150 GWAS Catalog traits (30,206 loci, 41,557 variants with strand-checked effect alleles; 114 traits carry the medical flag). 28 Rust tests passed, including a test that a file with every score-raising allele lands at the 99th percentile and the opposite file at the 1st on GRCh37 and GRCh38. A synthetic file drawn from the allele frequencies (`fixtures/synthetic-scores.csv`, `scripts/make_score_fixture.py`) gave z-scores with mean 0.12 and standard deviation 1.0 across 148 scores, as expected for a random person. Effect directions matched known biology for APOE ε2 and PCSK9 R46L (lower LDL), APOE ε4 (Alzheimer's disease), ABCG2 Q141K (urate), and the TCF7L2 risk allele (type 2 diabetes). `e2e/scores.spec.ts` checks the overview block, the percentile in the detail view, and the medical opt-in. Playwright passed per project in Chromium (11), WebKit (9), iPhone (10), and Android (11). Parity reported identical web and native output.

**2026-11-20, catalog 1.7.0.** 25 Rust tests passed; the new `every_effect_rule_counts_copies_on_both_builds` checks zero, one, and two copies for all single-marker effect rules on GRCh37 and GRCh38. Every rule string has an English translation. `tests/search.test.mjs` passed 8 cases. Parity reported identical web and native output for all five comparisons. The catalog passed 12 of 12 benchmark cases. Playwright passed per project in Chromium (10), WebKit (8), iPhone (9), and Android (10).

**2026-11-20, branch `web/info-and-search`.** 24 Rust tests passed, including identical findings for the synthetic profile in five provider layouts, the confirmed-build path, and zero, one, and two copies for each catalog 1.6.0 rule on GRCh37 and GRCh38. `tests/search.test.mjs` passed 7 cases (accents, typos, everyday words, rsIDs, abstention). `scripts/parity.mjs` reported identical web and native output. `scripts/interpretation-benchmark.mjs` passed 12 of 12 catalog cases; the Claude comparison (`--claude`) is implemented but has not run, because it needs an API key and spends money. The Playwright suites passed in Chromium (10), WebKit (8), iPhone (9), and Pixel (10); running all four projects in one invocation can lose the local preview server near the end, which is a test-infrastructure issue, not an app failure.


### November 17 audit release

The final app build `5f542a72add2736f` passed 28 browser checks on the custom domain after the Cloudflare response-header fix. Desktop Chromium, desktop WebKit, iPhone 15 emulation and Pixel 7 emulation each passed the checked online and offline workflows with synthetic data. The local suite passed 31 cases and had five intentional browser-specific skips. It also exercised retry during offline cache setup and a waiting update that preserves a second active tab. Native Rust (22), Python (5) and WebAssembly/native parity comparisons (5) passed. The dense one-page medicine pass was inspected visually in both languages.

```sh
ROOTS_BASE_URL=https://rootslocal.maximilianauer.at \
ROOTS_TEST_PYTHON=/path/to/python-with-pypdf \
npm run test:e2e -- --grep-invert 'retries a failed|a waiting update'
```

The online workflows recorded zero cross-origin requests from startup and zero requests after startup was ready. Browser storage held the language choice and static program files. Chromium and Pixel reloaded offline before importing the synthetic file. WebKit remained in its open tab and used the built-in synthetic profile offline because its Playwright emulation does not support offline reload and file selection. PDF preview, pagination and export worked in each environment. Physical device testing, a manual screen reader test and independent clinical validation remain open. See [the audit verification record](audit/verification.md) for the comparison against a local language model and the accessibility and performance checks.

**2026-11-17, inherited deployment.** The Pages project `rootslocal` already serves build `6b1a0dd0be00d2c1` at [rootslocal.pages.dev](https://rootslocal.pages.dev/), deployment `a2cab228`. The planned custom domain has no DNS response. On the existing deployment, 10 of 12 browser checks passed. The offline cases in Desktop Chromium and Pixel emulation failed while waiting for the service worker to take control. Chromium reported a network failure during `Cache.addAll()`. The Pages endpoint also sends Cloudflare's `NEL` and `Report-To` headers.

**2026-11-17, local release candidate.** Rebuilt both WebAssembly modules. Their SHA-256 hashes matched the previous deployment. Repeated the frontend build with the same toolchain and got matching output checksums. Rust 1.99.1, wasm-bindgen 0.2.100, Binaryen 133 and Node.js 23.11.0 were used for the local build. Rust tests (21), Python tests (5) and parity checks (5) passed. The Chromium and Pixel regression injects a connection reset during precaching and verifies that the failed asset is requested again and the offline cache then activates. The release candidate remains local pending approval of the production destination.

- Build `9697c896d2e990f2` passed all 12 browser checks against local Cloudflare Pages emulation with the production `_headers`. In first-visit testing, WebKit sometimes activates the worker without attaching it to the initial page. The suite waits for activation and reloads while online if a controller is missing. The WebKit offline tests still use the built-in synthetic profile because Playwright's offline emulation blocks file selection and reloads.
- The portfolio preview includes the fourth card, the bilingual detail page and the Roots Local privacy section. The English and German links and images were checked at 390 and 1280 pixels. All three prior project cards matched production.
- Still open for release: verify the custom domain and its Cloudflare response headers, test with physical iPhone and Android devices, and confirm the regulatory status of the medicine-pass feature for its intended use.

**2026-11-17, live Pages host.** Deployment [a5538be3](https://a5538be3.rootslocal.pages.dev/) serves build `9697c896d2e990f2` on `rootslocal.pages.dev`. All 12 live browser tests passed, and the 28 public assets matched the build checksums. The response includes CSP, HSTS, COOP, COEP and CORP. Cloudflare continues to send `NEL` and `Report-To` on this hostname. The custom domain is attached in Pages and still needs its CNAME in the DNS zone.

**2026-11-17, production domain and portfolio.** The custom domain redirects HTTP to HTTPS and serves app deployment [c95d1886](https://c95d1886.rootslocal.pages.dev/). All 12 live browser checks passed again after the Cloudflare response fixes. The 28 public app files match the build checksums, and the [deployment notes](deployment.md) list the verified security headers. The portfolio deployment [7e29e27d](https://7e29e27d.maximilianauer.pages.dev/) was verified on its production aliases. Physical device and regulatory checks remain open.

**2026-11-15, branch `web/local-only`, MacBook Air M4, macOS 15.6.1.**

- `cargo test -p roots-core -p roots-pdf` with `ROOTS_TEST_PYTHON`: 21 passed.
- `npm run build:wasm && npm run build`: analysis module 1.06 MB (337 KB Brotli), PDF module 21.95 MB (6.4 MB Brotli), below the 25 MiB Cloudflare Pages file limit.
- `npm run test:parity`: all five comparisons identical.
- `npm run test:e2e`: 12 passed. The privacy test proves that the recorder sees the worker's requests (both engines appear during start-up), that no request follows start-up, that no request goes to another origin, and that only `roots-local-language` is stored. Full reports in both languages from the browser pass `scripts/verify_pdf.py` (17 chapters, 76 sections).
- WebKit limits in Playwright: its offline emulation cannot reload a page and also blocks reading picked files, so the WebKit offline run keeps the loaded page and analyzes the built-in example. Chromium and Pixel run the cold offline start with the real file. Screenshot captures inject a style that WebKit reports as a CSP violation; that is Playwright, not the app.

### Performance

A synthetic file with 700,015 rows (24.6 MB CSV), production build:

| Browser | Engines ready | Import 700k rows | PDF export |
|---|---|---|---|
| Chromium, desktop | 79 ms analysis, 166 ms PDF | 0.33 s | 0.25 s |
| Chromium, Pixel 7 emulation, CPU 4× slower | 71 ms, 151 ms | 0.85 s | – |
| WebKit, desktop | 189 ms, 280 ms | 0.80 s | – |
| WebKit, iPhone 15 emulation | 192 ms, 281 ms | 0.80 s | – |

Peak WebAssembly memory after the 700k import and a PDF export: 98 MiB analysis, 38 MiB PDF engine. Times are with files served from localhost; the first visit additionally downloads about 9 MB compressed. A measurement on a physical iPhone is still open.

**Open:**

| Step | Waiting for |
|---|---|
| Physical iPhone and Android phone | A person with the devices, after deployment |
| Provider data validation | An authorized MyHeritage tabular export and a WGS CRAM with its matching indexed FASTA |
| Further inference validation | Assay benchmarks, known pedigrees, validated clinical diplotype and copy-number references, and suitable risk calibration data |

Tests use synthetic genotype data. The repository contains no personal DNA files.

### 2026-11-20: interpretation benchmark, pasted chat reply

`--export` prompt answered in a free chat (model not recorded), scored with `--answers`: 10/12, catalog 12/12. Both misses are APOE: the reply classed the unphased double heterozygote and the missing rs7412 as `marker_copies` while stating that the APOE type stays open. The catalog withholds any APOE conclusion (`unresolved`). The calls matched in all 12 cases.
