# Web deployment and maintenance

Roots Local v0.3.0 is a static web app. The browser reads local inputs and runs the Rust analysis and Typst PDF engines in WebAssembly. The repository retains desktop history through the v0.2.0 release.

## December 13, 2026 PDF: whole result cards, technical details appendix, summary in colour

[Production](https://rootslocal.maximilianauer.at/) serves build `18b3ce385080f4fc` from `14926ae` ([gitmaximilian/roots-local#42](https://github.com/gitmaximilian/roots-local/pull/42)) via Pages deployment [b69b6c1a](https://b69b6c1a.rootslocal.pages.dev/). It is the `roots-local-web` artifact of the main CI run, deployed unchanged. Preview [31feae66](https://31feae66.rootslocal.pages.dev/) passed 106 end-to-end tests (18 skipped). Production passed 105; the WebKit test "no request after start-up" failed right after the switch and passed on rerun. All 26 files of `SHA256SUMS` matched the live site.

Rollback target: build `617a1de3f15ab488` ([f350c98f](https://f350c98f.rootslocal.pages.dev/)).

- Result cards never break across pages; headings stay with what follows; chapters without a shown result share a page; the running header names the chapter. [Plan](pdf-polish-plan.md)
- The technical part of every card moved to the appendix "Technical details", linked both ways.
- "All results at a glance" shows the life-area colour, yellow rows with the next step, the dose note for medicines and the score position.
- `roots_pdf::layout_problems` with the test `pdf_cards_and_headings_stay_whole` guards the page flow.
- The pull request's Safari job failed once in the iPhone CRAM test and passed on rerun; the change does not touch the app code.

## December 13, 2026 easy start: one drop area, working pass QR code, every result at a glance in the PDF

[Production](https://rootslocal.maximilianauer.at/) serves build `617a1de3f15ab488` from `0e1bf97` ([gitmaximilian/roots-local#39](https://github.com/gitmaximilian/roots-local/pull/39), [gitmaximilian/roots-local#40](https://github.com/gitmaximilian/roots-local/pull/40)) via Pages deployment [f350c98f](https://f350c98f.rootslocal.pages.dev/). It is the `roots-local-web` artifact of the main CI run, deployed unchanged. Preview [a56f97f5](https://a56f97f5.rootslocal.pages.dev/) passed 106 end-to-end tests (18 skipped); `/version.txt` stayed on the new build for five minutes and all 27 files of `SHA256SUMS` matched the live site.

Rollback target: build `860b1eded676386c` ([0f2990cf](https://0f2990cf.rootslocal.pages.dev/)).

- The medicine pass QR code opens `rootslocal.maximilianauer.at/#pass=…` instead of holding plain text, which phone cameras sent to a web search.
- Start page with one drop area; sidebar in three groups; "All results at a glance" in the PDF. [Plan](simple-start-plan.md)
- The first main CI run failed once in the parity step (analysis model different) and passed on rerun with the same commit; local runs and the pull request run were identical. `scripts/parity.mjs` now prints where the two models part, so a repeat can be traced.

## December 13, 2026 catalog 2.0.0: new rules, medicine types from several genes, own context

[Production](https://rootslocal.maximilianauer.at/) served build `860b1eded676386c` from `a59fb5a` ([gitmaximilian/roots-local#37](https://github.com/gitmaximilian/roots-local/pull/37)) via Pages deployment [0f2990cf](https://0f2990cf.rootslocal.pages.dev/). It is the `roots-local-web` artifact of the main CI run, deployed unchanged. Preview [f17e2674](https://f17e2674.rootslocal.pages.dev/) and production each passed 102 end-to-end tests (18 skipped); `/version.txt` stayed on the new build for five minutes and all 27 files of `SHA256SUMS` matched the live site.

Rollback target: build `603b7487b9275d67` ([716317d1](https://716317d1.rootslocal.pages.dev/)).

- Catalog 2.0.0: AB0 blood group, G6PD, APOL1, AR and IFNL3; DPYD activity score, CYP3A5 *3/*6 and warfarin sensitivity from VKORC1 and CYP2C9. [Catalogs](catalogs.md)
- Optional details about the reader move fitting steps first, in the app and the PDF; they stay in the session's memory.
- One evidence scale file for the app and the PDF.
- The portfolio page names the new results (Pages deployment [560560ad](https://560560ad.maximilianauer.pages.dev/), backup `before-rootslocal-context-2026-12-13`); the TranslateOCR 301 redirect still answers.

## December 13, 2026 lineage release: maternal and paternal line, six world groups, chromosome painting, ancestry-matched scores

[Production](https://rootslocal.maximilianauer.at/) served build `603b7487b9275d67` from `ce64107` ([gitmaximilian/roots-local#35](https://github.com/gitmaximilian/roots-local/pull/35)) via Pages deployment [716317d1](https://716317d1.rootslocal.pages.dev/). It is the `roots-local-web` artifact of the main CI run [49101444606](https://github.com/gitmaximilian/roots-local/actions/runs/49101444606), deployed unchanged. Preview [278dabd8](https://278dabd8.rootslocal.pages.dev/) and the custom domain each passed 98 tests; all 27 served files matched the artifact's `SHA256SUMS`, and `/version.txt` reported the build for five minutes first. The portfolio is unchanged: its text names no number of regions.

Rollback target: build `5dacb3f9b9a62228` ([f32faab3](https://f32faab3.rootslocal.pages.dev/)).

- The WebAssembly core grew to 16.0 MB (4.3 MB with Brotli) with the haplogroup trees (1.7 MB) and the score reference frequencies (1.8 MB).

## December 13, 2026 PDF worker: the build CI tested is the build that is live

[Production](https://rootslocal.maximilianauer.at/) served build `5dacb3f9b9a62228` from `4380cfb` ([gitmaximilian/roots-local#33](https://github.com/gitmaximilian/roots-local/pull/33)) via Pages deployment [f32faab3](https://f32faab3.rootslocal.pages.dev/). It is the `roots-local-web` artifact of the main CI run [49053395340](https://github.com/gitmaximilian/roots-local/actions/runs/49053395340), deployed unchanged: a build on macOS gives different WebAssembly bytes than the Linux build, even with the same Rust 1.100.1, so from now on the CI artifact is what goes live. That run passed 52 tests in Chrome and Android on Linux and 49 in Safari and iPhone on macOS. Preview [b86a90c7](https://b86a90c7.rootslocal.pages.dev/) and the custom domain each passed 98 tests with 16 skipped; all 26 served files matched the artifact's `SHA256SUMS`, and `/version.txt` reported the build for five minutes first. A local build of the same commit (`57ac42791bd9c9a8`, deployment 37897643) was live for twenty minutes before and passed the same 98 tests. The portfolio is unchanged.

Rollback target: build `9eb8b897c1a17bc0` ([74dd47b4](https://74dd47b4.rootslocal.pages.dev/)).

- The PDF engine runs in a worker of its own. When it faults or fails to start, the page replaces the worker and renders again, up to two times.
- WebKit's Linux build faulted in about one WebAssembly run in four on CI since the larger engines of December 11, in both engines and at random points. It did so with or without memory reserved up front, an MVP-only build, fast memory or the optimizing JIT; macOS WebKit passed 40 of 40 on CI and locally. Safari and iPhone tests now run on macOS.
- Every failing end-to-end test writes the page and worker console next to its snapshot.

## December 12, 2026 clear results: provider guide, your own letters, a report a third as long

[Production](https://rootslocal.maximilianauer.at/) serves build `9eb8b897c1a17bc0` from `7a52db9` ([gitmaximilian/roots-local#31](https://github.com/gitmaximilian/roots-local/pull/31)) via Pages deployment [74dd47b4](https://74dd47b4.rootslocal.pages.dev/). Preview [ab57faa3](https://ab57faa3.rootslocal.pages.dev/) passed 93 tests in all four profiles; the one failure, the iPhone height budget, measured before the fonts had loaded and passed five times in a row once the test waited for them. The custom domain passed 94 tests with 18 skipped, all 26 served files matched `SHA256SUMS` (`index.html` through `/`, `_headers` locally), and `/version.txt` reported the new build for five minutes before the tests ran. Portfolio deployment [cd270654](https://cd270654.maximilianauer.pages.dev/) (rollback: fd0112d5) adds the new screenshots and texts; backup `before-rootslocal-clear-2026-12-12/`.

Rollback target: build `89bfcd0fbf24d117` ([309facb8](https://309facb8.rootslocal.pages.dev/)).

- Data sources page in three parts (your DNA file, whole-genome data, family) with a guide per provider; expert tools sit under "For experts".
- Overview and PDF cover open with your own letters at ten positions; phones show shorter area cards and three results per column.
- Ancestry ranges come from the Fisher information instead of 40 bootstrap fits: a chip file takes about 20 ms instead of 4.3 s. Indexed CRAM files merge positions closer than 2 Mb into one query (42 instead of 480).
- The full German PDF has 54 pages instead of 195: compact score cards, one shared note for all scores, chapter lists for missing and hidden topics.

## December 12, 2026 insights: file check, ancestry map, medicine pass, couple check, everything in the PDF

[Production](https://rootslocal.maximilianauer.at/) serves build `89bfcd0fbf24d117` from `0c3bf70` ([gitmaximilian/roots-local#27](https://github.com/gitmaximilian/roots-local/pull/27)) via Pages deployment [309facb8](https://309facb8.rootslocal.pages.dev/). Preview [01c1a45d](https://01c1a45d.rootslocal.pages.dev/) passed 94 tests with 18 skipped in all four profiles, and so did the custom domain; all 27 files matched `SHA256SUMS` (`index.html` through `/`, `_headers` locally). `/version.txt` reported the new build for five minutes before any asset was fetched on the custom domain. Portfolio deployment [fd0112d5](https://fd0112d5.maximilianauer.pages.dev/) (rollback: d8ccbff9) adds the new screenshots and texts; backup `before-rootslocal-insights-2026-12-11/`.

Rollback target: build `45d275338e8e8902` ([3d58ae7a](https://3d58ae7a.rootslocal.pages.dev/)).

- File check with karyogram, three columns (act, good to know, curiosity), search and filters, evidence scale per result.
- Ancestry from 4,260 world and 2,586 Europe markers with a range calibrated by simulation, bars and a dot map; whole-genome CRAM files read every ancestry marker.
- Medicine pass with one row per gene, levels and a QR code; couple check as Punnett squares.
- The full PDF report shows all of these. [Plan](full-reading-plan.md) · [Catalogs](catalogs.md)
- The Ensembl responses used to build the reference set were lost with a temporary folder; `catalog/ancestry.json` is kept in the repository, and `scripts/build_ancestry.py` rebuilds it from fresh responses.

## December 11, 2026 full reading: ancestry, diversity, catalog 1.9.0

[Production](https://rootslocal.maximilianauer.at/) serves build `45d275338e8e8902` from `028df82` ([gitmaximilian/roots-local#24](https://github.com/gitmaximilian/roots-local/pull/24), [gitmaximilian/roots-local#25](https://github.com/gitmaximilian/roots-local/pull/25)) via Pages deployment [3d58ae7a](https://3d58ae7a.rootslocal.pages.dev/). Preview [98a6d338](https://98a6d338.rootslocal.pages.dev/) and the custom domain each passed 90 tests with 18 skipped in all four profiles, and all 27 files matched `SHA256SUMS`. `/version.txt` reported the new build for five minutes before any asset was fetched on the custom domain.

Rollback targets: build `590dec0fc2cb92b8` ([1eb39fad](https://1eb39fad.rootslocal.pages.dev/)) has the same features, but Vienna cached the fallback page for one of its fonts, which breaks offline setup there. Build `e566343abb25fb2d` (`6318f04e`) has the same problem with `Figtree-Bold`. Before rolling back to either on the custom domain, prefer a fresh build of the older commit with new asset URLs.

- Own continental ancestry estimate, genetic diversity (runs of homozygosity), seven new rules including NAT2, and a genetic counselling step. [Catalogs](catalogs.md) · [Plan](full-reading-plan.md)
- Build `590dec0fc2cb92b8` was live briefly (`1eb39fad`); a checksum request reached an edge server that still had the previous build, so #25 moved all assets to 14-character hashes.

## December 11, 2026 life overview

Production served build `e566343abb25fb2d` from `main` after [gitmaximilian/roots-local#22](https://github.com/gitmaximilian/roots-local/pull/22) and [gitmaximilian/roots-local#23](https://github.com/gitmaximilian/roots-local/pull/23), via Pages deployment `6318f04e`. Preview deployment `57170836` passed 90 tests with 18 skipped in all four profiles; the custom domain passed 45 with 18 skipped. Rollback target: build `698fce9e131ffb93` ([75f731a0](https://75f731a0.rootslocal.pages.dev/)).

- Overview by areas of life with the most important results, next steps, and comparison lines; new colours and the Figtree font. [Design](design.md)
- 27 actions in `catalog/actions.json` link results to next steps. [Plan](insights-plan.md)
- A CRAM yields genotypes that fill gaps in the raw data.
- The PDF opens with the same overview.

### Edge cache incident

Requesting a new build's hashed asset URLs on the custom domain before the deployment was live made Pages answer with the app's fallback HTML. Because `_headers` marks `/assets/*` immutable for a year, one edge location (Vienna) kept that HTML for `Figtree-Bold-*.ttf`. The OAuth token used for deploys has no cache-purge permission. Fix: [gitmaximilian/roots-local#23](https://github.com/gitmaximilian/roots-local/pull/23) changed the hash length so every asset gets a new URL, and the next release uses 12-character hashes for the same reason. Rule: never fetch a new build's asset URLs on the custom domain until `/version.txt` reports that build. Verify new builds on the `*.rootslocal.pages.dev` deployment URL first.

## November 27, 2026 UI/UX review release

[Production](https://rootslocal.maximilianauer.at/) serves build `698fce9e131ffb93` from [`938da76`](https://github.com/gitmaximilian/roots-local/commit/938da76) ([gitmaximilian/roots-local#20](https://github.com/gitmaximilian/roots-local/pull/20)) via [Pages deployment 75f731a0](https://75f731a0.rootslocal.pages.dev/). Rollback target: build `3cb294599ad1559a` ([01f3f771](https://01f3f771.rootslocal.pages.dev/)).

Changes in this release (catalog 1.8.0):

- Every finding opens with the result in one plain sentence, followed by what it is about, what it means for you, how common the result is, background, and what you can do.
- *Your recommendations* collects result-specific tips by area at the top of the overview and the PDF.
- All 150 scores are explained one by one.
- A reading guide explains the genetic terms.

Verification:

- On the custom domain all 27 served files matched `SHA256SUMS`.
- The privacy, CRAM, score, and layout suites passed in all four profiles: 63 passed and 12 skipped. The WebKit offline test passed on two reruns after one flaky failure.
- The portfolio was not changed.

Previous release: [Production](https://rootslocal.maximilianauer.at/) serves build `6263a07f088443e5` from [`006e99b`](https://github.com/gitmaximilian/roots-local/commit/006e99b) ([gitmaximilian/roots-local#13](https://github.com/gitmaximilian/roots-local/pull/13)) via [Pages deployment 874a66aa](https://874a66aa.rootslocal.pages.dev/). Rollback target: build `6a9bb47f0b0f4675` ([57aed64e](https://57aed64e.rootslocal.pages.dev/)). Changes: *Open DNA file* and drag and drop take several files and sort them into the raw data file and a CRAM set; CRAM coverage reads only the regions around catalog markers when the `.crai` index is supplied. The preview [ad4bae5a](https://ad4bae5a.rootslocal.pages.dev/) passed the privacy, CRAM, score, and layout suites before production. On the custom domain all 27 served files matched `SHA256SUMS`, and the same suites passed in Chromium, WebKit, iPhone, and Android emulation (60 passed, 12 skipped). The portfolio was not changed.

Previous release: [Production](https://rootslocal.maximilianauer.at/) serves build `6a9bb47f0b0f4675` from [`83cc16c`](https://github.com/gitmaximilian/roots-local/commit/83cc16c) ([gitmaximilian/roots-local#10](https://github.com/gitmaximilian/roots-local/pull/10)) via [Pages deployment 57aed64e](https://57aed64e.rootslocal.pages.dev/). Rollback target: build `8cefb11b9191b1b7` ([a036ec64](https://a036ec64.rootslocal.pages.dev/)). Changes: blue Sequence app icons, manifest and theme colour; the PDF report uses the app's palette and status terms (Result, Study hint only, No result); the overview stacks the ask card and the radar by the width of the content column, so an open inspector no longer makes them overlap. The preview [7c2b73ae](https://7c2b73ae.rootslocal.pages.dev/) carried the same build. On the custom domain all 27 served files matched `SHA256SUMS` (`_headers` is not served; `index.html` is checked via `/`), and the privacy, score, and layout suites passed in Chromium, WebKit, iPhone, and Android emulation. Portfolio [deployment beabfea8](https://beabfea8.maximilianauer.pages.dev/) (rollback: [51c544a4](https://51c544a4.maximilianauer.pages.dev/), which another session published earlier the same day with Foliquo 0.20.0) replaces the Roots Local icon on the project page and is otherwise identical to 51c544a4; backup `before-rootslocal-icons-2026-11-27/`. 36 page checks passed on the apex, www, and pages.dev hosts.

Previous release: [Production](https://rootslocal.maximilianauer.at/) serves build `8cefb11b9191b1b7` from [`30fc2cb`](https://github.com/gitmaximilian/roots-local/commit/30fc2cb) ([gitmaximilian/roots-local#8](https://github.com/gitmaximilian/roots-local/pull/8)) via [Pages deployment a036ec64](https://a036ec64.rootslocal.pages.dev/). Rollback target: build `4ad9b4048f3163d2` ([4b6553d3](https://4b6553d3.rootslocal.pages.dev/)). Changes: the fixes, information architecture, phone layout, score ranges, and the "Sequence" visual identity from the design review; see the pull request. The preview [7b39ed5e](https://7b39ed5e.rootslocal.pages.dev/) passed the privacy, score, and CRAM suites in Chromium, WebKit, iPhone, and Android emulation before production. On the custom domain all 27 served files matched `SHA256SUMS`, and the privacy, score, CRAM, and layout suites passed in all four profiles (46 checks). Portfolio [deployment 62409ff2](https://62409ff2.maximilianauer.pages.dev/) (rollback: [494fb5a5](https://494fb5a5.maximilianauer.pages.dev/)) updates the Roots Local screenshots and the score wording; the portfolio backup is `before-rootslocal-ui-2026-11-27/`.

## November 20, 2026 genetic scores

[Production](https://rootslocal.maximilianauer.at/) serves build `4ad9b4048f3163d2` via [Pages deployment 4b6553d3](https://4b6553d3.rootslocal.pages.dev/), which also centers the nucleus radar on phones. Rollback target: build `59854745ba86fd84` ([b5b126a4](https://b5b126a4.rootslocal.pages.dev/)). Changes: built-in genetic scores for 150 traits from the GWAS Catalog, shown in the chapters, the detail view with an estimated percentile, an overview block of the most notable scores, search, and the PDF; the nucleus radar keeps curated rules only. The WebAssembly modules are now fetched with `cache: "no-store"` by the worker and the service worker, because Chromium's in-memory HTTP cache in private windows failed (`ERR_CACHE_WRITE_FAILURE`) on the 22 MB PDF module once the analysis module grew; offline use still comes from the service worker cache. The score data is parsed when the worker starts. All 27 served files matched `SHA256SUMS`, and the privacy, CRAM, and score suites passed on the custom domain in Chromium, WebKit, iPhone, and Android emulation (16 checks).

## November 20, 2026 catalog 1.7.0

[Production](https://rootslocal.maximilianauer.at/) serves build `59854745ba86fd84` from [`ee0ff27`](https://github.com/gitmaximilian/roots-local/commit/ee0ff27) via [Pages deployment b5b126a4](https://b5b126a4.rootslocal.pages.dev/). Rollback target: build `490a226187589e83` ([1a61d11e](https://1a61d11e.rootslocal.pages.dev/)). Changes: 32 new rules (catalog 1.7.0, 65 rules on 69 markers) and everyday search words for them. All 27 served files matched `SHA256SUMS` on the custom domain (`index.html` through `/`; `_headers` is configuration and not served). The privacy and CRAM suites passed there in Chromium, WebKit, iPhone, and Android emulation (12 checks). The source is on `main` through [gitmaximilian/roots-local#4](https://github.com/gitmaximilian/roots-local/pull/4) plus this release's pull request.

## November 20, 2026 provider-neutral release

[Production](https://rootslocal.maximilianauer.at/) serves build `490a226187589e83` from branch `web/info-and-search` via [Pages deployment 1a61d11e](https://1a61d11e.rootslocal.pages.dev/). Rollback target: build `00d4ea5941d7502e`. Changes: raw data from 23andMe, AncestryDNA, Living DNA, FamilyTreeDNA, and MyHeritage; a confirmable reference build for files that declare none; local search with everyday words; catalog 1.6.0; medicine notes for information only; a notice before medical topics; intended purpose, terms, controller, and rights on the in-app privacy page, also at `/privacy` and `/terms`. All 28 public files matched `SHA256SUMS` on the custom domain, and the privacy and CRAM suites passed there (12 checks). Portfolio [deployment 31b2ce45](https://31b2ce45.maximilianauer.pages.dev/) updates the project page, screenshots, and the Roots Local legal section.

## November 17, 2026 mobile follow-up

[Production](https://rootslocal.maximilianauer.at/) serves build `9429d0e3901f1f7b` from source [`0ffe2a8`](https://github.com/gitmaximilian/roots-local/commit/0ffe2a8) via [Pages deployment b53b2dd1](https://b53b2dd1.rootslocal.pages.dev/). The app rollback target for this update is [047b2778](https://047b2778.rootslocal.pages.dev/). All 27 public assets matched the build manifest and `/icons/touch-180.png` was served as `image/png`. See the [mobile audit notes](audit/mobile-follow-up.md) for the changes and device evidence.

## November 17, 2026 audit release

| Component | Production | Pages deployment | Rollback |
| --- | --- | --- | --- |
| App | [rootslocal.maximilianauer.at](https://rootslocal.maximilianauer.at/) · build `5f542a72add2736f` · source [`2b9e3fc`](https://github.com/gitmaximilian/roots-local/commit/2b9e3fc) | [047b2778](https://047b2778.rootslocal.pages.dev/) | [c95d1886](https://c95d1886.rootslocal.pages.dev/) |
| Portfolio | [Project index](https://maximilianauer.at/projects/) · [Roots Local detail](https://maximilianauer.at/projects/rootslocal/) · [Privacy section](https://maximilianauer.at/legal/#rootslocal) | [15276057](https://15276057.maximilianauer.pages.dev/) | [7e29e27d](https://7e29e27d.maximilianauer.pages.dev/) |

- The production app served the generated manifest as `text/plain` after the `2b9e3fc` header correction. All 27 public files matched its SHA-256 digests on the custom domain. `_headers` is checked locally and consumed by Pages. HTTPS responses for all 27 carried CSP, HSTS, COOP, COEP, CORP and the referrer policy. No `Content-Security-Policy-Report-Only`, `NEL`, `Report-To`, `Reporting-Endpoints`, `Speculation-Rules` or `Set-Cookie` appeared in those responses.
- A WebKit offline run detected Cloudflare's script-monitoring requests during online startup, before loading a DNA profile. The **Roots Local privacy headers** rule now also removes `content-security-policy-report-only` on `rootslocal.maximilianauer.at`. The enforcing CSP was verified after the change. Cloudflare documents the reporting mechanism under [client-side security](https://developers.cloudflare.com/client-side-security/reference/settings/#reporting-endpoint).
- Cloudflare separately serves the Pages aliases and can add its own reporting headers there. The production privacy checks use the custom app domain. Connection metadata is processed when Cloudflare serves the static application.
- The final production suite passed 28 browser checks after the rule change. It covered four browser profiles, including import, CRAM, finding close, first-visit language, PDF preview and export, network and storage checks, and offline operation. The failure injection and two-tab update checks ran against the local release build. See [test status](test-status.md#november-17-audit-release) for commands and scope.
- Portfolio release files include `projects/index.html`, `projects/rootslocal/index.html`, the Roots Local entries in `projects/projects.js`, and six refreshed synthetic screenshots. The Roots Local script and image references use `20261117-audit`. The CTA reads **Open Roots Local** / **Roots Local öffnen**. The project index, detail and legal route were checked on the apex, WWW, Pages alias and deployment host. The three previous project cards matched the rollback site byte for byte. The seven Roots Local image assets and translation script matched the staged files. The legacy TranslateOCR redirect returned 301. Window widths of 390 and 1280 px passed the visual layout and image checks in English and German. The legal page displays both languages on one page.
- The staged portfolio archive `output/ux-audit/portfolio-release.zip` has SHA-256 `e72a5908a8256deab844300f8ac6fd8db0fda94bb393b99c7adb225327c1ae3f`. The portfolio workspace records the release in `PUBLISHING.md` and `deployment.json` with a source backup in `before-rootslocal-audit-2026-11-17/`.
- Roll app and portfolio back separately in Pages if needed. The Cloudflare response-header transform applies independently of the app build. After rollback, check `/version.txt`, all public checksums, the privacy workflow and the offline cache on the custom app domain.

See [the audit](audit/2026-11-17.md), [the verification record](audit/verification.md) and [PR #3](https://github.com/gitmaximilian/roots-local/pull/3).

## November 17, 2026 initial rollout

| Component | State |
| --- | --- |
| App | Build `9697c896d2e990f2` was published via [Pages deployment c95d1886](https://c95d1886.rootslocal.pages.dev/). The release documentation recorded commit `84d462d`; the audit branch started at `6aa29eb` and verified the same live build. |
| Custom domain | The Pages project uses the proxied `rootslocal` CNAME pointing to `rootslocal.pages.dev`. Public HTTP redirects to HTTPS and the certificate is accepted by the browser and curl. |
| Portfolio | The project index, Roots Local detail and privacy section were published via [Pages deployment 7e29e27d](https://7e29e27d.maximilianauer.pages.dev/). |

### Code and privacy

- `897e687` replaces the offline cache's all-or-nothing bulk download with smaller batches. Each response must match the build's SHA-256 integrity value. A failed static download gets one retry, and a failed installation removes the partial cache. The worker still asks before activating an update. Browser navigation can trigger the normal service worker update check.
- The document CSP meta tag uses `connect-src 'none'`. The HTTP policy in `public/_headers` allows workers to fetch the app's own static assets. The app has no receiving endpoint. The only browser storage managed by the app is the language setting and the cache of program files. Exports use local downloads. Users' device settings control synchronization of their downloads folder.
- `66c8fde` preserves the synthetic screenshot script and updates the browser tests. The tests wait for service worker activation and handle WebKit's first-page controller behavior before starting the measured workflow. Chromium request recording includes service worker requests. A separate test injects a failed static download during cache setup.
- Cloudflare processes connection metadata when serving files. The public Pages host still adds `NEL` and `Report-To` at the edge even though the app's `_headers` asks to remove them. The legal notice describes what Cloudflare may receive. Check these separately on the custom host.
- The zone's response header transform **Roots Local privacy headers** matches only `http.host eq "rootslocal.maximilianauer.at"`. It removes `speculation-rules`, `nel` and `report-to`. The first responses on the custom host also contained Cloudflare JavaScript Detections, changing the document bytes and preventing offline cache installation. Commit `84d462d` adds `Cache-Control: no-cache, no-transform` to the app's HTML routes to keep the body byte-for-byte intact. See [Cloudflare JavaScript Detections](https://developers.cloudflare.com/cloudflare-challenges/challenge-types/javascript-detections/).
- All 28 public app files on `rootslocal.pages.dev` matched the local build's SHA-256 manifest. The 12 live tests passed in desktop Chromium, desktop WebKit, iPhone emulation and Pixel emulation. They include file import, local CRAM coverage, PDF exports with report structure checks, browser storage inspection and offline operation. The manifest also covers `_headers`, which Pages consumes as deployment configuration.
- The 12 live tests passed again on the final custom domain. On all 28 public app files, HTTPS checks confirmed the published SHA-256 digests, CSP, HSTS, COOP, COEP, CORP and referrer policy. The responses carried no `NEL`, `Report-To`, `Reporting-Endpoints`, `Speculation-Rules` or `Set-Cookie` headers.

### Portfolio changes

- `projects/index.html` has a fourth card with a screenshot from the synthetic example, the live badge, technologies and a link to the detail page. The primary button is **Open Roots Local** in English and **Roots Local öffnen** in German.
- `projects/rootslocal/index.html` uses the existing project layout. It describes the file import, browser-only analysis, medicine pass and PDF exports, and links to the source, releases, license and privacy notice. The screenshots in `projects/assets/rootslocal-*` show the synthetic example in light and dark themes. The desktop crops are 2160 × 1350 and the mobile crops are 1179 × 1977.
- `projects/projects.js` contains the English and German copy. The shared script uses cache version `20261117b`. The existing Foliquo, Rookie and Pacepact cards match the previous production HTML, and their detail pages change only the cache version of the shared script.
- `legal/index.html` describes local memory, saved exports, browser storage, Cloudflare connection data and the medical limits in both languages. The app links to `/legal/#rootslocal`.
- The portfolio workspace holds dated backups `before-rootslocal-2026-11-15` and `before-rootslocal-2026-11-17`. Its `PUBLISHING.md` and `deployment.json` track deployment state. The portfolio upload preserves the redirect for legacy TranslateOCR routes.
- Live checks covered the three portfolio routes on the apex, WWW, Pages alias and deployment hostname. All seven Roots Local images and the shared translation script matched the staged files. Playwright checked English and German at 390 and 1280 px. The captured project card uses the German launch label.

## Deploy and verify

1. Build and run the tests in the [README](../README.md). Run `(cd dist && shasum -a 256 -c SHA256SUMS)`. Use synthetic files for every verification.
2. Use Direct Upload on branch `main` of the Cloudflare Pages project `rootslocal`. The upload contains only the contents of the app's `dist/`. Cloudflare serves the verified build ID at `/version.txt`.
3. In Pages, attach `rootslocal.maximilianauer.at` to `rootslocal`. In the zone, the exact DNS record is a proxied `CNAME` named `rootslocal` pointing to `rootslocal.pages.dev`. Check that the record has propagated and that the Pages certificate is active. The website's mail DNS records are outside this change.
4. Wait until `/version.txt` on the custom domain has reported the new build in every request for at least five minutes. Only then fetch asset URLs there: an edge server that still has the previous build answers new asset URLs with the fallback page, and `/assets/*` is cached for a year. Run `curl -I https://rootslocal.maximilianauer.at/` and check the worker and WebAssembly headers too. Compare the live assets against the build's `SHA256SUMS`. Run the browser suite with `ROOTS_BASE_URL=https://rootslocal.maximilianauer.at npm run test:e2e`. Set `ROOTS_TEST_PYTHON` to an interpreter with `pypdf` to enable PDF text and structure checks.
5. Publish the portfolio to the separate Cloudflare Pages project `maximilianauer`, branch `main`. Check the project index, detail page and legal anchor on the apex, WWW and Pages domains. Update the deployment record with the exact Pages deployment URL.

Use the rollback target for the component and release being rolled back. App deployment [a5538be3](https://a5538be3.rootslocal.pages.dev/) predates the HTML integrity fix. Keep the `no-transform` header in any replacement build on the custom domain.

See [test status](test-status.md) for the exact coverage and remaining physical device and regulatory checks.
