//! Genetic scores per trait from independent GWAS Catalog lead variants.
//!
//! Each score uses one study, so all weights share a unit. The expected value
//! and spread come from the effect-allele frequencies. With an ancestry
//! estimate, each frequency is the mix of the six reference groups in the
//! person's own shares (catalog/score-reference.json), so the score is
//! compared with people of the same ancestry; otherwise the study frequency
//! is used and the comparison is with the study population. Linkage between
//! the variants is limited by keeping one variant per 500 kb when the data is
//! built.
use crate::analysis::{Check, Finding, Status};
use crate::catalog::{Confidence, Method, Trait};
use crate::import::{Build, Import, Variant};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

const DATA: &str = include_str!("../../../catalog/gwas-scores.json");
/// Effect-allele frequencies per world group, from gnomAD HGDP + 1000 Genomes.
const REFERENCE: &str = include_str!("../../../catalog/score-reference.json");
/// What each score measures and what a person can do, in everyday words.
const PLAIN: &str = include_str!("../../../catalog/score-plain.json");
/// Minimum number of genotyped loci, and minimum share of the score's loci.
const MIN_MATCHED: usize = 8;
const MIN_SHARE: f64 = 0.10;
/// Variants listed with each score, ordered by their contribution.
const SHOWN: usize = 8;

#[derive(Deserialize)]
struct Data {
    release: String,
    traits: Vec<ScoreTrait>,
}

/// rsID, chromosome, GRCh37 and GRCh38 position, effect and other allele on
/// the plus strand, signed weight, effect-allele frequency, gene, locus. Within
/// a locus the lead variant comes first, followed by stand-ins from the same
/// study for files that lack the lead.
type ScoreVariant = (String, String, u32, u32, char, char, f64, f64, String, u32);

#[derive(Deserialize)]
struct ScoreTrait {
    id: String,
    section: String,
    title: String,
    clinical: bool,
    disease: bool,
    accession: String,
    pmid: String,
    citation: String,
    sample: String,
    variants: Vec<ScoreVariant>,
}

/// The numbers behind a score finding. Shown with the conclusion.
#[derive(Clone, Debug, Serialize)]
pub struct ScoreDetail {
    pub matched: usize,
    pub total: usize,
    /// Estimated percentile in the study population, 0–100.
    pub percentile: Option<f64>,
    pub z: Option<f64>,
    /// True when the trait is a disease, false for a measurement.
    pub disease: bool,
    pub release: String,
    /// True when the comparison is with people of the person's own ancestry
    /// mix, false when it is with the study population.
    pub ancestry: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScorePlain {
    about: String,
    action: String,
}

fn plain() -> &'static HashMap<String, ScorePlain> {
    static PLAIN_SET: OnceLock<HashMap<String, ScorePlain>> = OnceLock::new();
    PLAIN_SET.get_or_init(|| serde_json::from_str(PLAIN).expect("valid built-in score texts"))
}

#[derive(Deserialize)]
struct Reference {
    groups: Vec<String>,
    /// rsID → counted allele and its frequency per group.
    variants: HashMap<String, (char, Vec<f64>)>,
}

fn reference() -> &'static Reference {
    static SET: OnceLock<Reference> = OnceLock::new();
    SET.get_or_init(|| serde_json::from_str(REFERENCE).expect("valid built-in score reference"))
}

/// The frequency of `effect` for a person with these group shares, or None
/// when the variant has no reference frequencies.
fn mixed_frequency(rsid: &str, effect: char, shares: &HashMap<String, f64>) -> Option<f64> {
    let set = reference();
    let (counted, freqs) = set.variants.get(rsid)?;
    let f: f64 = set.groups.iter().zip(freqs).map(|(g, f)| shares.get(g).copied().unwrap_or(0.0) * f).sum();
    let total: f64 = set.groups.iter().map(|g| shares.get(g).copied().unwrap_or(0.0)).sum();
    if total <= 0.0 {
        return None;
    }
    let f = (f / total).clamp(0.001, 0.999);
    Some(if *counted == effect { f } else { 1.0 - f })
}

fn data() -> &'static Data {
    static DATA_SET: OnceLock<Data> = OnceLock::new();
    DATA_SET.get_or_init(|| serde_json::from_str(DATA).expect("valid built-in GWAS scores"))
}

