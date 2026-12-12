//! Continental ancestry estimate from the file itself.
//!
//! Supervised admixture with fixed reference allele frequencies from four
//! 1000 Genomes super-populations (Africa, Europe, East Asia, South Asia),
//! the same model ADMIXTURE uses in projection mode (Alexander et al. 2009).
//! The shares come from an EM algorithm; the range comes from resampling the
//! markers (bootstrap). Strand-symmetric markers are left out when the data is
//! built, so a reverse-strand file can be read by complementing its calls.
use crate::analysis::{Check, Finding, Status};
use crate::catalog::{Confidence, Method, Plain, Trait};
use crate::import::{Build, Import};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

const DATA: &str = include_str!("../../../catalog/ancestry.json");
const MIN_MARKERS: usize = 300;
const ITERATIONS: usize = 300;
const BOOTSTRAP: usize = 40;

#[derive(Deserialize)]
struct Set {
    groups: Vec<String>,
    /// rsID, chromosome, GRCh37 and GRCh38 position, counted and other allele
    /// on the plus strand, frequency of the counted allele per group.
    variants: Vec<(String, String, u32, u32, char, char, Vec<f64>)>,
    /// How much the bootstrap range is widened so that it holds the true
    /// share nine times in ten in simulations (scripts/calibrate_ancestry.py).
    #[serde(default = "one")]
    scale: f64,
}

fn one() -> f64 {
    1.0
}

#[derive(Deserialize)]
struct Data {
    release: String,
    #[serde(flatten)]
    world: Set,
    /// Three parts of Europe, read only for mostly European ancestry.
    europe: Option<Set>,
}

/// European share from which the split within Europe is shown.
const EUROPE_FROM: f64 = 0.8;
/// The split within Europe is shown only when its leading range is narrower than this.
const EUROPE_WIDEST: f64 = 0.6;

fn data() -> &'static Data {
    static SET: OnceLock<Data> = OnceLock::new();
    SET.get_or_init(|| serde_json::from_str(DATA).expect("valid built-in ancestry data"))
}

pub fn release() -> &'static str {
    &data().release
}

/// Group labels in German, in data order.
const LABELS: [&str; 4] = ["Afrika", "Europa", "Ostasien", "Südasien"];
const HEADLINES: [&str; 4] = [
    "Deine Vorfahren stammen vor allem aus Afrika",
    "Deine Vorfahren stammen vor allem aus Europa",
    "Deine Vorfahren stammen vor allem aus Ostasien",
    "Deine Vorfahren stammen vor allem aus Südasien",
];
const MIXED: &str = "Deine Vorfahren stammen aus mehreren Weltregionen";

fn complement(base: char) -> char {
    match base {
        'A' => 'T',
        'T' => 'A',
        'C' => 'G',
        'G' => 'C',
        other => other,
    }
}

/// Shares per group for genotypes given as copies of the counted allele.
fn estimate(markers: &[(u8, &[f64])], groups: usize) -> Vec<f64> {
    let mut q = vec![1.0 / groups as f64; groups];
    for _ in 0..ITERATIONS {
        let mut next = vec![0.0; groups];
        let mut total = 0.0;
        for (copies, freqs) in markers {
            for (count, counted) in [(*copies as f64, true), (2.0 - *copies as f64, false)] {
                if count == 0.0 {
                    continue;
                }
                let weights: Vec<f64> = (0..groups)
                    .map(|k| {
                        let p = freqs[k].clamp(0.001, 0.999);
                        q[k] * if counted { p } else { 1.0 - p }
                    })
                    .collect();
                let sum: f64 = weights.iter().sum();
                if sum <= 0.0 {
                    continue;
                }
                for k in 0..groups {
                    next[k] += count * weights[k] / sum;
                }
                total += count;
            }
        }
        let updated: Vec<f64> = next.iter().map(|v| v / total).collect();
        let change: f64 = updated.iter().zip(&q).map(|(a, b)| (a - b).abs()).sum();
        q = updated;
        if change < 1e-7 {
            break;
        }
    }
    q
}

