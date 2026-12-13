# Local reference catalogs

The [starter catalog](../catalog/starter.json) is loaded into indexed in-memory structures (by rsID and by coordinate). The app validates rules against stable chapter and section IDs. Reference packages and build scripts contain public reference material only.

## Interpretation rules

A rule turns genotypes into a conclusion the user can act on. Each conclusion carries a confidence level (`high`, `moderate`, or `low`).

- **Outcomes** (`method: "single"` or `"bitter"`): `outcomes` lists genotype patterns with a short `conclusion`, a longer `message`, and a `confidence`. Calls are sorted per marker (`"AG"`, not `"GA"`). For several markers, join the calls with `/` in marker order, for example `"GG/AA/CC"`.
- **Effect allele** (`method: "research"`): `effect` names one marker, its verified plus-strand `allele`, three `conclusions` for zero, one, and two copies, and a `confidence`. Set `clinical: true` for medically relevant results. Reports omit those conclusions unless the user opts in to clinical annotations.

Only add an effect allele after confirming its plus-strand orientation in a primary source such as the marker's dbSNP or ClinVar record. - **Questions.** `questions` lists up to eight everyday questions a rule answers, written in German with English translations in `catalog/result-strings.json`. *Ask your DNA* matches typed questions against them offline.
- **Medical flag.** Set `clinical: true` on a rule whose outcomes concern medicines or disease risk, such as APOE or metabolizer types. The app hides those conclusions until the user turns on medical findings, and reports include them only with the clinical opt-in.

Catalog 1.7.0 adds 32 single-marker effect-allele rules, for 65 rules on 69 markers:

- **Appearance and senses:** OCA2 rs1800407, IRF4 rs12203592, TYR rs1393350 and rs1042602, KITLG rs12821256, HMGA2 rs1042725, OR7D4 rs61729907, OR2M7 region rs4481887.
- **Nutrition and behaviour:** ADORA2A rs5751876, AHR rs4410790, BCO1 rs7501331, FADS1 rs174537, FTO rs1421085, MC4R rs17782313, COMT rs4680, FOXO3 rs2802292.
- **Medical flag:** CHRNA5 rs16969968, 9p21 rs10757278, PITX2 region rs2200733, LPA rs10455872, PCSK9 rs11591147, ACKR1 rs2814778, SERPINA1 rs28929474, CFH rs1061170, ARMS2 rs10490924, HLA-DQ2.5 tag rs2187668, HLA-DQ8 tag rs7454108, HLA-B27 tag rs4349859, NOD2 rs2066844, UGT1A1 rs887829, ABCG2 rs2231142, CYP4F2 rs2108622.

Coordinates, plus-strand alleles, and 1000 Genomes frequencies come from the NCBI Variation API. Effect directions were checked against the primary study and the GWAS Catalog v2 API, whose minus-strand report of rs2187668 (A) corresponds to T on the plus strand. PubMed IDs were checked with E-utilities on 2026-11-20. Low confidence marks small or single studies (TYR S192Y, asparagus odour, ADORA2A, BCO1, COMT, FOXO3).

Left out on purpose: strand-symmetric A/T and C/G markers such as FTO rs9939609, PPARG rs1801282, and ABO rs8176747, because providers can report them on different strands (since 1.9.0 a few medical ones are read on the forward strand only, and files on the reverse strand leave them open); rare pathogenic variants such as LRRK2 G2019S and BRCA1/2, because consumer arrays often miscall them; multi-variant haplotypes such as CFTR F508del and CYP2D6, which single calls cannot represent.

Catalog 1.6.0 adds effect-allele rules for SLC24A5 rs1426654 (skin pigmentation), FUT2 rs601338 (secretor status), GC rs2282679 (vitamin D level, low confidence), EDAR rs3827760 (hair thickness), MTHFR rs1801133 (folate metabolism, medical flag, with the ACMG guideline against routine testing), and MC1R rs1805008 (red hair). Coordinates and plus-strand alleles were checked against the NCBI Variation API and the sources against PubMed on 2026-11-20. The strand-symmetric SLC45A2 rs16891982 (C/G) was left out because providers can report it on different strands. Earlier releases use effect alleles for rs671, rs1229984, rs7903146, rs1800562, rs6025, rs1799963, rs4149056, rs3918290, rs55886062, rs116855232, rs9923231, rs776746, rs1805007, and rs4988235. Two-marker outcomes define APOE, CYP2C9, CYP2C19, and TPMT types. Phase is assumed where both markers are heterozygous, and the rule says so.

