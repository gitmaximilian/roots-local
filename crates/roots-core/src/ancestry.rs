//! Continental ancestry estimate from the file itself.
//!
//! Supervised admixture with fixed reference allele frequencies of six world
//! groups from the gnomAD HGDP + 1000 Genomes genomes: Africa, Europe, East
//! Asia and South Asia (1000 Genomes populations), the Middle East (Bedouin,
//! Druze, Palestinian) and the Americas (Maya, Pima, Karitiana, Surui,
//! Colombian), the same model ADMIXTURE uses in projection mode (Alexander
//! et al. 2009).
//! The shares are the maximum likelihood point, found with Newton steps; the
//! range comes from the Fisher information, widened by a factor calibrated in
//! simulations. When one world region dominates, a second estimate with three
//! of its parts runs on its own marker set. Strand-symmetric markers are left
//! out when the data is built, so a reverse-strand file can be read by
//! complementing its calls.
use crate::analysis::{Check, Finding, Status};
use crate::catalog::{Confidence, Method, Plain, Trait};
use crate::import::{Build, Import};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

const DATA: &str = include_str!("../../../catalog/ancestry.json");
const MIN_MARKERS: usize = 300;
const ITERATIONS: usize = 100;
/// Two-sided 90 % quantile of the normal distribution.
const Z90: f64 = 1.6449;

#[derive(Deserialize)]
struct Set {
    groups: Vec<String>,
    /// rsID, chromosome, GRCh37 and GRCh38 position, counted and other allele
    /// on the plus strand, frequency of the counted allele per group.
    variants: Vec<(String, String, u32, u32, char, char, Vec<f64>)>,
    /// How much the Fisher range is widened so that it holds the true
    /// share nine times in ten in simulations (`build_ancestry.py calibrate`).
    #[serde(default = "one")]
    scale: f64,
    /// Largest error per person in the same simulations, on average.
    #[serde(default)]
    error: Option<f64>,
}

fn one() -> f64 {
    1.0
}

#[derive(Deserialize)]
struct Data {
    release: String,
    #[serde(flatten)]
    world: Set,
    /// Three parts of each world region, read only when that region dominates.
    #[serde(default)]
    regions: BTreeMap<String, Set>,
}

/// Share of one world region from which its parts are estimated.
const REGION_FROM: f64 = 0.8;
/// The parts are shown only when the leading range is narrower than this.
const REGION_WIDEST: f64 = 0.6;

fn data() -> &'static Data {
    static SET: OnceLock<Data> = OnceLock::new();
    SET.get_or_init(|| serde_json::from_str(DATA).expect("valid built-in ancestry data"))
}

pub fn release() -> &'static str {
    &data().release
}

/// Group labels and headlines in German, by group id.
const GROUPS: [(&str, &str, &str); 6] = [
    ("AFR", "Afrika", "Deine Vorfahren stammen vor allem aus Afrika"),
    ("EUR", "Europa", "Deine Vorfahren stammen vor allem aus Europa"),
    ("EAS", "Ostasien", "Deine Vorfahren stammen vor allem aus Ostasien"),
    ("SAS", "Südasien", "Deine Vorfahren stammen vor allem aus Südasien"),
    ("MID", "Naher Osten und Nordafrika", "Deine Vorfahren stammen vor allem aus dem Nahen Osten oder Nordafrika"),
    ("AMR", "Amerika (indigen)", "Deine Vorfahren stammen vor allem von den indigenen Völkern Amerikas"),
];

fn label(id: &str) -> &'static str {
    GROUPS.iter().find(|g| g.0 == id).map_or("", |g| g.1)
}

fn headline(id: &str) -> &'static str {
    GROUPS.iter().find(|g| g.0 == id).map_or(MIXED, |g| g.2)
}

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

/// Genotypes with their clamped reference frequencies, stored flat.
struct Fit {
    groups: usize,
    copies: Vec<f64>,
    freqs: Vec<f64>,
}

impl Fit {
    fn new(markers: &[(u8, &[f64])], groups: usize) -> Self {
        Fit {
            groups,
            copies: markers.iter().map(|(c, _)| *c as f64).collect(),
            freqs: markers.iter().flat_map(|(_, f)| f.iter().map(|p| p.clamp(0.001, 0.999))).collect(),
        }
    }

