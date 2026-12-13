# Roots Local

*Your DNA. Your device.*

Roots Local is an open-source web app that explains the raw data of consumer DNA tests in your browser. Your file is read and analyzed on your device: nothing is uploaded. It matches selected genotypes against a versioned reference catalog and creates a PDF report with 17 chapters and 76 sections. Roots Local is for information and learning. It is not a medical device and does not diagnose anything.

### Which file to use

Roots Local reads **genotype raw data**: a table with an rsID, chromosome, position, and genotype (or two allele columns) per row, as CSV, TSV, TXT, or a ZIP with one such table. Most testing services offer it as a "raw data" download:

| Provider | Layout | Reference genome |
|---|---|---|
| 23andMe | tab-separated, column names in the last `#` comment line | declared (build 37) |
| AncestryDNA | tab-separated, two allele columns, chromosomes 23–26 for X, Y, XY, MT | declared (build 37.1) |
| Living DNA | tab-separated, column names in a `#` comment line | declared (GRCh37) |
| MyHeritage | CSV with `RSID,CHROMOSOME,POSITION,RESULT` | declared in a `#` comment line |
| FamilyTreeDNA | CSV with `RSID,CHROMOSOME,POSITION,RESULT` | not declared: confirm GRCh37 in the app if your provider states it |

Synthetic examples of every layout are in [`fixtures/formats/`](fixtures/formats). The importer recognizes the provider from the comment lines only to label the file; the analysis is the same for all.

#### MyHeritage download