pub fn release() -> &'static str {
    &data().release
}

pub fn count() -> usize {
    data().traits.len()
}

const MEASURE: [&str; 5] = [
    "Dein Score ist niedriger als bei den meisten Menschen in der Studie. Das deutet leicht auf niedrigere Werte hin.",
    "Dein Score liegt etwas unter der Mitte der Studienpopulation.",
    "Dein Score liegt im mittleren Bereich der Studienpopulation.",
    "Dein Score liegt etwas über der Mitte der Studienpopulation.",
    "Dein Score ist höher als bei den meisten Menschen in der Studie. Das deutet leicht auf höhere Werte hin.",
];
const DISEASE: [&str; 5] = [
    "Dein Score ist niedriger als bei den meisten Menschen in der Studie. Über dein persönliches Risiko sagt das wenig.",
    "Dein Score liegt etwas unter der Mitte der Studienpopulation. Über dein persönliches Risiko sagt das wenig.",
    "Dein Score liegt im mittleren Bereich der Studienpopulation.",
    "Dein Score liegt etwas über der Mitte der Studienpopulation. Über dein persönliches Risiko sagt das wenig.",
    "Dein Score ist höher als bei den meisten Menschen in der Studie. Das ist keine Diagnose und sagt wenig über dein persönliches Risiko.",
];
pub const SUMMARY: &str = "Der Score fasst unabhängige Varianten aus der größten Studie zu diesem Merkmal im GWAS-Katalog zusammen. Jede Variante zählt mit ihrem Effekt aus der Studie.";
pub const LIMITS: &str = "Ein genetischer Score erklärt meist nur einen kleinen Teil der Unterschiede zwischen Menschen. Lebensstil, Umwelt und seltene Varianten fehlen. Der Vergleich gilt für die Studienpopulation, meist europäischer Abstammung, und ist keine Diagnose.";
pub const LIMITS_MATCHED: &str = "Ein genetischer Score erklärt meist nur einen kleinen Teil der Unterschiede zwischen Menschen. Lebensstil, Umwelt und seltene Varianten fehlen. Verglichen wird mit Menschen deiner Herkunftsmischung. Die Effekte stammen aber aus der Studie, meist mit Menschen europäischer Abstammung, und passen für andere Herkunft weniger gut. Keine Diagnose.";
const MEASURE_MATCHED: [&str; 5] = [
    "Dein Score ist niedriger als bei den meisten Menschen deiner Herkunft. Das deutet leicht auf niedrigere Werte hin.",
    "Dein Score liegt etwas unter der Mitte bei Menschen deiner Herkunft.",
    "Dein Score liegt im mittleren Bereich bei Menschen deiner Herkunft.",
    "Dein Score liegt etwas über der Mitte bei Menschen deiner Herkunft.",
    "Dein Score ist höher als bei den meisten Menschen deiner Herkunft. Das deutet leicht auf höhere Werte hin.",
];
const DISEASE_MATCHED: [&str; 5] = [
    "Dein Score ist niedriger als bei den meisten Menschen deiner Herkunft. Über dein persönliches Risiko sagt das wenig.",
    "Dein Score liegt etwas unter der Mitte bei Menschen deiner Herkunft. Über dein persönliches Risiko sagt das wenig.",
    "Dein Score liegt im mittleren Bereich bei Menschen deiner Herkunft.",
    "Dein Score liegt etwas über der Mitte bei Menschen deiner Herkunft. Über dein persönliches Risiko sagt das wenig.",
    "Dein Score ist höher als bei den meisten Menschen deiner Herkunft. Das ist keine Diagnose und sagt wenig über dein persönliches Risiko.",
];
const MESSAGE_MATCHED: &str = "Die Kopien der Effektallele wurden aus der Rohdatei gezählt, mit den Effekten der Studie gewichtet und mit dem Durchschnitt verglichen, der bei deiner Herkunftsmischung zu erwarten ist.";
/// Everyday headline per score range, for measurements and for diseases.
const MEASURE_HEADLINE: [&str; 5] = [
    "Genetisch eher niedrigere Werte",
    "Genetisch leicht unter dem Durchschnitt",
    "Genetisch im Durchschnitt",
    "Genetisch leicht über dem Durchschnitt",
    "Genetisch eher höhere Werte",
];
const DISEASE_HEADLINE: [&str; 5] = [
    "Genetische Veranlagung eher niedriger",
    "Genetische Veranlagung leicht unter dem Durchschnitt",
    "Genetische Veranlagung im Durchschnitt",
    "Genetische Veranlagung leicht über dem Durchschnitt",
    "Genetische Veranlagung eher höher",
];
/// What every score can and cannot say.
pub const PLAIN_BACKGROUND: &str = "Ein Score zählt viele kleine Erbanlagen zusammen, die in einer großen Studie mit dem Merkmal zusammenhingen. Er erklärt meist nur einen kleinen Teil der Unterschiede zwischen Menschen; Lebensstil, Umwelt und seltene Varianten fehlen. Deshalb liegen viele Menschen mit hohem Score im Alltag im Durchschnitt und umgekehrt.";
pub const EVIDENCE: &str = "Genetischer Score aus einer genomweiten Assoziationsstudie";
const MESSAGE: &str = "Die Kopien der Effektallele wurden aus der Rohdatei gezählt, mit den Effekten der Studie gewichtet und mit dem Durchschnitt verglichen, der aus den Allelfrequenzen zu erwarten ist.";
const TOO_FEW: &str = "Zu wenige Varianten dieses Scores sind in der Rohdatei enthalten, um ihn auszuwerten.";

