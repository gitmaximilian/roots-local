//! Genome-wide readings from the file itself: heterozygosity and runs of
//! homozygosity (ROH) on the autosomes.
//!
//! A run is a stretch of consecutive homozygous calls on one chromosome. It
//! ends at a heterozygous call or at a gap of more than 1 Mb between calls.
//! Runs count from 1.5 Mb and 50 calls, the usual threshold for array data
//! (McQuillan et al. 2008; Ceballos et al. 2018). Genotyping errors break runs,
//! so the totals are a lower bound.
use crate::analysis::{Check, Finding, Status};
use crate::catalog::{Confidence, Method, Plain, Trait};
use crate::import::Import;
use std::collections::BTreeMap;

const MIN_CALLS: usize = 100_000;
const MIN_RUN_BP: u32 = 1_500_000;
const MIN_RUN_CALLS: usize = 50;
const MAX_GAP_BP: u32 = 1_000_000;
/// Autosomal length covered by arrays, GRCh37, in Mb (Ceballos et al. 2018).
const AUTOSOME_MB: f64 = 2_881.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Diversity {
    pub autosomal_called: usize,
    pub heterozygous: usize,
    pub runs: usize,
    pub total_bp: u64,
    pub longest_bp: u32,
}

fn is_autosome(chromosome: &str) -> bool {
    chromosome.parse::<u8>().is_ok_and(|n| (1..=22).contains(&n))
}

pub fn diversity(data: &Import) -> Diversity {
    let mut by_chromosome: BTreeMap<&str, Vec<(u32, bool)>> = BTreeMap::new();
    let mut result = Diversity::default();
    for row in &data.rows {
        if !is_autosome(&row.chromosome) {
            continue;
        }
        let Some(call) = row.alleles.as_deref() else {
            continue;
        };
        let bytes = call.as_bytes();
        if bytes.len() != 2 || !bytes.iter().all(|b| b"ACGT".contains(b)) {
            continue;
        }
        let heterozygous = bytes[0] != bytes[1];
        result.autosomal_called += 1;
        result.heterozygous += usize::from(heterozygous);
        by_chromosome
            .entry(&row.chromosome)
            .or_default()
            .push((row.position, heterozygous));
    }
    for calls in by_chromosome.values_mut() {
        calls.sort_unstable_by_key(|c| c.0);
        calls.dedup_by_key(|c| c.0);
        let mut start: Option<(u32, usize)> = None;
        let mut last = 0u32;
        let close = |start: &mut Option<(u32, usize)>, last: u32, count: usize, r: &mut Diversity| {
            if let Some((begin, first)) = start.take() {
                let length = last.saturating_sub(begin);
                if length >= MIN_RUN_BP && count - first >= MIN_RUN_CALLS {
                    r.runs += 1;
                    r.total_bp += u64::from(length);
                    r.longest_bp = r.longest_bp.max(length);
                }
            }
        };
        for (index, &(position, heterozygous)) in calls.iter().enumerate() {
            if start.is_some() && position.saturating_sub(last) > MAX_GAP_BP {
                close(&mut start, last, index, &mut result);
            }
            if heterozygous {
                close(&mut start, last, index, &mut result);
            } else if start.is_none() {
                start = Some((position, index));
            }
            last = position;
        }
        close(&mut start, last, calls.len(), &mut result);
    }
    result
}