Catalog 1.9.0 adds seven medical rules, for 72 rules on 79 markers: HFE H63D rs1799945 (iron), HBB HbS rs334 (sickle cell trait), SERPINA1 PI*S rs17580 (alpha-1 antitrypsin), BCHE atypical rs1799807 (succinylcholine and mivacurium), CYP2B6 516G>T rs3745274 (efavirenz), the HLA-B*57:01 tag rs2395029 in HCP5 (abacavir, flucloxacillin), and NAT2 acetylator status from rs1801280, rs1799930, rs1799931, and rs1801279 (*5, *6, *7, *14). Positions in both builds, plus-strand alleles, and gnomAD frequencies were checked against Ensembl on 2026-12-11. NAT2 counts slow alleles; four copies or more mean some sit on the same gene copy, which the rule says. Because the slow alleles sit on separate haplotypes, the shares for NAT2 come from haplotype frequencies (`FIXED_SHARES` in `scripts/plain_language.py`), not from independent markers.

Catalog 2.0.0 adds eight rules, for 80 rules on 90 markers. Positions in both builds, plus-strand alleles, and gnomAD genome frequencies were checked against Ensembl REST on 2026-12-13, sources with PubMed E-utilities.

- **Indels.** A marker with the alleles `DI` reads deletion and insertion calls. Vendors place an indel at different positions, so such a marker is also found by its rsID on the same chromosome; another rsID at the position is never taken. ABO uses the 0 deletion rs8176719 (D, gnomAD nfe 0.64) and the B marker rs8176746 (T, 0.08): copies that are neither 0 nor B count as A, and calls that leave a negative number of A copies stay open. Subgroups (A2, O2, cis-AB) and the Rhesus factor are out of reach, which the rule says. APOL1 counts G1 (rs73885319 G) and the six-base deletion G2 (rs71785313 D); G1 and G2 never share a copy, so three or more risk alleles stay open.
- **X chromosome.** Outside the pseudoautosomal regions, a one-letter call (one X copy) counts as two equal letters, so men read 0 or 2 copies and women 0, 1 or 2. Texts speak of "X copies" so they fit both. G6PD counts A− (rs1050828 T) and Mediterranean (rs5030868 A); AR rs6152 G is the common allele linked to male pattern hair loss (Hillmer et al. 2005; the GWAS Catalog lead rs2497938 T, OR 2.2, has the same frequency, 0.82 against 0.84 in Europe). Neither shows a population share, because it differs between men and women.
- **IFNL3** rs12979860: CC clears hepatitis C more often (CPIC peginterferon guideline, Thomas et al. 2009); section 11.4 because today's treatments no longer depend on it.
- **Medicine types from several genes (CPIC).** The DPYD activity score from *2A rs3918290 and *13 rs55886062 (−1 each) and c.2846A>T rs67376798 and HapB3 rs56038477 (−0.5 each): 2, 1.5, 1, 0.5 or 0, with two variants taken to sit on different copies and three or more left open. The CYP3A5 type from *3 rs776746 and *6 rs10264272 (working copies 2, 1 or 0). Warfarin sensitivity from VKORC1 −1639G>A rs9923231 and CYP2C9 *2 and *3, by the dose table of the US label (usual, increased, much increased), without doses. The single-gene rules stay; in the medicine pass a settled combined result speaks for its drugs, and the single results it covers (`covers`) leave the pass table. VKORC1 keeps phenprocoumon.
- **Evidence scale.** `catalog/evidence-scale.json` puts every evidence text of the built-in catalog on one of four steps (single study, several studies, clinically proven, guideline); the app and the PDF read the same file, and a test fails for an evidence text not on the scale.

Two findings are computed from the whole file rather than from catalog markers (`method: genome`):