/// A small deterministic generator, so the range is the same on every run.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self, bound: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % bound as u64) as usize
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Estimate {
    pub markers: usize,
    /// Share, low and high end of the 90 % range per group, from 0 to 1.
    pub shares: Vec<(f64, f64, f64)>,
}

pub fn calculate(data: &Import) -> Option<Estimate> {
    run(data, &self::data().world)
}

/// Shares of North-West Europe, Finland and Southern Europe.
pub fn calculate_europe(data: &Import) -> Option<Estimate> {
    run(data, self::data().europe.as_ref()?)
}

fn run(data: &Import, set: &Set) -> Option<Estimate> {
    let build = data.build?;
    let reverse = data.strand == "Rückwärtsstrang";
    let wanted: HashMap<(&str, u32), usize> = set
        .variants
        .iter()
        .enumerate()
        .map(|(i, v)| ((v.1.as_str(), if build == Build::Grch37 { v.2 } else { v.3 }), i))
        .collect();
    let mut seen: HashMap<usize, Option<u8>> = HashMap::new();
    for row in &data.rows {
        let Some(&index) = wanted.get(&(row.chromosome.as_str(), row.position)) else {
            continue;
        };
        let variant = &set.variants[index];
        if row.id.starts_with("rs") && row.id != variant.0 {
            continue;
        }
        let copies = row.alleles.as_deref().and_then(|call| {
            let bases: Vec<char> = call.chars().map(|b| if reverse { complement(b) } else { b }).collect();
            (bases.len() == 2 && bases.iter().all(|b| *b == variant.4 || *b == variant.5))
                .then(|| bases.iter().filter(|b| **b == variant.4).count() as u8)
        });
        seen.entry(index)
            .and_modify(|previous| {
                if *previous != copies {
                    *previous = None;
                }
            })
            .or_insert(copies);
    }
    let mut markers: Vec<(u8, &[f64])> = seen
        .into_iter()
        .filter_map(|(index, copies)| copies.map(|c| (c, set.variants[index].6.as_slice())))
        .collect();
    if markers.len() < MIN_MARKERS {
        return None;
    }
    markers.sort_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
    let groups = set.groups.len();
    let point = estimate(&markers, groups);
    let mut rng = Lcg(0x5eed_2026_1211);
    let mut samples: Vec<Vec<f64>> = vec![Vec::with_capacity(BOOTSTRAP); groups];
    for _ in 0..BOOTSTRAP {
        let resampled: Vec<(u8, &[f64])> = (0..markers.len()).map(|_| markers[rng.next(markers.len())]).collect();
        for (k, share) in estimate(&resampled, groups).into_iter().enumerate() {
            samples[k].push(share);
        }
    }
    let shares = point
        .iter()
        .zip(samples.iter_mut())
        .map(|(&share, values)| {
            values.sort_by(f64::total_cmp);
            let low = values[(BOOTSTRAP as f64 * 0.05) as usize].min(share);
            let high = values[((BOOTSTRAP as f64 * 0.95) as usize).min(BOOTSTRAP - 1)].max(share);
            (
                share,
                (share - set.scale * (share - low)).max(0.0),
                (share + set.scale * (high - share)).min(1.0),
            )
        })
        .collect();
    Some(Estimate { markers: markers.len(), shares })
}

/// One region of the estimate, for the chart.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Region {
    /// AFR, EUR, EAS or SAS.
    pub id: String,
    pub share: f64,
    pub low: f64,
    pub high: f64,
}

/// The estimate as numbers for the chart and the map.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct View {
    pub markers: usize,
    pub regions: Vec<Region>,
    /// The split within Europe, for mostly European ancestry.
    pub europe: Option<Vec<Region>>,
}