pub const ID: &str = "genome-roh";
const TITLE: &str = "Gleiche Abschnitte in deinen beiden Erbgut-Kopien";
const EVIDENCE: &str = "Genomweite Messung aus der Rohdatei";
const SUMMARY: &str = "Du hast von jedem Elternteil eine Kopie jedes Chromosoms. Wo beide Kopien über eine lange Strecke gleich sind, entsteht ein Abschnitt ohne Unterschiede (ROH). Gezählt werden Abschnitte ab 1,5 Mb und 50 Positionen.";
const LIMITS: &str = "Ein Chip misst nur einzelne Stellen, und Messfehler unterbrechen Abschnitte. Die Summe ist deshalb eher zu niedrig. Der Wert sagt nichts über eine bestimmte Krankheit.";
const POPULATION: &str = "Vergleichswerte aus Studien mit Menschen aus vielen Weltregionen";
const MESSAGE: &str = "Die autosomalen Positionen der Rohdatei wurden der Reihe nach auf gleiche und ungleiche Kopien geprüft.";
const TOO_FEW: &str = "Die Datei enthält zu wenige Positionen für eine genomweite Messung.";
const ABOUT: &str = "Wie viel Abwechslung in deinem Erbgut steckt. Lange gleiche Abschnitte entstehen, wenn deine Eltern weit zurück gemeinsame Vorfahren haben. Das ist in kleinen oder abgelegenen Gemeinschaften häufig und ganz normal.";
const ACTION: &str = "Für den Alltag musst du nichts tun. Bei sehr langen gleichen Abschnitten und Kinderwunsch kann eine genetische Beratung erklären, was das für seltene Erbkrankheiten bedeutet.";
const LEVELS: [(&str, &str, &str); 3] = [
    (
        "Viel Abwechslung in deinem Erbgut",
        "Deine beiden Erbgut-Kopien unterscheiden sich fast überall. Lange gleiche Abschnitte sind selten. Das ist bei den meisten Menschen so.",
        "Die gleichen Abschnitte sind zusammen kürzer als 50 Mb, wie bei den meisten Menschen.",
    ),
    (
        "Etwas mehr gleiche Abschnitte als üblich",
        "Einige Abschnitte sind in beiden Kopien gleich. Das kommt vor, wenn deine Vorfahren aus einer kleineren Region oder Gemeinschaft stammen.",
        "Die gleichen Abschnitte sind zusammen 50 bis 150 Mb lang.",
    ),
    (
        "Viele lange gleiche Abschnitte",
        "Viele lange Abschnitte sind in beiden Kopien gleich. Das passt dazu, dass deine Eltern gemeinsame Vorfahren in den letzten Generationen haben.",
        "Die gleichen Abschnitte sind zusammen länger als 150 Mb.",
    ),
];
const TIP: &str = "Wenn du Kinder planst, frag nach einer genetischen Beratung. Sie kann einschätzen, ob ein Trägertest für seltene Erbkrankheiten sinnvoll ist.";

fn level(total_mb: f64) -> usize {
    if total_mb < 50.0 {
        0
    } else if total_mb < 150.0 {
        1
    } else {
        2
    }
}

fn mb(bp: u64) -> String {
    format!("{:.1} Mb", bp as f64 / 1_000_000.0)
}