- **Genetic diversity (02.4)** in `crates/roots-core/src/genome.rs`: runs of homozygosity of at least 1.5 Mb and 50 calls, broken by a heterozygous call or a gap over 1 Mb. It needs 100,000 autosomal calls. Under 50 Mb in total is common; over 150 Mb points to related parents or a small founder population (Ceballos 2018, McQuillan 2008). That result leads to the genetic counselling step.
- **Ancestry estimate (01.1)** in `crates/roots-core/src/ancestry.rs`: supervised admixture with fixed allele frequencies of six world groups, with a 90 % range from the Fisher information (the curvature of the likelihood at the optimum); 40 bootstrap refits took seconds on a full chip file and over a minute in WebKit, the Fisher range takes milliseconds. The shares are the maximum likelihood point on the simplex, found with Newton steps and an active set; plain EM stopped far from the optimum when groups are similar. `scripts/fetch_ancestry_source.py` collects the biallelic SNPs of the Illumina 660Q chip set from Ensembl REST with GRCh37 and GRCh38 positions and the frequencies of all 26 phase 3 populations (274,978 usable SNPs). Since release 2026-12-13 the world set comes from the gnomAD v3.1.2 HGDP + 1000 Genomes high-coverage genomes (Koenig et al. 2024, Bergström et al. 2020): `scripts/fetch_gnomad_hgdp.py ancestry` reads the per-population allele counts (`AC_<pop>`, `AN_<pop>`, PASS rows only) of 61,703 of the candidate SNPs from the public tabix-indexed VCFs with HTTP range requests. Africa (YRI, ESN, GWD, MSL, LWK), Europe (CEU, GBR, FIN, IBS, TSI), East Asia (CHB, CHS, JPT, CDX, KHV) and South Asia (GIH, PJL, BEB, STU, ITU) pool the 1000 Genomes populations; the Middle East pools HGDP Bedouin, Druze and Palestinian (Mozabite left out for its sub-Saharan admixture, so North Africa itself has no reference); the Americas pool HGDP Maya, Pima, Karitiana, Surui and Colombian (Piapoco). Rows with less than 80 % of a group's usual allele number are not used. `scripts/build_ancestry.py` drops strand-symmetric SNPs and keeps at most one marker per 50 kb: for the world set each of the 15 pairs of groups takes its next best marker in turn (by difference relative to the binomial spread), so close pairs get markers too; the regional sets still rank by the largest group difference. 20,000 world markers and 10,000 for each world region; the regional sets stay on 1000 Genomes phase 3 frequencies from Ensembl. Europe and the Middle East remain the hardest pair: their summed standardized squared difference over the world markers is 864, against 2,276 for Europe and South Asia and over 8,000 for most other pairs. Each regional set separates three parts: Europe into North-West (CEU, GBR), Finland (FIN) and South (IBS, TSI); Africa into far West (GWD, MSL), Nigeria (YRI, ESN) and East (LWK); East Asia into China (CHB, CHS), Japan (JPT) and mainland South-East Asia (CDX, KHV); South Asia into North-West (GIH, PJL), Bangladesh (BEB) and South (STU, ITU). The app runs the regional set only when one world region is at least 80 % and shows it only when the range of the leading part is narrower than 60 points. Each set needs 300 of its markers in the file; a whole-genome CRAM fills the markers a chip lacks. `build_ancestry.py calibrate` simulates 300 people per set from references resampled with the 1000 Genomes sample sizes, picks the markers again on each resample, draws each person from a second resample and reads half of the markers. It records the factor (`scale`, in steps of 0.05) at which the range holds the true share in at least 90 % of cases and the average largest error per person: world 4.0 points (scale 1.1; 2.0 with the earlier four groups), Europe 14.3 (2.45), Africa 11.5 (2.25), East Asia 11.2 (2.15), South Asia 18.1 (3.35). The regional error comes from the reference itself, about 100 people per population: more markers and shrunk frequencies did not lower it. For people from one part only, the split was shown and named the right part in all 48 simulated cases per region. `scripts/make_example.py` builds the synthetic example file, including its ancestry rows.
- **Ancestry along the chromosomes (01.2)** in `crates/roots-core/src/painting.rs`, for files that read at least 90 % of the world markers (a whole-genome CRAM or a dense file). A hidden Markov model walks along each autosome; the state is the unordered pair of groups of the two copies, each copy changes group at 8 crossovers per Morgan (1 cM per Mb) to a group drawn from the person's own shares, and a genotype has the probability expected from the two group frequencies with a 1 % error rate (a reduced form of HAPMIX and LAMP for unphased genotypes). The most probable pair per position from the forward and backward pass gives the segments; runs of fewer than four markers join the segment before them. Europe, the Middle East and South Asia share one colour: in simulated 50/50 mixtures of two of them the pair was right at only 69 to 75 % of the positions. With that merge, simulated people whose own population differs from the reference (each frequency redrawn from 60 alleles) got the right pair at 93 % of the positions for Europe/Africa, 90 % for Europe/East Asia, 91 % for 60/30/10 Europe/Americas/Africa, 84 % for East/South Asia, 92 % for Africa/Middle East, and 99.5 % for 97 % Europe; every other pair of the six groups lay between 83 and 96 %. The app and the PDF state the lower bound of 80 % and draw segments with a mean probability below 0.6 pale.
- **Maternal and paternal line (01.3)** in `crates/roots-core/src/haplogroups.rs`, built by `scripts/build_haplogroups.py` into `catalog/haplogroups.json`. Maternal: the PhyloTree Build 17 tree in its rCRS form from the Haplogrep 3 release (tree 17.3), rooted at L1'2'3'4'5'6, scored like Haplogrep with its mutation weights (Kulczynski measure over the positions the file reads; hotspots 16182, 16183 and 16519 left out). Paternal: the YFull YTree v14.06.0 (CC BY 4.0) shortened to branches older than 3,000 years, at most three SNPs per branch (its namesake first), GRCh38 positions and ancestral alleles from YBrowse, GRCh37 positions by the UCSC hg38ToHg19 chain; the call is the deepest branch on the path with the largest sum of derived minus ancestral calls. `scripts/check_y_tree.py` removes Y SNPs whose alleles disagree with the 1,233 men of 1000 Genomes or that at least two men contradict (938 SNPs). A file needs 50 read tree positions for the mtDNA and 30 Y calls; no paternal line is given for the XX pattern. Checks: on the 50 microarray-like 1000 Genomes samples of Haplogrep's example, 49 of 50 calls equal Haplogrep 3.3.2 and the 50th (R against HV) lies on the path to the whole-genome haplogroup B4a1c4; 300 men held out of the SNP check were consistent with their 1000 Genomes Y haplogroup in 292 of 294 (whole-genome-like) and 290 of 291 (8 % of positions, like a chip) cases, the conflicts being naming differences around R-L294; 5,892 of 5,925 tree SNPs carry the same ancestral allele as 1000 Genomes.