In MyHeritage, open **DNA → Manage DNA kits → ⋯ → Download kit** and choose **DNA data file**. This is the tabular genotype export with variant ID (rsID where present), chromosome, position, and observed alleles. Open the downloaded ZIP or its extracted CSV/TXT in Roots Local. MyHeritage provides this download on desktop and Android. To use it on an iPhone, transfer the downloaded file to its Files app first. [Download instructions](https://www.myheritage.com/help/en/articles/12851869-how-do-i-download-my-raw-dna-data-file-or-cram-file-from-myheritage) · [Raw data fields](https://www.myheritage.com/help/en/articles/12852246-how-should-i-interpret-my-raw-dna-data)

For kits processed with whole-genome sequencing, MyHeritage also offers the **Specialized Genomic CRAM File** containing aligned sequencing reads. Roots Local reads genotypes from it at the catalog markers, the score variants and every ancestry marker when you supply the matching uncompressed reference FASTA, and uses them to fill gaps in the raw data file. The FASTA's `.fai` index is optional (the app builds it), and the CRAM's `.crai` index is recommended: with it only the marker regions are read. Use the standard **DNA data file** for the main analysis. Add the files together or one after another, also from different folders; a checklist shows what is still missing. The FASTA is the public human reference genome, not a download from the testing service: the app reads the CRAM header and names the assembly (GRCh37 or GRCh38), the chromosome naming, and the usual matching file, for example NCBI's GRCh38 no-alt analysis set for `chr`-named GRCh38 CRAMs, or the Broad Institute's `Homo_sapiens_assembly19.fasta` for GRCh37 CRAMs with chromosomes named `1`, as MyHeritage uses. Reference checksums are verified while reading.

## Use in your browser

Open **[rootslocal.maximilianauer.at](https://rootslocal.maximilianauer.at)** in a current browser on a computer, iPhone, or Android phone. Select **View example**, choose **Open DNA file** (⌘O or Ctrl+O), or drag a [synthetic example file](fixtures/formats) into the window. You can select or drop several files at once or one after another: your raw data file and, optionally, a CRAM with its reference FASTA and optional `.fai` and `.crai`. The app sorts them by file name and shows a checklist until the CRAM set is complete. The overview starts with a check of your file: how many positions were read, how many catalog rules have a result, which rules your chip does not cover, and a karyogram of the positions per chromosome. Your results follow in three columns: **Act** (a step is worth taking), **Good to know** (for the doctor or pharmacy), and **Curiosity**. The ancestry estimate shows bars with a calibrated 90 % range beside a dot map, and, when one world region makes up at least 80 % and the data are clear enough, a rough split into three parts of that region, for example North-West Europe, Finland and Southern Europe, with the typical error from simulations. Below come one coloured card for each of eight areas of life, your next steps sorted by when to take them, and where you stand compared to others. Three dots show how well the research backs each result; the details add a four-step evidence scale from a single study to a treatment guideline, and how many of the needed positions your file has. Search all results by topic, gene or medicine, filter by area, or show only what stands out. Ask questions such as *Can I drink milk?* in the question field at the top; answers come from the catalog rules in your browser. If a question fits several rules, the app offers them instead of guessing. The **Medicine pass** lists, for information only, each medicine group with its gene and whether the usual dose applies, the dose should be checked, or the doctor should know first; it adds a QR code that holds the list as text and exports to a one-page PDF. The **Couple check** reads a partner's raw data file and shows, as Punnett squares, what you could pass on together for sickle cell disease, alpha-1 antitrypsin deficiency, hereditary haemochromatosis and the BCHE anaesthesia variant. Medical topics stay hidden until you choose to show them, after a short explanation of their limits. Press ⌘K or Ctrl+K to search findings, questions, genes, markers, and commands; the search understands everyday words in English and German (*milk*, *Kaffee*, *blood thinner*), tolerates typos, and needs no accents. The **Atlas** shows every catalog marker on its chromosome. Open **PDF report** to preview or download the report. It shows the same insights as the app: the three columns, a page with the file check, karyogram, ancestry map and bars, your medicines with their level, the couple check as Punnett squares, and for each result the four-step evidence scale and how many of its positions were measured. The app and PDF default to English; select **Deutsch** (under **Menu → Settings** on mobile once a profile is open) to switch both while keeping the current analysis.

After the first visit the app also works offline, and you can add it to your home screen. [Roots Local on maximilianauer.at](https://maximilianauer.at/projects/rootslocal/)

### Your data stays on your device

- Files are read by a background worker in your browser tab. There is no server, API, or upload.
- The page's Content Security Policy blocks direct network connections. Workers load the app's WebAssembly and fonts from the same host.
- The browser stores your language choice and caches the app's program files for offline use. Closing the tab clears the in-memory analysis.
- PDF reports and the medicine pass are created in your browser and saved as normal downloads.
- Automated tests fail on any request after start-up, on any request to another origin, and on stored data, and repeat the workflow offline. [Web app plan and enforcement](docs/web-plan.md)

**Check it yourself:** open the developer tools, select the Network tab, reload Roots Local, wait for the app and its offline cache to finish loading, and clear the list. Open your file and export a PDF. Or switch to airplane mode once the app has been cached. Every build includes [`SHA256SUMS`](https://rootslocal.maximilianauer.at/SHA256SUMS) for its output files. The in-app **Privacy** page explains the same steps and describes the technical connection data Cloudflare Pages processes when serving the files.

Roots Local does not replace a diagnosis. Medically relevant findings from consumer data need confirmation in a certified laboratory.

- [Product and technical audit](docs/audit/2026-11-17.md)
- [Audit verification and local LLM comparison](docs/audit/verification.md)
- [Web app plan](docs/web-plan.md)
- [Deployment and portfolio handover](docs/deployment.md)
- [Platform verification and remaining milestones](docs/test-status.md)
- [Report outline](docs/report-structure.md)
- [Implementation brief](docs/implementation-brief.md)
- [Product review and delivery plan](docs/product-plan.md)
- [Build and import reference catalogs](docs/catalogs.md)
- [Deeper insights: plan and status](docs/insights-plan.md)
- [Design of the overview and the PDF](docs/design.md)

## Build from source

Install stable Rust with the `wasm32-unknown-unknown` target, [wasm-bindgen-cli](https://github.com/rustwasm/wasm-bindgen) 0.2.100, [Binaryen](https://github.com/WebAssembly/binaryen) (`wasm-opt`), Node.js 22, and Python 3.13.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.100 --locked
npm ci
npm run build:wasm
npm run build
npm run preview
```

`npm run build` writes the static site to `dist/`, adds Subresource Integrity, generates the service worker, and writes `dist/SHA256SUMS`. The [web workflow](.github/workflows/web.yml) runs the same steps with all tests.

[Releases](https://github.com/gitmaximilian/roots-local/releases) record each production build with its build ID and `SHA256SUMS`. The macOS desktop app (v0.2.0, Homebrew cask) was retired on 2026-11-15. Roots Local is now web only.

## What the app analyzes

- **Raw exports.** CSV, TSV, TXT, and ZIP with declared GRCh37 or GRCh38 assemblies. Unknown assemblies, missing markers, and conflicting entries remain unresolved.
- **Variant register.** Search by marker ID, exact coordinate, or inclusive range, such as `chr2:136600000-136650000`. Filter by chromosome or genotype status. Open a marker from a finding to inspect the matching rows and return to the finding.
- **Overview and next steps.** Results are ranked by how sure and how unusual they are and sorted into eight areas of life. 32 plain actions, such as *have your blood lipids measured* or *save your medicine pass*, follow from rules and score thresholds; each step names the results behind it. Optional details about you (age range, sex, smoking, medicines taken now) put the fitting steps first and say why; they stay in the tab and never change a result. [Plan and method](docs/insights-plan.md) · [Design](docs/design.md)
- **Conclusions.** Catalog rules map genotypes to plain-language conclusions with a confidence level. Verified effect alleles turn single markers into copy-number statements, for example one copy of ALDH2*2. Medical conclusions about medicines and disease risk stay hidden until you switch on **Medical**.
- **Starter catalog.** 80 rules checked against dbSNP and the original studies, among them lactase activity, earwax type, bitter taste, caffeine, alcohol metabolism (ALDH2, ADH1B), pigmentation, APOE type, AB0 blood group, metabolizer types for CYP2C9, CYP2C19, TPMT, and CYP3A5, the DPYD activity score, warfarin sensitivity from VKORC1 and CYP2C9, G6PD, APOL1, statins, coeliac HLA types, alpha-1 antitrypsin, NAT2 acetylator status, HLA-B*57:01, sickle cell trait, macular degeneration, and thrombophilia variants. Two findings come from the whole file: genetic diversity (runs of homozygosity) and a continental ancestry estimate from 20,000 reference markers, with a rough split within each world region. [Catalog rules](docs/catalogs.md)
- **Genetic scores.** About 150 traits, from height and cholesterol to type 2 diabetes and migraine, each scored from independent lead variants of its largest GWAS Catalog study with strand-checked effect alleles. The app shows where your score falls relative to the study population, how many of the score's variants your file contains, and which variants contribute most. [How scores are built](docs/catalogs.md#built-in-genetic-scores)
- **Data quality.** Missing, conflicting, and skipped rows, and an XX or XY pattern from X-chromosome heterozygosity. Data quality and scientific evidence are shown separately.
- **Companion data.** Import ancestry results, matches, or shared segments. Compare autosomal calls against one family file or assign alleles at individual markers using two parent files.
- **Maternal lineage.** Run the Haplogrep helper on a computer from a prepared mitochondrial profile (it needs Java, so it does not run in the browser). Import its candidates, tree version, and quality checks into the ancestry chapter. [Offline lineage workflow](docs/catalogs.md#maternal-lineage)
- **CRAM.** Reads genotypes from aligned reads at the catalog markers and at about 41,000 score variants, using an uncompressed local FASTA (its .fai index is built if missing), added with the raw data or later under **Data sources**. A genotype counts with at least 8 reads and a genotype quality of at least 20. It fills positions the raw data file lacks; where both disagree, the raw data file wins. The app shows how many positions were checked, called, filled, confirmed, and in conflict. With the CRAM's `.crai` index only the regions around these positions are decoded instead of the whole file. The files are read in slices, so large CRAMs need little memory. Checks the lengths and available MD5 values of the reference sequences used during decoding.
- **Clinical reference data.** Import local ClinVar VCF and ClinGen gene–disease validity CSV files. The report displays matched variant classifications and gene–disease evidence with their sources. [Reference downloads and matching rules](docs/catalogs.md)
- **GWAS research.** Optional local packages associate matching loci with published studies, samples, and reported effects.
- **Polygenic research.** Signed catalog packages can contain additive scores. The app requires complete marker coverage and displays a raw score without personal disease-risk calibration.
- **PDF export.** Both reports open with the same overview as the app: the most important results, the areas of life, your next steps, and comparisons. Full and summary reports, clickable contents, sources, and coverage. Names, explicit genotype details, and imported ClinVar and ClinGen annotations are optional. Results with an answer get a full card, genetic scores a compact one; the text every score shares stands once on the reading page. Topics without a result, hidden medical topics and sections without a rule are listed once per chapter. With the full example the German report has 54 pages instead of 195, with every result kept.

Raw DNA stays in the active browser tab. The downloaded PDF may be synchronized by other software, depending on your download folder. Clinically relevant findings from consumer data require independent clinical confirmation.

## Tests

```sh
python3 -m unittest discover -s scripts -p 'test_*.py'
ROOTS_TEST_PYTHON=python3 cargo test --locked -p roots-core -p roots-pdf
npm run build:wasm && npm run build
ROOTS_TEST_PYTHON=python3 npm run test:e2e
```

`ROOTS_TEST_PYTHON` names a Python interpreter with `pypdf` installed; it enables the PDF content checks. The Playwright suite in `e2e/` runs against the production build in Chromium, WebKit, and iPhone and Pixel emulation. Please use synthetic data in GitHub issues, pull requests, and CI.

## License

[Apache 2.0](LICENSE) covers the project code. External components and datasets retain their respective terms. [Third-party notices](licenses/README.md)