    fn mixed(&self, i: usize, q: &[f64]) -> f64 {
        self.freqs[i * self.groups..(i + 1) * self.groups].iter().zip(q).map(|(a, b)| a * b).sum()
    }

    fn log_likelihood(&self, q: &[f64]) -> f64 {
        (0..self.copies.len())
            .map(|i| {
                let f = self.mixed(i, q);
                let g = self.copies[i];
                g * f.ln() + (2.0 - g) * (1.0 - f).ln()
            })
            .sum()
    }

    /// First and second derivatives of the log-likelihood in the shares.
    fn derivatives(&self, q: &[f64]) -> (Vec<f64>, Vec<f64>) {
        let groups = self.groups;
        let mut grad = vec![0.0; groups];
        let mut hess = vec![0.0; groups * groups];
        for i in 0..self.copies.len() {
            let p = &self.freqs[i * groups..(i + 1) * groups];
            let f = self.mixed(i, q);
            let g = self.copies[i];
            let first = g / f - (2.0 - g) / (1.0 - f);
            let second = g / (f * f) + (2.0 - g) / ((1.0 - f) * (1.0 - f));
            for k in 0..groups {
                grad[k] += first * p[k];
                let row = second * p[k];
                for l in k..groups {
                    hess[k * groups + l] -= row * p[l];
                }
            }
        }
        for k in 0..groups {
            for l in 0..k {
                hess[k * groups + l] = hess[l * groups + k];
            }
        }
        (grad, hess)
    }

    /// Standard error of every share from the observed Fisher information.
    /// The shares sum to one, so the information is taken in the first k-1
    /// shares and mapped back. Mirrors `spread` in scripts/build_ancestry.py.
    fn spread(&self, q: &[f64]) -> Option<Vec<f64>> {
        let k = self.groups;
        let (_, hess) = self.derivatives(q);
        let info = |a: usize, b: usize| -hess[a * k + b];
        // Information in the reduced coordinates: J' I J with J = [I; -1'].
        let n = k - 1;
        let reduced: Vec<Vec<f64>> = (0..n)
            .map(|a| (0..n).map(|b| info(a, b) - info(a, n) - info(n, b) + info(n, n)).collect())
            .collect();
        let mut inverse = vec![vec![0.0; n]; n];
        for column in 0..n {
            let unit: Vec<f64> = (0..n).map(|r| if r == column { 1.0 } else { 0.0 }).collect();
            let x = solve(reduced.clone(), unit)?;
            for row in 0..n {
                inverse[row][column] = x[row];
            }
        }
        let mut se: Vec<f64> = (0..n).map(|a| inverse[a][a].max(0.0).sqrt()).collect();
        // The last share is one minus the others.
        let last: f64 = inverse.iter().map(|row| row.iter().sum::<f64>()).sum();
        se.push(last.max(0.0).sqrt());
        Some(se)
    }

