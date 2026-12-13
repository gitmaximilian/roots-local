# Read everything a consumer DNA file can tell: plan

Status: December 11, 2026. Goal from the owner: read everything from the file that is reliable, and turn it into conclusions and next steps. This plan extends [insights-plan.md](insights-plan.md) (W3–W7) and the candidates in [redesign-plan.md](redesign-plan.md#2-categories).

## Ground rules

These stay, because they make the results trustworthy:

- Only what a genotyping array or a whole-genome CRAM can actually measure. Out of reach: CYP2D6 copy number, full HLA typing, structural variants, repeat expansions, and rare disease variants from arrays (array calls for rare pathogenic variants are wrong far more often than right, see Weedon et al., BMJ 2021).
- Every rule has a verified plus-strand effect allele, GRCh37 and GRCh38 positions, a result per genotype, limits, sources, and tests for positive, negative, and unresolved files.
- Health and medicine results stay behind the medical opt-in, with "not a diagnosis / not a medical device".
- Everything runs on the device. New reference data ships as static catalog files; no request leaves the app.
- Synthetic data only in tests, screenshots, issues, and pull requests.

## Phases

| Phase | What the person gets | Data needed | Status |
|---|---|---|---|
| P1 | **Genome overview from the file itself:** call rate, heterozygosity, runs of homozygosity (total length and longest run, with a plain explanation), chromosomal sex pattern | None beyond the file | Done in release 2026-12: runs of homozygosity and heterozygosity (02.4). Second release: file check on the overview with call rate, rules with a result, rules not on the chip, sex pattern and a karyogram |
| P2 | **Lineage from the file itself:** paternal line (Y haplogroup, main branches) and maternal line (mtDNA haplogroup, main branches) without an extra Haplogrep file | Curated marker tree with verified SNP positions and alleles (YBrowse/ISOGG, PhyloTree), main branches only | Done in release 2026-12-13: mtDNA from PhyloTree 17 (rCRS, Haplogrep 3 weights), Y from YFull YTree 14.06 with YBrowse positions and alleles, checked against 1000 Genomes men |
| P3 | **More rules (catalog 1.9.0):** ABO blood group, HFE H63D next to C282Y, sickle cell trait (HBB), G6PD A−, APOL1 G1/G2, male pattern hair loss (AR), NAT2 acetylator, BCHE, CYP2B6, IFNL3, HLA tag SNPs for abacavir, carbamazepine and allopurinol | dbSNP/Ensembl alleles and positions, CPIC/PharmGKB and primary studies | Done: catalog 1.9.0 HFE H63D, HbS, PI*S, BCHE, CYP2B6, HLA-B*57:01 tag, NAT2; catalog 2.0.0 ABO (indel), G6PD and AR (X chromosome), APOL1 G1/G2, IFNL3. Left out: carbamazepine and allopurinol HLA tags (poor tag accuracy outside East Asia) |
| P4 | **Medicine types from several genes:** one combined result per gene (diplotype and CPIC phenotype, e.g. "intermediate metaboliser") for CYP2C19, CYP2C9, TPMT, NUDT15, DPYD, SLCO1B1, CYP3A5, NAT2, UGT1A1, plus warfarin from VKORC1, CYP2C9 and CYP4F2. The medicine pass lists drug groups with what to tell the doctor or pharmacy | CPIC allele definition and phenotype tables for the alleles an array can type | Done: NAT2 acetylator type from four markers; the medicine pass lists drug groups per gene with a level, a QR code and a one-page PDF; catalog 2.0.0 adds the DPYD activity score, the CYP3A5 type from *3 and *6, and warfarin sensitivity from VKORC1 and CYP2C9. CYP2D6 stays out: it needs copy number |
| P5 | **Own ancestry estimate:** continental shares from ancestry-informative markers, with a confidence range | Allele frequencies of a published AIM panel in the 1000 Genomes super-populations | Done in release 2026-12: four 1000 Genomes super-populations with a 90 % range. Second release: more markers, range calibrated by simulation, rough split within Europe (North-West, Finland, South), bars and dot map in the app and the PDF. Third release: 274,978 candidate SNPs, 20,000 world markers, exact likelihood optimum instead of EM, splits within all four world regions with their typical error. Fourth release: six world groups from the gnomAD HGDP + 1000 Genomes genomes (Middle East and the Americas added) and ancestry along the chromosomes for whole genomes |
| P6 | **More next steps:** every new result with a tip links to an action; new actions for blood group, iron, medicines, kidney, and hair loss; steps name who to ask (self, doctor, pharmacy) | `catalog/actions.json` | Done: every rule with a tip leads to a step (a test checks it); new steps for blood group, G6PD, kidney values and hair loss, each naming who to ask |
| P7 | **Own context (optional, stays in memory):** age range, sex, smoking, and medicines taken today. Steps that fit the context move up, for example a statin and SLCO1B1 | None | Done: optional form above the steps in the app; the context stays in the session's memory, never changes a result, moves fitting steps first and says why, also in the PDF |
| P8 | **Calibrated scores:** score ranges from a reference distribution, matched to the ancestry estimate | Allele counts per population for the 41,557 score variants (gnomAD HGDP + 1000 Genomes) | Done in release 2026-12-13: frequencies mixed by the ancestry estimate |

| P9 | **Couple check:** what two people could pass on together for recessive traits the chip reads directly | The catalog rules for HbS, PI*Z and PI*S, HFE C282Y and H63D, BCHE | Done in the second release: Punnett square per trait, chance for a child, carrier chance |
| P10 | **Evidence and search:** a four-step evidence scale per result, and a search over all results by topic, gene or medicine with area filters and "only what stands out" | None | Done in the second release |

## Order and release

P1 → P3 → P4 → P6 → P2 → P5 → P7, then one release with the portfolio update. Each phase lands with its tests, the PDF chapters, both languages, and the overview. P8 stays open.

## Acceptance

- `cargo test`, unit tests, parity, and Playwright in all four profiles pass.
- Every new rule has its dbSNP/Ensembl check recorded in `docs/catalogs.md`.
- The synthetic example shows each new result at least once.
- The PDF check still finds 17 chapters; new sections are added to `docs/report-structure.md`.