## Plain-language texts and recommendations

Catalog 1.8.0 explains every finding in everyday words. `scripts/plain_language.py` writes the texts from `scripts/plain_content/` into the catalog. German goes into `catalog/starter.json` and `catalog/score-plain.json`, and English goes into `catalog/result-strings.json`. Run it from the repository root after editing a text:

```sh
python3 scripts/plain_language.py
```

- **Title and gene.** `title` is an everyday title. `gene` is a short label, shown next to the title unless the title already names the gene.
- **`plain`:**
  - `about` explains what the topic is about.
  - `background` gives the background worth knowing.
  - `numbers` gives absolute or relative figures; every figure has its source in `sources`.
  - `action` says what anyone can do.
- **Per result:**
  - `headline` states the result in one sentence, and `plain` says what it means for the person. The technical `conclusion` stays in the details.
  - `share` gives the share of people of European ancestry with the same result. It is computed from gnomAD genome allele frequencies for non-Finnish Europeans (`scripts/plain_content/allele_frequencies.json`, via the Ensembl REST API), assuming Hardy–Weinberg equilibrium and independent markers.
  - TPMT and the bitter-taste haplotype have no share, because their markers are inherited together.
- **Effect rules** carry the same per-result fields as arrays for zero, one, and two copies: `headlines`, `plain`, `shares`, and `tips`.
- **Recommendations.** `tip` (or `tips` on effect rules) holds a concrete recommendation for results that call for action, and `area` sorts it into medicines, prevention, nutrition, or everyday life. The tip appears with the finding. A result with a tip also leads to a step under *Your next steps* if `catalog/actions.json` maps its rule to an action (see below).
  - Medical tips follow the medical opt-in.
  - Tips about medicines always end with "never change or stop a medicine on your own".