    /// The maximum likelihood shares on the simplex, from `start`.
    ///
    /// Plain EM crawls when groups are similar (inside a world region it is
    /// still far from the optimum after hundreds of steps), so it would
    /// understate every regional difference. The log-likelihood is concave in
    /// the shares, so Newton steps on the groups that are not at zero, with an
    /// active set, reach the optimum in a few iterations. Mirrors `em` in
    /// scripts/build_ancestry.py.
    fn estimate(&self, start: &[f64]) -> Vec<f64> {
        let groups = self.groups;
        let mut q = start.to_vec();
        let mut free: Vec<bool> = q.iter().map(|v| *v > 0.0).collect();
        if !free.iter().any(|&f| f) {
            q = vec![1.0 / groups as f64; groups];
            free = vec![true; groups];
        }
        for _ in 0..ITERATIONS {
            let (grad, hess) = self.derivatives(&q);
            let idx: Vec<usize> = (0..groups).filter(|&k| free[k]).collect();
            let m = idx.len();
            let mut d = vec![0.0; groups];
            if m > 1 {
                let mut a = vec![vec![0.0; m + 1]; m + 1];
                let mut b = vec![0.0; m + 1];
                for (i, &k) in idx.iter().enumerate() {
                    for (j, &l) in idx.iter().enumerate() {
                        a[i][j] = hess[k * groups + l];
                    }
                    a[i][m] = 1.0;
                    a[m][i] = 1.0;
                    b[i] = -grad[k];
                }
                match solve(a, b) {
                    Some(x) => idx.iter().enumerate().for_each(|(i, &k)| d[k] = x[i]),
                    None => break,
                }
            }
            let blocked: Vec<usize> = (0..groups).filter(|&k| free[k] && q[k] <= 0.0 && d[k] < 0.0).collect();
            if !blocked.is_empty() {
                blocked.iter().for_each(|&k| free[k] = false);
                continue;
            }
            if d.iter().all(|v| v.abs() < 1e-10) {
                let mu = idx.iter().map(|&k| grad[k]).sum::<f64>() / m as f64;
                let enter = (0..groups)
                    .filter(|&k| !free[k] && grad[k] > mu + 1e-9)
                    .max_by(|&a, &b| grad[a].total_cmp(&grad[b]));
                match enter {
                    Some(k) => {
                        free[k] = true;
                        continue;
                    }
                    None => break,
                }
            }
            let mut t: f64 = 1.0;
            for k in 0..groups {
                if d[k] < 0.0 {
                    t = t.min(-q[k] / d[k]);
                }
            }
            let base = self.log_likelihood(&q);
            let step = |t: f64| -> Vec<f64> { q.iter().zip(&d).map(|(a, b)| a + t * b).collect() };
            while t > 1e-12 && self.log_likelihood(&step(t)) < base - 1e-12 {
                t /= 2.0;
            }
            q = step(t).into_iter().map(|v| if v < 1e-12 { 0.0 } else { v }).collect();
            let total: f64 = q.iter().sum();
            q.iter_mut().for_each(|v| *v /= total);
            for k in 0..groups {
                free[k] = free[k] && q[k] > 0.0;
            }
            if !free.iter().any(|&f| f) {
                free = vec![true; groups];
            }
        }
        q
    }
}

/// Solves a small dense system in place by Gaussian elimination with pivoting.
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for col in 0..n {
        let pivot = (col..n).max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs()))?;
        if a[pivot][col].abs() < 1e-300 {
            return None;
        }
        a.swap(col, pivot);
        b.swap(col, pivot);
        for row in col + 1..n {
            let factor = a[row][col] / a[col][col];
            for k in col..n {
                a[row][k] -= factor * a[col][k];
            }
            b[row] -= factor * b[col];
        }
    }
    let mut x = vec![0.0; n];
    for row in (0..n).rev() {
        let rest: f64 = (row + 1..n).map(|k| a[row][k] * x[k]).sum();
        x[row] = (b[row] - rest) / a[row][row];
    }
    Some(x)
}

/// Shares per group for genotypes given as copies of the counted allele.
#[cfg(test)]
fn estimate(markers: &[(u8, &[f64])], groups: usize) -> Vec<f64> {
    Fit::new(markers, groups).estimate(&vec![1.0 / groups as f64; groups])
}

/// A small deterministic generator for the tests.
#[cfg(test)]
struct Lcg(u64);
#[cfg(test)]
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

/// Shares of the three parts of one world region (AFR, EUR, EAS or SAS).
pub fn calculate_within(data: &Import, parent: &str) -> Option<Estimate> {
    run(data, self::data().regions.get(parent)?)
}

/// The genotype (copies of the counted allele) at each reference position the
/// file reads, by index into `set.variants`; conflicting rows are left out.
fn genotypes(data: &Import, set: &Set) -> Option<Vec<(usize, u8)>> {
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
    let mut out: Vec<(usize, u8)> = seen.into_iter().filter_map(|(i, c)| c.map(|c| (i, c))).collect();
    out.sort_unstable();
    Some(out)
}

/// One world reference position the file reads: chromosome, position in the
/// file's build, copies of the counted allele and the group frequencies.
pub(crate) struct WorldCall {
    pub chromosome: &'static str,
    pub position: u32,
    pub copies: u8,
    pub freqs: &'static [f64],
}