pub fn evaluate(data: &Import) -> Vec<Finding> {
    let d = diversity(data);
    let enough = d.autosomal_called >= MIN_CALLS;
    let total_mb = d.total_bp as f64 / 1_000_000.0;
    let level = level(total_mb);
    let checks = if enough {
        vec![
            check("Gleiche Abschnitte", d.runs.to_string()),
            check("Gesamtlänge", mb(d.total_bp)),
            check("Längster Abschnitt", mb(u64::from(d.longest_bp))),
            check("Anteil am Erbgut", format!("{:.1} %", 100.0 * total_mb / AUTOSOME_MB)),
            check(
                "Gemischterbige Positionen",
                format!("{:.1} %", 100.0 * d.heterozygous as f64 / d.autosomal_called as f64),
            ),
        ]
    } else {
        Vec::new()
    };
    vec![Finding {
        item: Trait {
            id: ID.into(),
            section: "02.4".into(),
            title: TITLE.into(),
            markers: Vec::new(),
            method: Method::Genome,
            evidence: EVIDENCE.into(),
            summary: SUMMARY.into(),
            limits: LIMITS.into(),
            population: POPULATION.into(),
            sources: vec![
                (
                    "Ceballos et al. · Nature Reviews Genetics (2018)".into(),
                    "https://pubmed.ncbi.nlm.nih.gov/29335644/".into(),
                ),
                (
                    "McQuillan et al. · American Journal of Human Genetics (2008)".into(),
                    "https://pubmed.ncbi.nlm.nih.gov/18760389/".into(),
                ),
            ],
            require_identifier: false,
            cross: Vec::new(),
            study: None,
            outcomes: Vec::new(),
            effect: None,
            clinical: false,
            questions: vec![
                "Sind meine Eltern verwandt?".into(),
                "Wie vielfältig ist mein Erbgut?".into(),
            ],
            plain: Some(Plain {
                about: ABOUT.into(),
                action: ACTION.into(),
                background: None,
                numbers: None,
            }),
            gene: None,
            area: None,
        },
        status: if enough { Status::Personal } else { Status::Missing },
        message: if enough { MESSAGE } else { TOO_FEW }.into(),
        checks,
        conclusion: enough.then(|| LEVELS[level].2.to_owned()),
        meaning: enough.then(|| LEVELS[level].1.to_owned()),
        headline: enough.then(|| LEVELS[level].0.to_owned()),
        share: None,
        tip: (enough && level == 2).then(|| TIP.to_owned()),
        confidence: enough.then_some(Confidence::Moderate),
        dosage: None,
        score: None,
    }]
}

fn check(label: &str, value: String) -> Check {
    Check {
        id: label.to_owned(),
        gene: String::new(),
        coordinate: None,
        call: Some(value),
        status: "Gemessen",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::{Build, Variant};

    fn import(rows: Vec<Variant>) -> Import {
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

    fn row(chromosome: &str, position: u32, call: &str) -> Variant {
        Variant {
            id: format!("rs{chromosome}{position}"),
            chromosome: chromosome.into(),
            position,
            alleles: Some(call.into()),
        }
    }

    #[test]
    fn finds_one_long_run_and_ignores_short_ones() {
        let mut rows = Vec::new();
        // 3 Mb homozygous on chromosome 1, one call every 20 kb.
        for i in 0..150 {
            rows.push(row("1", 1_000_000 + i * 20_000, "AA"));
        }
        rows.push(row("1", 4_100_000, "AG"));
        // 1 Mb homozygous: too short.
        for i in 0..60 {
            rows.push(row("1", 4_200_000 + i * 16_000, "CC"));
        }
        rows.push(row("1", 5_300_000, "CT"));
        let d = diversity(&import(rows));
        assert_eq!(d.runs, 1);
        assert_eq!(d.longest_bp, 149 * 20_000);
        assert_eq!(d.heterozygous, 2);
    }

    #[test]
    fn a_gap_ends_a_run() {
        let mut rows = Vec::new();
        for i in 0..60 {
            rows.push(row("2", 1_000_000 + i * 20_000, "GG"));
        }
        for i in 0..60 {
            rows.push(row("2", 4_000_000 + i * 20_000, "GG"));
        }
        let d = diversity(&import(rows));
        assert_eq!(d.runs, 0, "two 1.2 Mb pieces split by a 1.8 Mb gap");
    }

    #[test]
    fn sex_chromosomes_and_indels_are_ignored() {
        let rows = vec![row("X", 1, "AA"), row("Y", 1, "A"), row("3", 1, "II"), row("MT", 1, "G")];
        assert_eq!(diversity(&import(rows)).autosomal_called, 0);
    }

    #[test]
    fn small_files_stay_unresolved() {
        let findings = evaluate(&import(vec![row("1", 1, "AG")]));
        assert_eq!(findings[0].status, Status::Missing);
        assert!(findings[0].headline.is_none());
    }

    #[test]
    fn levels_follow_the_total() {
        assert_eq!(level(10.0), 0);
        assert_eq!(level(80.0), 1);
        assert_eq!(level(200.0), 2);
    }
}