- **Scores.** Every built-in score has its own `about` and `action` text in `catalog/score-plain.json`. The headline names the range. The percentile is shown as a count: "of 100 people in the study, about N have a lower score than you".
- **Length limits.** The catalog loader enforces these limits:

  | Field | Limit (characters) |
  | --- | --- |
  | Headline | 160 |
  | `about`, per-result meaning, tip | 400 |
  | `background`, `numbers`, `action` | 600 |
  | `gene` | 60 |
  | Share | between 0 and 1 |

## Next steps

`catalog/actions.json` turns results into plain actions for the overview and the PDF. It has three parts:

- `actions`: each with `id`, `area` (one of `food`, `heart`, `mind`, `body`, `medicines`, `looks`, `origins`, `health`), `when` (`now`, `checkup`, `yearly`, `situation`, `habit`), `who` (`self`, `doctor`, `pharmacy`), `clinical`, `title` (at most 60 characters), and `short` (at most 90 characters).
- `rules`: catalog rule id to action id. The link applies only to results with a `tip`.
- `scores`: score id, `at_least` or `at_most` a percentile, and the action id.

Add the English title and short text to `catalog/result-strings.json`. `cargo test -p roots-core overview` checks ids, lengths, translations, that every action is used, that every rule with a tip has an action, and that every score exists. The ranking and the merge into steps are described in [insights-plan.md](insights-plan.md#w1-next-steps).

## Built-in genetic scores

The app includes genetic scores for the traits in [gwas_score_topics.json](../catalog/gwas_score_topics.json), built by [scripts/gwas_scores.py](../scripts/gwas_scores.py) from the NHGRI-EBI GWAS Catalog association export into [gwas-scores.json](../catalog/gwas-scores.json). They load with the app and run on the device like every other rule.

How a score is built:

1. **One study per trait.** Among genome-wide significant single-trait associations (p ≤ 5 × 10⁻⁸), the builder takes the study with the most usable rows. All weights in a score therefore share one unit: log odds for diseases, the study's beta for measurements. Rows without a clear direction (a beta without "increase" or "decrease") are dropped.
2. **Independent loci.** Lead variants are taken by significance, keeping at most one per 500 kb on a chromosome. This limits double counting through linkage; it is not a formal clumping with an LD reference. Up to four other significant variants of the same study within 250 kb of a lead are kept as stand-ins. The app uses the first variant of each locus that the file contains, so a locus counts once.
3. **Verified effect allele.** The GRCh37 position, alleles, and 1000 Genomes frequencies come from the Ensembl GRCh37 REST API; GRCh38 positions come from the catalog. The two alleles observed in 1000 Genomes define the variant. Strand-symmetric A/T and C/G variants are dropped. A reported risk allele that is not one of the two alleles is mapped through its complement; if that fails, the variant is dropped. If the study's allele frequency differs from the European 1000 Genomes frequency by more than 0.25, the variant is dropped as a likely strand or allele error.
4. **Frequency.** The study's risk-allele frequency is used, or the European 1000 Genomes frequency where the study reports none. Variants with a frequency below 0.5 % or above 99.5 % are dropped.

In the app, each genotyped variant contributes copies × weight. The expected value (Σ 2fw) and variance (Σ 2f(1 − f)w²) over the same variants give a z-score and an estimated percentile, reported between 1 and 99 because the normal approximation is coarse in the tails. A score needs at least 8 genotyped loci and at least 10 % of its loci. The conclusion names five ranges (below the 10th percentile, 10th to 30th, 30th to 70th, 70th to 90th, above the 90th), and the detail view shows the percentile, the number of loci found in the file, and the eight variants that contribute most. Scores for diseases and laboratory values carry the medical flag and stay hidden until the user opts in. Confidence is always low: a score of lead variants explains only part of the heritability, and its effects come from the study population.

**Comparison with the person's own ancestry.** With an ancestry estimate, f is not the study frequency but the mix Σ qₖfₖ of the six world group frequencies in the person's shares qₖ, so the percentile compares with people of the same ancestry mix; the texts then say so ("Menschen deiner Herkunft"). `scripts/fetch_gnomad_hgdp.py scores` reads the allele counts of the score variants from the gnomAD v3.1.2 HGDP + 1000 Genomes genomes, and `scripts/build_score_reference.py` pools them into the same six groups as the ancestry estimate (`catalog/score-reference.json`): 33,083 of the 35,072 variants have a PASS row with at least 40 alleles in every group; the others keep the study frequency. In the unit test, simulated people drawn from each group's frequencies gave a mean z of −0.05 to −0.01 and a spread of 0.93 to 0.98 against their own group, while against the study frequencies the mean distance from the middle grew from 0.74–0.78 to as much as 0.94 (Africa) and 0.89 (Americas). The effect sizes themselves still come from the study.

Rebuild the scores from a new export:

```sh
python3 scripts/gwas_scores.py select /local/path/ebi-associations.zip tmp/scores/selected.json
python3 scripts/gwas_scores.py resolve tmp/scores/selected.json tmp/scores/ensembl.json
python3 scripts/gwas_scores.py build tmp/scores/selected.json tmp/scores/ensembl.json catalog/gwas-scores.json "2026-10-29"
```

Traits left out on purpose: social outcomes (educational attainment, income, intelligence), because they mostly reflect environment and invite misreading; pooled measurements such as "protein measurement" or "fatty acid amount", whose associations mix different molecules; pigmentation scores, whose direction has no single meaning; and traits whose largest study has fewer than five independent variants.

## Sign a package

```sh
openssl genpkey -algorithm Ed25519 -out /private/path/catalog-key.pem
python3 scripts/build_catalog.py \
  --version 1.1.0 \
  --origin "Curated reference catalog" \
  --license "Apache-2.0" \
  --key /private/path/catalog-key.pem \
  --output my-catalog.rootscat
```

In **Data sources → Reference catalog**, enter the public key and open the package. Activation verifies the Ed25519 signature, SHA-256 checksum, origin, license, genome builds, and schema. An invalid package leaves the previous catalog active. The active catalog is session-scoped. Obtain third-party public keys from a trusted channel separate from the package.

## Add a published polygenic score

Pass `--add-pgs` with the harmonized TSV or TSV.GZ file for **PGS000001**, a published 77-variant breast cancer research model. The coefficients are not bundled. The additive raw score requires all 77 positions to match. The report states the validation population. Population percentiles, clinical validation, and individual disease probabilities remain outside the current implementation. [PGS000001](https://www.pgscatalog.org/score/PGS000001/) · [File format and licensing](https://www.pgscatalog.org/downloads/)

## Add GWAS associations

Download the **ontology-annotated v1.0.2 association export**. The builder reads the full ZIP or a TSV/TSV.GZ. [Ontology-to-chapter mapping](../catalog/gwas_topics.json) · [EMBL-EBI downloads](https://www.ebi.ac.uk/gwas/docs/file-downloads/) · [Field descriptions](https://www.ebi.ac.uk/gwas/docs/fileheaders/)

```sh
python3 scripts/build_catalog.py \
  --add-gwas /local/path/ebi-associations.zip \
  --hg38-to-hg19-chain /local/path/hg38ToHg19.over.chain.gz \
  --version 2026.11.02-gwas \
  --origin "NHGRI-EBI GWAS Catalog, 2026-11-02" \
  --license "EMBL-EBI Terms of Use" \
  --key /private/path/catalog-key.pem \
  --output gwas.rootscat
```

The builder keeps significant single-marker associations for mapped topics. It collapses duplicate rows for the same publication, marker, and term, and keeps up to 100 entries per topic by default. Use `--gwas-limit-per-topic` to set a limit between 1 and 300. Starter rules remain in the resulting package.

GWAS Catalog positions use GRCh38. The optional [UCSC chain](https://hgdownload.soe.ucsc.edu/goldenPath/hg38/liftOver/) maps unambiguous forward positions on the same chromosome to GRCh37. Without that chain, newly imported loci require GRCh38. A report association requires a matching rsID, position, and usable genotype. The UI and PDF show the study, reported trait, sample description, p-value, and effect where available. The user's effect allele and personal effect direction are undetermined.

The November 2, 2026 export yielded 4,153 associations across 46 topics under the default filter. The synthetic MyHeritage file matched 52 of them. Reference data and packages are stored locally. Original study descriptions and third-party catalog entries retain the language and terms supplied by their authors.
## Clinical reference files

Download the official ClinVar VCF for the same reference assembly as the raw DNA export. In **Data sources → ClinVar**, open its `.vcf` or `.vcf.gz` file. Roots Local matches diploid autosomal SNPs by assembly, chromosome, position, rsID, and compatible alleles. It shows matching alternate alleles with pathogenic, likely pathogenic, or conflicting germline classifications. The report preserves ClinVar's classification, review status, and available conflicting submissions. [NCBI ClinVar downloads](https://www.ncbi.nlm.nih.gov/clinvar/docs/downloads/)

After ClinVar, open the **Gene-Disease Validity Curations** CSV from ClinGen. Roots Local looks up single-gene ClinVar records when the gene symbol and the MONDO condition both agree. The report shows ClinGen evidence for the gene–disease relationship with its own source link. [ClinGen downloads](https://search.clinicalgenome.org/kb/downloads)

Independent confirmation is required for a clinical finding from consumer raw data. A missing match leaves the condition unresolved. Raw DNA and selected reference files stay on the device during the import. Select **Include ClinVar and ClinGen records** in the PDF settings to export the clinical annotations. Their source links can reveal a variant even when explicit allele details are hidden.

## Maternal lineage

Use a single mitochondrial HSD profile aligned to rCRS with the assayed positions identified in its range. The standard tabular kit file and the coverage report are separate inputs. Obtain an HSD profile independently from mitochondrial sequence results or a validated assay conversion. [Haplogrep input formats](https://haplogrep.readthedocs.io/en/latest/input-formats/)

The app now finds the maternal haplogroup itself (see 01.3 above). A Haplogrep result can still be imported, for example for a full mitochondrial sequence. Haplogrep needs Java, so it cannot run inside the browser. Run the helper on a computer, then open its JSON summary in the web app.

Download the Haplogrep 3.3.2 Linux archive and the PhyloTree rCRS 17.3 archive, then disconnect from the internet. The helper uses the cross-platform JAR in the Linux archive. Run it with Python 3.11 or newer and Java 21. The helper verifies both archive SHA-256 values before loading the local tree. Its output contains the candidates, version, reported range size, and counts of warnings and errors. [Haplogrep 3.3.2 release](https://github.com/genepi/haplogrep3/releases/tag/v3.3.2) · [PhyloTree rCRS 17.3 release](https://github.com/genepi/phylotree-rcrs-17/releases/tag/17.3)

```sh
python scripts/classify_mtdna.py \
  --input mitochondrial-profile.hsd \
  --tool-archive haplogrep3-3.3.2-linux.tar.gz \
  --tree-archive phylotree-rcrs-17.3.zip \
  --output maternal-result.json
```

Open the JSON in **Data sources → Maternal lineage** after opening the corresponding raw DNA profile. Check that the mtDNA input belongs to that profile. The haplogroup score measures fit to the tree. The app keeps the candidates visible when Haplogrep reports errors and labels the assignment unresolved. Select **Include imported mtDNA result** to add it to section 01.3 in the PDF. [Haplogrep quality checks](https://haplogrep.readthedocs.io/en/latest/errors-warnings/)

## Curated hair research

The starter catalog adds MC1R rs1805007 for pigmentation and TCHH rs11803731 for hair shape. The rules require matching rsID, position, forward-strand alleles used in the cited study, and the declared reference assembly. The app reports the study context, tested populations, and limits. [MC1R study](https://doi.org/10.1038/s41467-018-07691-z) · [TCHH study](https://doi.org/10.1016/j.ajhg.2009.10.009) · [dbSNP rs1805007](https://www.ncbi.nlm.nih.gov/snp/rs1805007) · [dbSNP rs11803731](https://www.ncbi.nlm.nih.gov/snp/rs11803731)