/// The world groups and the genotypes at their reference positions.
pub(crate) fn world_calls(data: &Import) -> Option<(&'static [String], Vec<WorldCall>)> {
    let set = &self::data().world;
    let build = data.build?;
    let calls = genotypes(data, set)?
        .into_iter()
        .map(|(i, copies)| {
            let v = &set.variants[i];
            WorldCall {
                chromosome: v.1.as_str(),
                position: if build == Build::Grch37 { v.2 } else { v.3 },
                copies,
                freqs: v.6.as_slice(),
            }
        })
        .collect();
    Some((set.groups.as_slice(), calls))
}

#[cfg(test)]
pub(crate) fn world_groups() -> &'static [String] {
    &data().world.groups
}

/// Chromosome, GRCh37 position and group frequencies of every world position.
#[cfg(test)]
pub(crate) fn world_variants() -> Vec<(&'static str, u32, &'static [f64])> {
    data().world.variants.iter().map(|v| (v.1.as_str(), v.2, v.6.as_slice())).collect()
}

/// Number of world reference positions.
pub(crate) fn world_size() -> usize {
    data().world.variants.len()
}

fn run(data: &Import, set: &Set) -> Option<Estimate> {
    let mut markers: Vec<(u8, &[f64])> = genotypes(data, set)?
        .into_iter()
        .map(|(index, copies)| (copies, set.variants[index].6.as_slice()))
        .collect();
    if markers.len() < MIN_MARKERS {
        return None;
    }
    markers.sort_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
    let groups = set.groups.len();
    let fit = Fit::new(&markers, groups);
    let point = fit.estimate(&vec![1.0 / groups as f64; groups]);
    // A 90 % range from the Fisher information, widened by the factor that
    // held the true share nine times in ten in simulations.
    let se = fit.spread(&point).unwrap_or_else(|| vec![1.0; groups]);
    let shares = point
        .iter()
        .zip(&se)
        .map(|(&share, &se)| {
            let half = set.scale * Z90 * se;
            (share, (share - half).max(0.0), (share + half).min(1.0))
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
    /// Largest error per person in simulations, on average (0 to 1).
    pub error: Option<f64>,
    /// The parts of the dominant world region, when they can be told apart.
    pub detail: Option<Detail>,
}

/// Three parts of one world region.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Detail {
    /// AFR, EUR, EAS or SAS.
    pub parent: String,
    pub regions: Vec<Region>,
    /// Largest error per person in simulations, on average (0 to 1).
    pub error: Option<f64>,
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
        .chain(set.regions.values().flat_map(|e| e.variants.iter()))
        .filter(|v| seen.insert((v.1.clone(), v.2)))
        .map(|v| crate::catalog::Marker(v.0.clone(), String::new(), v.1.clone(), v.2, v.3, format!("{}{}", v.4, v.5)))
        .collect()
}

/// The finding and the chart numbers from one estimate.
pub fn analyse(data: &Import) -> (Vec<Finding>, Option<View>) {
    let estimate = calculate(data);
    let set = self::data();
    let detail = estimate
        .as_ref()
        .and_then(|e| (0..e.shares.len()).find(|&k| e.shares[k].0 >= REGION_FROM))
        .and_then(|k| {
            let parent = set.world.groups[k].clone();
            let within = set.regions.get(&parent)?;
            let regions = regions(&calculate_within(data, &parent)?, within);
            Some(Detail { parent, regions, error: within.error })
        })
        .filter(|d| {
            d.regions
                .iter()
                .max_by(|a, b| a.share.total_cmp(&b.share))
                .is_some_and(|best| best.high - best.low < REGION_WIDEST)
        });
    let view = estimate.as_ref().map(|e| View {
        markers: e.markers,
        regions: regions(e, &set.world),
        error: set.world.error,
        detail: detail.clone(),
    });
    (findings_for(estimate, detail.as_ref()), view)
}

pub const ID: &str = "genome-ancestry";
const TITLE: &str = "Herkunft: deine eigene Schätzung";
const EVIDENCE: &str = "Schätzung aus Referenzfrequenzen";
const SUMMARY: &str = "Für jede Weltregion ist bekannt, wie häufig eine Variante dort vorkommt. Aus deinen Genotypen an vielen solchen Stellen schätzt das Modell, welcher Anteil deiner Vorfahren aus welcher Region stammt.";
const LIMITS: &str = "Es gibt sechs große Referenzregionen. Ozeanien, Zentralasien und Sibirien fehlen als eigene Gruppen und erscheinen als Mischung. Für den Nahen Osten stehen Beduinen, Drusen und Palästinenser, für Amerika Maya, Pima, Karitiana, Surui und Piapoco aus Kolumbien, je nur einige Dutzend Menschen. Innerhalb von Afrika, Europa, Ost- und Südasien unterscheidet das Modell nur drei grobe Teile, etwa in Europa Nord- und Westeuropa, Finnland und Südeuropa, und nur wenn die Region mindestens 80 % ausmacht. Länder oder Volksgruppen lassen sich so nicht unterscheiden.";
const POPULATION: &str = "gnomAD HGDP und 1000 Genomes: Afrika, Europa, Ostasien, Südasien, Naher Osten und indigenes Amerika";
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

/// Parts of the world regions in German.
const PART_LABELS: [(&str, &str); 12] = [
    ("NWE", "Nord- und Westeuropa"),
    ("FIN", "Finnland"),
    ("SEU", "Südeuropa"),
    ("WAF", "Westafrika (Gambia, Sierra Leone)"),
    ("NGA", "Nigeria"),
    ("EAF", "Ostafrika (Kenia)"),
    ("CHN", "China"),
    ("JPN", "Japan"),
    ("SEA", "Südostasien (Vietnam, Südchina)"),
    ("NWS", "Pakistan und Nordwestindien"),
    ("BGD", "Bangladesch"),
    ("SIN", "Südindien und Sri Lanka"),
];

fn findings_for(estimate: Option<Estimate>, detail: Option<&Detail>) -> Vec<Finding> {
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
                        id: label(&data().world.groups[k]).to_owned(),
                        gene: String::new(),
                        coordinate: None,
                        call: Some(format!("{} ({}–{})", percent(share), percent(low), percent(high))),
                        status: "Geschätzt",
                    }
                })
                .collect();
            let mut checks: Vec<Check> = checks;
            for region in detail.map(|d| d.regions.as_slice()).unwrap_or_default() {
                let part = PART_LABELS.iter().find(|(id, _)| *id == region.id).map_or(region.id.as_str(), |(_, l)| l);
                let parent = detail.map_or("", |d| label(&d.parent));
                checks.push(Check {
                    id: format!("{parent}: {part}"),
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
                if main { headline(&data().world.groups[top]) } else { MIXED },
                if main { MAIN_MEANING } else { MIXED_MEANING },
                if main { headline(&data().world.groups[top]) } else { MIXED },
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
                    "Koenig et al. · Genome Research (2024)".into(),
                    "https://doi.org/10.1101/gr.278378.123".into(),
                ),
                (
                    "Bergström et al. · Science (2020)".into(),
                    "https://doi.org/10.1126/science.aay5012".into(),
                ),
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
        let world = &data().world;
        assert_eq!(world.groups, ["AFR", "EUR", "EAS", "SAS", "MID", "AMR"]);
        assert!(world.groups.iter().all(|g| !label(g).is_empty()));
        assert_eq!(data().regions.keys().collect::<Vec<_>>(), ["AFR", "EAS", "EUR", "SAS"]);
        let labels: Vec<&str> = PART_LABELS.iter().map(|(id, _)| *id).collect();
        for set in std::iter::once(world).chain(data().regions.values()) {
            assert!(set.variants.len() >= MIN_MARKERS * 2);
            assert!(set.scale > 0.0 && set.error.is_some());
            for v in &set.variants {
                assert!(v.4 != v.5 && complement(v.4) != v.5, "{}", v.0);
                assert_eq!(v.6.len(), set.groups.len(), "{}", v.0);
                assert!(v.6.iter().all(|f| (0.0..=1.0).contains(f)), "{}", v.0);
            }
        }
        for set in data().regions.values() {
            assert_eq!(set.groups.len(), 3);
            assert!(set.groups.iter().all(|g| labels.contains(&g.as_str())), "{:?}", set.groups);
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
        for group in 0..6 {
            let estimate = calculate(&import_for(group)).expect("enough markers");
            let best = (0..6).max_by(|a, b| estimate.shares[*a].0.total_cmp(&estimate.shares[*b].0)).unwrap();
            assert_eq!(best, group, "{:?}", estimate.shares);
            assert!(estimate.shares[group].0 > 0.7, "{:?}", estimate.shares);
        }
    }

    fn call(v: &(String, String, u32, u32, char, char, Vec<f64>), p: f64) -> Variant {
        let copies = if p > 0.65 { 2 } else if p > 0.35 { 1 } else { 0 };
        let call: String = std::iter::repeat_n(v.4, copies).chain(std::iter::repeat_n(v.5, 2 - copies)).collect();
        Variant { id: v.0.clone(), chromosome: v.1.clone(), position: v.2, alleles: Some(call) }
    }

    #[test]
    fn every_region_is_split_into_its_parts() {
        // World markers at the region's frequencies, regional markers at one part's.
        let world = &data().world;
        for (parent, set) in &data().regions {
            let group = world.groups.iter().position(|g| g == parent).unwrap();
            for (part, id) in set.groups.iter().enumerate() {
                let mut file = import_for(group);
                let taken: std::collections::HashSet<u32> = file.rows.iter().map(|r| r.position).collect();
                file.rows.extend(set.variants.iter().filter(|v| !taken.contains(&v.2)).map(|v| call(v, v.6[part])));
                let (_, view) = analyse(&file);
                let detail = view.unwrap().detail.unwrap_or_else(|| panic!("{parent}/{id}: split shown"));
                assert_eq!(&detail.parent, parent);
                let best = detail.regions.iter().max_by(|a, b| a.share.total_cmp(&b.share)).unwrap();
                assert_eq!(&best.id, id, "{:?}", detail.regions);
                assert!(detail.regions.iter().all(|r| r.low <= r.share && r.share <= r.high));
            }
        }
    }

    #[test]
    fn estimate_reaches_the_optimum_for_similar_groups() {
        // Three close groups, as inside a world region: at the optimum the
        // gradient is equal on every group with a share and not larger elsewhere.
        let mut rng = Lcg(7);
        let freqs: Vec<Vec<f64>> = (0..3000)
            .map(|_| {
                let base = 0.2 + 0.6 * rng.next(1000) as f64 / 1000.0;
                (0..3).map(|_| (base + 0.1 * (rng.next(1000) as f64 / 1000.0 - 0.5)).clamp(0.01, 0.99)).collect()
            })
            .collect();
        let truth = [0.6, 0.4, 0.0];
        let markers: Vec<(u8, &[f64])> = freqs
            .iter()
            .map(|p| {
                let f: f64 = p.iter().zip(truth).map(|(a, b)| a * b).sum();
                let copies = (rng.next(1000) as f64 / 1000.0 < f) as u8 + (rng.next(1000) as f64 / 1000.0 < f) as u8;
                (copies, p.as_slice())
            })
            .collect();
        let q = estimate(&markers, 3);
        assert!((q.iter().sum::<f64>() - 1.0).abs() < 1e-9);
        let mut grad = [0.0; 3];
        for (copies, p) in &markers {
            let f: f64 = p.iter().zip(&q).map(|(a, b)| a * b).sum();
            let g = *copies as f64;
            for k in 0..3 {
                grad[k] += (g / f - (2.0 - g) / (1.0 - f)) * p[k];
            }
        }
        let active: Vec<f64> = (0..3).filter(|&k| q[k] > 0.0).map(|k| grad[k]).collect();
        let mu = active.iter().sum::<f64>() / active.len() as f64;
        for k in 0..3 {
            if q[k] > 0.0 {
                assert!((grad[k] - mu).abs() < 1e-3 * markers.len() as f64 / 100.0, "{q:?} {grad:?}");
            } else {
                assert!(grad[k] <= mu + 1e-3, "{q:?} {grad:?}");
            }
        }
        let fit = Fit::new(&markers, 3);
        assert!(fit.log_likelihood(&q) >= fit.log_likelihood(&truth) - 1e-9, "{q:?}");
    }

    #[test]
    fn small_files_stay_unresolved() {
        let mut data = import_for(1);
        data.rows.truncate(10);
        let findings = evaluate(&data);
        assert_eq!(findings[0].status, Status::Missing);
    }
}