fn regions(estimate: &Estimate, set: &Set) -> Vec<Region> {
    estimate
        .shares
        .iter()
        .zip(&set.groups)
        .map(|(&(share, low, high), id)| Region { id: id.clone(), share, low, high })
        .collect()
}

/// Every reference position of both sets, so a whole-genome file reads them all.
pub fn markers() -> Vec<crate::catalog::Marker> {
    let set = data();
    let mut seen = std::collections::HashSet::new();
    set.world
        .variants
        .iter()
        .chain(set.europe.iter().flat_map(|e| e.variants.iter()))
        .filter(|v| seen.insert((v.1.clone(), v.2)))
        .map(|v| crate::catalog::Marker(v.0.clone(), String::new(), v.1.clone(), v.2, v.3, format!("{}{}", v.4, v.5)))
        .collect()
}

/// The finding and the chart numbers from one estimate.
pub fn analyse(data: &Import) -> (Vec<Finding>, Option<View>) {
    let estimate = calculate(data);
    let set = self::data();
    let europe = estimate
        .as_ref()
        .filter(|e| set.world.groups.iter().position(|g| g == "EUR").is_some_and(|k| e.shares[k].0 >= EUROPE_FROM))
        .and_then(|_| Some((calculate_europe(data)?, set.europe.as_ref()?)))
        .map(|(e, s)| regions(&e, s))
        .filter(|r| {
            r.iter()
                .max_by(|a, b| a.share.total_cmp(&b.share))
                .is_some_and(|best| best.high - best.low < EUROPE_WIDEST)
        });
    let view = estimate.as_ref().map(|e| View {
        markers: e.markers,
        regions: regions(e, &set.world),
        europe: europe.clone(),
    });
    (findings_for(estimate, europe.as_deref()), view)
}

pub const ID: &str = "genome-ancestry";
const TITLE: &str = "Herkunft: deine eigene Schätzung";
const EVIDENCE: &str = "Schätzung aus Referenzfrequenzen";
const SUMMARY: &str = "Für jede Weltregion ist bekannt, wie häufig eine Variante dort vorkommt. Aus deinen Genotypen an vielen solchen Stellen schätzt das Modell, welcher Anteil deiner Vorfahren aus welcher Region stammt.";
const LIMITS: &str = "Es gibt nur vier große Referenzregionen. Amerika, Ozeanien und Nordafrika und der Nahe Osten fehlen als eigene Gruppen und erscheinen als Mischung. Innerhalb Europas unterscheidet das Modell nur grob Nord- und Westeuropa, Finnland und Südeuropa, und nur bei überwiegend europäischer Herkunft. Länder oder Volksgruppen lassen sich so nicht unterscheiden.";
const POPULATION: &str = "1000 Genomes: Afrika, Europa, Ostasien und Südasien";
const MESSAGE: &str = "Die Anteile wurden mit festen Referenzfrequenzen geschätzt. Der Bereich enthält den wahren Anteil in Simulationen in 9 von 10 Fällen.";
const TOO_FEW: &str = "Die Datei enthält zu wenige Referenzstellen für eine Herkunftsschätzung.";
const ABOUT: &str = "Aus welchen großen Weltregionen deine Vorfahren stammen, geschätzt direkt aus deiner Datei. Anders als bei Testanbietern gibt es keine Länder, dafür bleibt alles auf deinem Gerät.";
const ACTION: &str = "Nichts zu tun. Die Schätzung hilft, andere Ergebnisse einzuordnen: Viele Studien stammen aus Europa und passen für andere Herkunft weniger gut.";
const MIXED_MEANING: &str = "Mehrere Regionen haben einen deutlichen Anteil. Das ist bei vielen Menschen so, etwa wenn Eltern aus verschiedenen Weltregionen stammen.";
const MAIN_MEANING: &str = "Der größte Teil deiner Vorfahren stammt aus einer Weltregion. Kleine Anteile anderer Regionen liegen oft im Rahmen der Messungenauigkeit.";

