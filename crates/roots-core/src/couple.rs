//! Couple check: what two people could pass on together.
//!
//! For a few well-studied recessive conditions the chip reads the variant
//! directly. Each parent passes one of their two gene copies to a child, each
//! with a chance of one half. With the copies of both parents known, the
//! chances for a child follow from the four equally likely combinations.
//!
//! Where one person carries two different variants of the same gene (for
//! example HFE C282Y and H63D), the variants are taken to lie on different
//! copies. That is by far the common case; a chip cannot tell the phase.
use crate::analysis::{Finding, Status};
use serde::Serialize;
use std::collections::BTreeMap;

/// A condition and the catalog rules whose effect allele marks a variant.
struct Condition {
    id: &'static str,
    /// Variant label and the rule that counts it.
    variants: &'static [(&'static str, &'static str)],
    /// Child genotypes (sorted variant labels) that cause the condition, with
    /// how serious it is: "severe", "mild" or "situational".
    affected: &'static [(&'static [&'static str], &'static str)],
}

const CONDITIONS: &[Condition] = &[
    Condition {
        id: "sickle-cell",
        variants: &[("HbS", "hbb-sickle")],
        affected: &[(&["HbS", "HbS"], "severe")],
    },
    Condition {
        id: "alpha-1",
        variants: &[("PI*Z", "serpina1-pi-z"), ("PI*S", "serpina1-pi-s")],
        affected: &[(&["PI*Z", "PI*Z"], "severe"), (&["PI*S", "PI*Z"], "mild")],
    },
    Condition {
        id: "haemochromatosis",
        variants: &[("C282Y", "iron"), ("H63D", "hfe-h63d")],
        affected: &[(&["C282Y", "C282Y"], "severe"), (&["C282Y", "H63D"], "mild")],
    },
    Condition {
        id: "bche",
        variants: &[("BCHE atypisch", "bche-atypical")],
        affected: &[(&["BCHE atypisch", "BCHE atypisch"], "situational")],
    },
];

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Outcome {
    /// The two gene copies of the child; an empty label is the usual copy.
    pub copies: [String; 2],
    pub chance: f64,
    /// "severe", "mild", "situational", "carrier" or "none".
    pub kind: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Result {
    pub id: &'static str,
    /// Variant copies per person; None when the file could not be read there.
    pub first: Option<Vec<String>>,
    pub second: Option<Vec<String>>,
    pub outcomes: Vec<Outcome>,
    /// Chance that a child has the condition (any affected genotype).
    pub affected: f64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Couple {
    pub results: Vec<Result>,
}

fn dosage(findings: &[Finding], rule: &str) -> Option<u8> {
    findings
        .iter()
        .find(|f| f.item.id == rule && f.status == Status::Personal)
        .and_then(|f| f.dosage)
}

/// The two gene copies of one person, as variant labels ("" = usual copy).
fn copies(findings: &[Finding], condition: &Condition) -> Option<Vec<String>> {
    let mut out = Vec::new();
    for (label, rule) in condition.variants {
        let n = dosage(findings, rule)?;
        out.extend(std::iter::repeat_n(label.to_string(), n as usize));
    }
    // Two different variants on one copy cannot be told apart from the chip;
    // more than two variant copies are read as two.
    out.truncate(2);
    while out.len() < 2 {
        out.push(String::new());
    }
    Some(out)
}

pub fn compare(first: &[Finding], second: &[Finding]) -> Couple {
    let results = CONDITIONS
        .iter()
        .map(|condition| {
            let a = copies(first, condition);
            let b = copies(second, condition);
            let mut chances: BTreeMap<[String; 2], f64> = BTreeMap::new();
            if let (Some(a), Some(b)) = (&a, &b) {
                for x in a {
                    for y in b {
                        let mut pair = [x.clone(), y.clone()];
                        // Variants first, then by name, so equal pairs merge.
                        pair.sort_by(|p, q| (p.is_empty(), p).cmp(&(q.is_empty(), q)));
                        *chances.entry(pair).or_default() += 0.25;
                    }
                }
            }
            let kind_of = |pair: &[String; 2]| -> &'static str {
                let mut sorted: Vec<&str> = pair.iter().map(String::as_str).collect();
                sorted.sort_unstable();
                if let Some((_, kind)) = condition.affected.iter().find(|(g, _)| *g == sorted.as_slice()) {
                    kind
                } else if pair.iter().any(|c| !c.is_empty()) {
                    "carrier"
                } else {
                    "none"
                }
            };
            let mut outcomes: Vec<Outcome> = chances
                .into_iter()
                .map(|(copies, chance)| {
                    let kind = kind_of(&copies);
                    Outcome { copies, chance, kind }
                })
                .collect();
            let rank = |k: &str| ["severe", "mild", "situational", "carrier", "none"].iter().position(|x| *x == k);
            outcomes.sort_by(|p, q| rank(p.kind).cmp(&rank(q.kind)).then(q.chance.total_cmp(&p.chance)));
            let affected = outcomes
                .iter()
                .filter(|o| matches!(o.kind, "severe" | "mild" | "situational"))
                .map(|o| o.chance)
                .sum();
            Result { id: condition.id, first: a, second: b, outcomes, affected }
        })
        .collect();
    Couple { results }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;
    use crate::import::{Build, Import, Variant};

    fn person(rows: &[(&str, &str, u32, &str)]) -> Vec<Finding> {
        let data = Import {
            build: Some(Build::Grch37),
            assumed_build: false,
            source: None,
            format: "test",
            strand: "Vorwärtsstrang",
            rows: rows
                .iter()
                .map(|(id, chr, pos, call)| Variant {
                    id: (*id).into(),
                    chromosome: (*chr).into(),
                    position: *pos,
                    alleles: Some((*call).into()),
                })
                .collect(),
            skipped: 0,
        };
        crate::analysis::evaluate(&data, &Catalog::starter().unwrap()).unwrap()
    }

    const USUAL: [(&str, &str, u32, &str); 6] = [
        ("rs334", "11", 5248232, "TT"),
        ("rs1800562", "6", 26093141, "GG"),
        ("rs1799945", "6", 26091179, "CC"),
        ("rs28929474", "14", 94844947, "CC"),
        ("rs17580", "14", 94847262, "TT"),
        ("rs1799807", "3", 165548529, "TT"),
    ];

    fn with(changes: &[(&str, &str)]) -> Vec<Finding> {
        let rows: Vec<_> = USUAL
            .iter()
            .map(|r| match changes.iter().find(|c| c.0 == r.0) {
                Some((_, call)) => (r.0, r.1, r.2, *call),
                None => *r,
            })
            .collect();
        person(&rows)
    }

    fn result<'a>(couple: &'a Couple, id: &str) -> &'a Result {
        couple.results.iter().find(|r| r.id == id).unwrap()
    }

    #[test]
    fn two_carriers_give_a_quarter() {
        let couple = compare(&with(&[("rs334", "AT")]), &with(&[("rs334", "AT")]));
        let sickle = result(&couple, "sickle-cell");
        assert_eq!(sickle.affected, 0.25);
        let carrier: f64 = sickle.outcomes.iter().filter(|o| o.kind == "carrier").map(|o| o.chance).sum();
        assert_eq!(carrier, 0.5);
    }

    #[test]
    fn one_carrier_gives_carriers_only() {
        let couple = compare(&with(&[("rs28929474", "CT")]), &with(&[]));
        let alpha = result(&couple, "alpha-1");
        assert_eq!(alpha.affected, 0.0);
        assert_eq!(alpha.outcomes[0].kind, "carrier");
        assert_eq!(alpha.outcomes[0].chance, 0.5);
    }

    #[test]
    fn compound_heterozygous_child() {
        // C282Y from one parent and H63D from the other.
        let couple = compare(&with(&[("rs1800562", "AG")]), &with(&[("rs1799945", "CG")]));
        let hfe = result(&couple, "haemochromatosis");
        assert_eq!(hfe.affected, 0.25);
        assert_eq!(hfe.outcomes[0].kind, "mild");
        assert_eq!(hfe.outcomes[0].copies, ["C282Y".to_string(), "H63D".to_string()]);
    }

    #[test]
    fn unreadable_marker_is_reported() {
        let partner = person(&USUAL[..1]);
        let couple = compare(&with(&[]), &partner);
        let hfe = result(&couple, "haemochromatosis");
        assert!(hfe.second.is_none());
        assert!(hfe.outcomes.is_empty());
        assert!(result(&couple, "sickle-cell").second.is_some());
    }
}
