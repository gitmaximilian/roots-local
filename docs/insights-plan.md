# Deeper insights: plan and status

Status: December 11, 2026. Goal: a person gets more out of their DNA file, sees what matters at a glance, and knows what to do next, without reading much and without knowing genetic terms.

Starting point: a whole-genome CRAM (about 2 GB from MyHeritage) changed nothing in the results. The app only counted reads at the catalog markers (`model.sequence`); no finding used it.

## Workstreams

| # | Workstream | Status |
|---|---|---|
| W1 | Next steps: link results to concrete actions | Done |
| W2 | Genotypes from the CRAM | Done, validated on synthetic data only |
| W3 | More catalog rules | Done in catalog 2.0.0: blood group, G6PD, APOL1, AR, IFNL3, see [catalogs](catalogs.md#interpretation-rules) |
| W4 | Medicine types from several genes (star alleles, diplotypes) | Done for DPYD, CYP3A5 and warfarin (VKORC1 + CYP2C9); CYP2D6 stays out |
| W5 | Calibrated scores (reference distribution instead of a normal approximation) | Done: the expected mean and spread come from allele frequencies matched to the ancestry estimate (gnomAD HGDP + 1000 Genomes) |
| W6 | Ancestry and haplogroups from the file itself | Done: six world groups, ancestry along the chromosomes for whole genomes, maternal and paternal haplogroups from PhyloTree and YFull |
| W7 | Own context: age, sex, lifestyle, medicines taken | Done: `crates/roots-core/src/context.rs`, kept in memory only |
| W8 | One evidence scale and plain language everywhere | Done: one scale file for the app and the PDF, plain texts for every rule |
| D | New design for the app and the PDF | Done, see [design.md](design.md) |

## W1: next steps

`catalog/actions.json` holds 27 actions. Each has an `id`, an `area`, `when` it is due, `who` does it (`self`, `doctor`, or `pharmacy`), whether it is `clinical`, a `title` (at most 60 characters), and a `short` explanation (at most 90 characters). English texts are in `catalog/result-strings.json`.

| When | Label | Actions |
|---|---|---|
| `now` | Now | 2 |
| `checkup` | At your next doctor's visit | 4 |
| `yearly` | Regularly | 2 |
| `situation` | If it applies to you | 7 |
| `habit` | Every day | 13 |

Two kinds of links lead to an action:

- **Rules.** `rules` maps 48 catalog rules to an action. A rule leads to its action only for results that carry a `tip` in the catalog, so a result that calls for nothing leads to nothing. All drug-response rules lead to the medicine pass.
- **Scores.** `scores` lists percentile thresholds, for example LDL cholesterol at or above 80 to *have blood lipids and Lp(a) measured*, the vitamin D score at or below 20 to *have vitamin D checked*, and the type 2 diabetes score at or above 80 to *sugar and movement habits*.

`crates/roots-core/src/overview.rs` builds the overview from the findings with a personal result:

- **Area of life.** Every report section belongs to one of eight areas: food and drink, heart and circulation, sleep and mind, exercise and body, medicines, looks and senses, origins, health.
- **Rank.** Confidence weight (3 for high, 2 for moderate, 1 for low) × (0.4 + how unusual the result is) × 2 if the result leads to an action. For a score, "unusual" is the distance of the percentile from 50; for a rule, it is 1 minus the share of people with the same result.
- **Steps.** Findings that lead to the same action are merged into one step. Its reasons list the findings, most important first.
- **Medical opt-in.** Without the medical opt-in, the app and the PDF drop clinical findings and every step that is clinical or has no reason left.

Tests: every action is used and has an English text, every rule with a tip leads to a step, every score trigger names an existing score, and every section maps to an area.

## W2: genotypes from the CRAM

The CRAM is read at every catalog marker and at every variant of the 150 built-in scores, about 41,000 positions. With the `.crai` index, positions within 250 kb are read as one region.

- **Genotype call.** For the two most frequent bases, the likelihood of the three possible genotypes is computed with a sequencing error rate of 1 % and equal prior weights. The genotype quality is the Phred-scaled probability that the best genotype is wrong, capped at 99.
- **Thresholds.** A call needs at least 8 reads and a quality of at least 20.
- **Merge.** Calls fill positions that the raw data file lacks or has no genotype for. Where both have a call, a matching call counts as confirmed; a different call counts as a conflict and the raw data file wins. Calls are complemented for raw data on the reverse strand. The CRAM is merged only if it uses the same reference genome as the raw data.
- **Display.** The app and the PDF state how many positions were checked, the median read depth, how many were called, and how many gaps were filled, values confirmed, and conflicts found.

Validation status: the caller and the merge are tested on synthetic reads. A comparison with `bcftools` genotypes on a consented real CRAM is still open. Until then the [implementation brief](implementation-brief.md) requirement to validate the method before relying on it is met only for synthetic data.

## Open workstreams

- **W3, more rules.** Candidates are listed in the [redesign plan](redesign-plan.md#2-categories). Each rule needs a verified plus-strand effect allele, GRCh37 and GRCh38 positions, and positive, negative, and unresolved tests.
- **W4, medicine types.** Combine the markers of CYP2C19, CYP2C9, and CYP2D6 into star-allele diplotypes and metabolizer types, following [PharmCAT](https://pharmcat.clinpgx.org/methods/). This needs phase or a validated haplotype method.
- **W5, calibrated scores.** Done: each effect-allele frequency is the mix of the six world group frequencies in the person's own shares, see [catalogs](catalogs.md#built-in-genetic-scores).
- **W6, ancestry.** Done: see [catalogs](catalogs.md#interpretation-rules).
- **W7, own context.** Done: age range, sex, smoking and twelve medicine groups, all optional. The engine moves the steps that fit to the front of their group and names the reason ("You are taking ibuprofen or celecoxib."); results never change. The context lives in the analysis session's memory and the PDF made from it; closing the tab drops it.