fn percent(value: f64) -> String {
    format!("{} %", (value * 100.0).round() as i64)
}

pub fn evaluate(data: &Import) -> Vec<Finding> {
    analyse(data).0
}

const EUROPE_LABELS: [(&str, &str); 3] = [
    ("NWE", "Nord- und Westeuropa"),
    ("FIN", "Finnland"),
    ("SEU", "Südeuropa"),
];

fn findings_for(estimate: Option<Estimate>, europe: Option<&[Region]>) -> Vec<Finding> {
    let (status, message, checks, headline, meaning, conclusion) = match &estimate {
        Some(e) => {
            let mut order: Vec<usize> = (0..e.shares.len()).collect();
            order.sort_by(|a, b| e.shares[*b].0.total_cmp(&e.shares[*a].0));
            let top = order[0];
            let checks = order
                .iter()
                .map(|&k| {
                    let (share, low, high) = e.shares[k];
                    Check {
                        id: LABELS[k].to_owned(),
                        gene: String::new(),
                        coordinate: None,
                        call: Some(format!("{} ({}–{})", percent(share), percent(low), percent(high))),
                        status: "Geschätzt",
                    }
                })
                .collect();
            let mut checks: Vec<Check> = checks;
            for region in europe.unwrap_or_default() {
                let label = EUROPE_LABELS.iter().find(|(id, _)| *id == region.id).map_or(region.id.as_str(), |(_, l)| l);
                checks.push(Check {
                    id: format!("Europa: {label}"),
                    gene: String::new(),
                    coordinate: None,
                    call: Some(format!("{} ({}–{})", percent(region.share), percent(region.low), percent(region.high))),
                    status: "Hinweis",
                });
            }
            let main = e.shares[top].0 >= 0.7;
            (
                Status::Personal,
                MESSAGE,
                checks,
                if main { HEADLINES[top] } else { MIXED },
                if main { MAIN_MEANING } else { MIXED_MEANING },
                if main { HEADLINES[top] } else { MIXED },
            )
        }
        None => (Status::Missing, TOO_FEW, Vec::new(), "", "", ""),
    };
    let personal = status == Status::Personal;
    vec![Finding {
        item: Trait {
            id: ID.into(),
            section: "01.1".into(),
            title: TITLE.into(),
            markers: Vec::new(),
            method: Method::Genome,
            evidence: EVIDENCE.into(),
            summary: SUMMARY.into(),
            limits: LIMITS.into(),
            population: POPULATION.into(),
            sources: vec![
                (
                    "1000 Genomes Project · Nature (2015)".into(),
                    "https://pubmed.ncbi.nlm.nih.gov/26432245/".into(),
                ),
                (
                    "Alexander et al. · Genome Research (2009)".into(),
                    "https://pubmed.ncbi.nlm.nih.gov/19648217/".into(),
                ),
            ],
            require_identifier: false,
            cross: Vec::new(),
            study: None,
            outcomes: Vec::new(),
            effect: None,
            clinical: false,
            questions: vec!["Woher stammen meine Vorfahren?".into()],
            plain: Some(Plain {
                about: ABOUT.into(),
                action: ACTION.into(),
                background: None,
                numbers: None,
            }),
            gene: None,
            area: None,
        },
        status,
        message: message.into(),
        checks,
        conclusion: personal.then(|| conclusion.to_owned()),
        meaning: personal.then(|| meaning.to_owned()),
        headline: personal.then(|| headline.to_owned()),
        share: None,
        tip: None,
        confidence: personal.then_some(Confidence::Moderate),
        dosage: None,
        score: None,
    }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::Variant;

    #[test]
    fn data_is_consistent() {
        let set = &data().world;
        assert_eq!(set.groups, ["AFR", "EUR", "EAS", "SAS"]);
        assert!(set.variants.len() >= MIN_MARKERS * 2);
        for v in &set.variants {
            assert!(v.4 != v.5 && complement(v.4) != v.5, "{}", v.0);
            assert_eq!(v.6.len(), 4, "{}", v.0);
            assert!(v.6.iter().all(|f| (0.0..=1.0).contains(f)), "{}", v.0);
        }
    }

    #[test]
    fn em_recovers_a_known_mixture() {
        // Two groups with clearly different frequencies; genotypes drawn as
        // the expected copies of a 75/25 mixture.
        let a = [0.9, 0.1];
        let b = [0.1, 0.9];
        let mut markers = Vec::new();
        for i in 0..400 {
            let freqs: &[f64] = if i % 2 == 0 { &a } else { &b };
            let p = 0.75 * freqs[0] + 0.25 * freqs[1];
            let copies = if i % 4 < 2 { (2.0 * p).round() as u8 } else { (2.0 * p).floor() as u8 };
            markers.push((copies, freqs));
        }
        let q = estimate(&markers, 2);
        assert!((q[0] + q[1] - 1.0).abs() < 1e-9);
        assert!(q[0] > 0.6, "{q:?}");
    }

    fn import_for(group: usize) -> Import {
        // The most likely genotype of each reference marker for one group.
        let rows = data()
            .world
            .variants
            .iter()
            .map(|v| {
                let p = v.6[group];
                let copies = if p > 0.65 { 2 } else if p > 0.35 { 1 } else { 0 };
                let call: String = std::iter::repeat_n(v.4, copies).chain(std::iter::repeat_n(v.5, 2 - copies)).collect();
                Variant { id: v.0.clone(), chromosome: v.1.clone(), position: v.2, alleles: Some(call) }
            })
            .collect();
        Import {
            build: Some(Build::Grch37),
            assumed_build: false,
            source: None,
            format: "test",
            strand: "Vorwärtsstrang",
            rows,
            skipped: 0,
        }
    }

    #[test]
    fn each_reference_group_is_found() {
        for group in 0..4 {
            let estimate = calculate(&import_for(group)).expect("enough markers");
            let best = (0..4).max_by(|a, b| estimate.shares[*a].0.total_cmp(&estimate.shares[*b].0)).unwrap();
            assert_eq!(best, group, "{:?}", estimate.shares);
            assert!(estimate.shares[group].0 > 0.7, "{:?}", estimate.shares);
        }
    }

    #[test]
    fn europe_is_split_for_european_ancestry() {
        // World markers at European frequencies, Europe markers at Finnish ones.
        let mut file = import_for(1);
        let europe = data().europe.as_ref().expect("europe set");
        let fin = europe.groups.iter().position(|g| g == "FIN").unwrap();
        let taken: std::collections::HashSet<u32> = file.rows.iter().map(|r| r.position).collect();
        for v in &europe.variants {
            if taken.contains(&v.2) {
                continue;
            }
            let p = v.6[fin];
            let copies = if p > 0.65 { 2 } else if p > 0.35 { 1 } else { 0 };
            let call: String = std::iter::repeat_n(v.4, copies).chain(std::iter::repeat_n(v.5, 2 - copies)).collect();
            file.rows.push(Variant { id: v.0.clone(), chromosome: v.1.clone(), position: v.2, alleles: Some(call) });
        }
        let (_, view) = analyse(&file);
        let split = view.unwrap().europe.expect("split shown");
        let best = split.iter().max_by(|a, b| a.share.total_cmp(&b.share)).unwrap();
        assert_eq!(best.id, "FIN", "{split:?}");
        assert!(split.iter().all(|r| r.low <= r.share && r.share <= r.high));
    }

    #[test]
    fn small_files_stay_unresolved() {
        let mut data = import_for(1);
        data.rows.truncate(10);
        let findings = evaluate(&data);
        assert_eq!(findings[0].status, Status::Missing);
    }
}