/// Standard normal distribution function (Abramowitz and Stegun 7.1.26).
fn phi(z: f64) -> f64 {
    let x = z.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let poly = t
        * (0.254_829_592
            + t * (-0.284_496_736 + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    let erf = 1.0 - poly * (-x * x).exp();
    if z >= 0.0 { 0.5 * (1.0 + erf) } else { 0.5 * (1.0 - erf) }
}

fn category(z: f64) -> usize {
    match z {
        z if z <= -1.2816 => 0,
        z if z <= -0.5244 => 1,
        z if z < 0.5244 => 2,
        z if z < 1.2816 => 3,
        _ => 4,
    }
}

fn complement(base: char) -> char {
    match base {
        'A' => 'T',
        'T' => 'A',
        'C' => 'G',
        'G' => 'C',
        other => other,
    }
}

/// Every score variant as a catalog-style marker, for reading genotypes from a
/// CRAM file. Each position appears once.
pub fn markers() -> Vec<crate::catalog::Marker> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for score in &data().traits {
        for (rsid, chromosome, old, new, effect, other, _, _, gene, _) in &score.variants {
            if seen.insert((chromosome.clone(), *old)) {
                out.push(crate::catalog::Marker(
                    rsid.clone(),
                    gene.clone(),
                    chromosome.clone(),
                    *old,
                    *new,
                    format!("{effect}{other}"),
                ));
            }
        }
    }
    out
}

/// Scores every built-in trait against the study population.
pub fn evaluate(data: &Import) -> Vec<Finding> {
    evaluate_with(data, None)
}

/// Scores every built-in trait; with ancestry shares by group id, against
/// people of the same ancestry mix.
pub fn evaluate_with(data: &Import, shares: Option<&HashMap<String, f64>>) -> Vec<Finding> {
    let Some(build) = data.build else {
        return Vec::new();
    };
    let set = self::data();
    let reverse = data.strand == "Rückwärtsstrang";
    let wanted: std::collections::HashSet<(&str, u32)> = set
        .traits
        .iter()
        .flat_map(|t| t.variants.iter())
        .map(|v| (v.1.as_str(), if build == Build::Grch37 { v.2 } else { v.3 }))
        .collect();
    // Rows at a wanted position; conflicting rows invalidate the position.
    let mut rows: HashMap<(&str, u32), Option<&Variant>> = HashMap::new();
    for row in &data.rows {
        let key = (row.chromosome.as_str(), row.position);
        if wanted.contains(&key) {
            rows.entry(key)
                .and_modify(|seen| {
                    if seen.is_some_and(|s| s.alleles != row.alleles) {
                        *seen = None;
                    }
                })
                .or_insert(Some(row));
        }
    }
    set.traits
        .iter()
        .filter_map(|score| {
            let mut sum = 0.0;
            let mut mean = 0.0;
            let mut variance = 0.0;
            let mut contributions = Vec::new();
            let mut used = std::collections::HashSet::new();
            for (rsid, chromosome, old, new, effect, other, weight, frequency, gene, locus) in &score.variants {
                if used.contains(locus) {
                    continue;
                }
                let position = if build == Build::Grch37 { *old } else { *new };
                let Some(Some(row)) = rows.get(&(chromosome.as_str(), position)) else {
                    continue;
                };
                if row.id.starts_with("rs") && row.id != *rsid {
                    continue;
                }
                let Some(call) = row.alleles.as_deref() else {
                    continue;
                };
                let bases: Vec<char> = call
                    .chars()
                    .map(|b| if reverse { complement(b) } else { b })
                    .collect();
                if bases.len() != 2 || !bases.iter().all(|b| b == effect || b == other) {
                    continue;
                }
                used.insert(*locus);
                let frequency = shares.and_then(|q| mixed_frequency(rsid, *effect, q)).unwrap_or(*frequency);
                let copies = bases.iter().filter(|b| *b == effect).count() as f64;
                sum += copies * weight;
                mean += 2.0 * frequency * weight;
                variance += 2.0 * frequency * (1.0 - frequency) * weight * weight;
                let mut genotype = bases.clone();
                genotype.sort_unstable();
                contributions.push((
                    ((copies - 2.0 * frequency) * weight).abs(),
                    Check {
                        id: rsid.clone(),
                        gene: gene.clone(),
                        coordinate: Some(format!("{chromosome}:{position}")),
                        call: Some(genotype.into_iter().collect()),
                        status: if (copies - 2.0 * frequency) * weight >= 0.0 {
                            "Erhöht den Score"
                        } else {
                            "Senkt den Score"
                        },
                    },
                ));
            }
            let matched = contributions.len();
            if matched == 0 {
                return None;
            }
            let total = score.variants.iter().map(|v| v.9).collect::<std::collections::HashSet<_>>().len();
            let enough = matched >= MIN_MATCHED
                && matched as f64 >= MIN_SHARE * total as f64
                && variance > 0.0;
            let z = enough.then(|| (sum - mean) / variance.sqrt());
            contributions.sort_by(|a, b| b.0.total_cmp(&a.0));
            let checks = contributions.into_iter().take(SHOWN).map(|(_, c)| c).collect();
            let matched_ancestry = shares.is_some();
            let texts = match (score.disease, matched_ancestry) {
                (true, true) => &DISEASE_MATCHED,
                (true, false) => &DISEASE,
                (false, true) => &MEASURE_MATCHED,
                (false, false) => &MEASURE,
            };
            let headlines = if score.disease { &DISEASE_HEADLINE } else { &MEASURE_HEADLINE };
            let words = plain().get(&score.id)?;
            Some(Finding {
                item: Trait {
                    id: score.id.clone(),
                    section: score.section.clone(),
                    title: score.title.clone(),
                    markers: Vec::new(),
                    method: Method::Score,
                    evidence: EVIDENCE.into(),
                    summary: SUMMARY.into(),
                    limits: if matched_ancestry { LIMITS_MATCHED } else { LIMITS }.into(),
                    population: score.sample.clone(),
                    sources: vec![
                        (score.citation.clone(), format!("https://pubmed.ncbi.nlm.nih.gov/{}/", score.pmid)),
                        (
                            format!("GWAS Catalog · {}", score.accession),
                            format!("https://www.ebi.ac.uk/gwas/studies/{}", score.accession),
                        ),
                    ],
                    require_identifier: true,
                    cross: Vec::new(),
                    study: None,
                    outcomes: Vec::new(),
                    effect: None,
                    clinical: score.clinical,
                    questions: Vec::new(),
                    plain: Some(crate::catalog::Plain {
                        about: words.about.clone(),
                        action: words.action.clone(),
                        background: Some(PLAIN_BACKGROUND.into()),
                        numbers: None,
                    }),
                    gene: None,
                    area: None,
                },
                status: if enough { Status::Personal } else { Status::Missing },
                message: match (enough, matched_ancestry) {
                    (false, _) => TOO_FEW,
                    (true, true) => MESSAGE_MATCHED,
                    (true, false) => MESSAGE,
                }
                .into(),
                checks,
                conclusion: z.map(|z| texts[category(z)].to_owned()),
                meaning: None,
                headline: z.map(|z| headlines[category(z)].to_owned()),
                share: None,
                tip: None,
                confidence: enough.then_some(Confidence::Low),
                dosage: None,
                score: Some(ScoreDetail {
                    matched,
                    total,
                    // The normal approximation is coarse in the tails, so the
                    // estimate is reported between the 1st and 99th percentile.
                    percentile: z.map(|z| ((phi(z) * 1000.0).round() / 10.0).clamp(1.0, 99.0)),
                    z: z.map(|z| (z * 100.0).round() / 100.0),
                    disease: score.disease,
                    release: set.release.clone(),
                    ancestry: matched_ancestry,
                }),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_distribution() {
        assert!((phi(0.0) - 0.5).abs() < 1e-7);
        assert!((phi(1.96) - 0.975).abs() < 1e-4);
        assert!((phi(-1.2816) - 0.1).abs() < 1e-3);
    }

    #[test]
    fn every_score_has_plain_texts() {
        let texts = plain();
        assert_eq!(texts.len(), data().traits.len());
        for score in &data().traits {
            let words = texts.get(&score.id).unwrap_or_else(|| panic!("{}", score.id));
            assert!(words.about.chars().count() <= 400 && words.action.chars().count() <= 600, "{}", score.id);
        }
    }

    /// People drawn from one group's frequencies land around the middle when
    /// compared with their own group, for every group.
    #[test]
    fn ancestry_matched_scores_are_centred() {
        let set = reference();
        let mut seed = 11u64;
        let mut unit = move || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        for (g, id) in set.groups.iter().enumerate() {
            let shares: HashMap<String, f64> = [(id.clone(), 1.0)].into();
            let (mut matched, mut study) = (Vec::new(), Vec::new());
            for _ in 0..10 {
                let mut rows = Vec::new();
                for score in &data().traits {
                    for v in &score.variants {
                        let Some((counted, freqs)) = set.variants.get(&v.0) else { continue };
                        let other = if *counted == v.4 { v.5 } else { v.4 };
                        let call: String = (0..2).map(|_| if unit() < freqs[g] { *counted } else { other }).collect();
                        rows.push(Variant { id: v.0.clone(), chromosome: v.1.clone(), position: v.2, alleles: Some(call) });
                    }
                }
                let import = Import {
                    build: Some(Build::Grch37),
                    assumed_build: false,
                    source: None,
                    format: "test",
                    strand: "Vorwärtsstrang",
                    rows,
                    skipped: 0,
                };
                matched.extend(evaluate_with(&import, Some(&shares)).iter().filter_map(|f| f.score.as_ref()?.z));
                study.extend(evaluate(&import).iter().filter_map(|f| f.score.as_ref()?.z));
            }
            let mean = |z: &[f64]| z.iter().sum::<f64>() / z.len() as f64;
            let spread = |z: &[f64]| (z.iter().map(|x| (x - mean(z)).powi(2)).sum::<f64>() / z.len() as f64).sqrt();
            let off = |z: &[f64]| z.iter().map(|x| x.abs()).sum::<f64>() / z.len() as f64;
            eprintln!(
                "{id}: matched mean z {:.2}, sd {:.2}, mean |z| {:.2}; study mean |z| {:.2}",
                mean(&matched),
                spread(&matched),
                off(&matched),
                off(&study)
            );
            assert!(mean(&matched).abs() < 0.15 && (0.8..1.2).contains(&spread(&matched)), "{id}");
        }
    }

    #[test]
    fn built_in_scores_are_consistent() {
        let set = data();
        assert!(set.traits.len() >= 100);
        for score in &set.traits {
            let loci: std::collections::HashSet<_> = score.variants.iter().map(|v| v.9).collect();
            assert!(loci.len() >= 5, "{}", score.id);
            for v in &score.variants {
                assert!(v.4 != v.5 && "ACGT".contains(v.4) && "ACGT".contains(v.5), "{} {}", score.id, v.0);
                assert!(complement(v.4) != v.5, "strand-symmetric {} {}", score.id, v.0);
                assert!(v.6.is_finite() && v.6 != 0.0 && (0.0..1.0).contains(&v.7), "{} {}", score.id, v.0);
            }
        }
    }
}
