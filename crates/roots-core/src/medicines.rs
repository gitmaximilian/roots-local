//! The medicine pass: which drugs each drug-response result concerns, and
//! how strongly.
//!
//! The drugs per gene follow the CPIC and DPWG guidelines the catalog rules
//! cite. The level comes from the rule itself: a result without a tip needs
//! nothing; a result with a tip asks to check the dose; the strongest results
//! (no or almost no enzyme, or a hypersensitivity allele) ask to talk to the
//! doctor before the drug is given.
use crate::analysis::{Finding, Status};
use serde::Serialize;

/// Rule id, drugs in German and English, and the dosage of the effect allele
/// from which the result counts as strong (None: no strong level by dosage).
const DRUGS: &[(&str, &[(&str, &str)], Option<u8>)] = &[
    ("cyp2c19", &[("Citalopram, Escitalopram, Sertralin", "Citalopram, escitalopram, sertraline"), ("Omeprazol, Pantoprazol", "Omeprazole, pantoprazole"), ("Voriconazol", "Voriconazole")], None),
    ("cyp2c19-clopidogrel", &[("Clopidogrel", "Clopidogrel")], Some(2)),
    ("cyp2c9", &[("Ibuprofen, Celecoxib und andere NSAR", "Ibuprofen, celecoxib and other NSAIDs"), ("Phenytoin", "Phenytoin")], None),
    ("vkorc1", &[("Phenprocoumon (Marcumar), Warfarin", "Phenprocoumon, warfarin")], Some(2)),
    ("cyp4f2-warfarin", &[("Warfarin", "Warfarin")], None),
    ("slco", &[("Simvastatin und andere Statine", "Simvastatin and other statins")], Some(2)),
    ("tpmt", &[("Azathioprin, Mercaptopurin, Tioguanin", "Azathioprine, mercaptopurine, thioguanine")], None),
    ("nudt15", &[("Azathioprin, Mercaptopurin, Tioguanin", "Azathioprine, mercaptopurine, thioguanine")], Some(2)),
    ("dpyd-splice-fluoropyrimidines", &[("5-Fluorouracil, Capecitabin", "5-fluorouracil, capecitabine")], Some(2)),
    ("dpyd-ile560ser-fluoropyrimidines", &[("5-Fluorouracil, Capecitabin", "5-fluorouracil, capecitabine")], Some(2)),
    ("cyp3a5-tacrolimus", &[("Tacrolimus", "Tacrolimus")], None),
    ("cyp2b6", &[("Efavirenz", "Efavirenz")], Some(2)),
    ("hla-b5701", &[("Abacavir", "Abacavir")], Some(1)),
    ("bche-atypical", &[("Succinylcholin, Mivacurium (Narkose)", "Succinylcholine, mivacurium (anaesthesia)")], Some(2)),
    ("nat2", &[("Isoniazid, Hydralazin", "Isoniazid, hydralazine")], None),
];

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// The usual dose, as far as this gene is concerned.
    Usual,
    /// The dose or the choice of drug may need checking.
    Check,
    /// Talk to the doctor before the drug is given.
    Strong,
    /// The rule could not settle the result.
    Unclear,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Entry {
    pub id: String,
    pub gene: String,
    /// Drug groups, each as (German, English).
    pub drugs: Vec<(String, String)>,
    pub level: Level,
}

pub fn pass(findings: &[Finding]) -> Vec<Entry> {
    let mut out: Vec<Entry> = DRUGS
        .iter()
        .filter_map(|(id, drugs, strong_from)| {
            let f = findings.iter().find(|f| f.item.id == *id && f.status == Status::Personal)?;
            let headline = f.headline.as_deref().unwrap_or_default();
            let level = if headline.contains("nicht eindeutig") || f.conclusion.is_none() {
                Level::Unclear
            } else if strong_from.zip(f.dosage).is_some_and(|(from, d)| d >= from)
                || headline.starts_with("Kaum")
                || headline.starts_with("Deutlich")
                || headline.starts_with("Sehr")
            {
                Level::Strong
            } else if f.tip.is_some() {
                Level::Check
            } else {
                Level::Usual
            };
            Some(Entry {
                id: (*id).into(),
                gene: f.item.gene.clone().unwrap_or_else(|| f.checks.first().map(|c| c.gene.clone()).unwrap_or_default()),
                drugs: drugs.iter().map(|(de, en)| ((*de).into(), (*en).into())).collect(),
                level,
            })
        })
        .collect();
    let rank = |l: &Level| match l {
        Level::Strong => 0,
        Level::Check => 1,
        Level::Unclear => 2,
        Level::Usual => 3,
    };
    out.sort_by_key(|e| rank(&e.level));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;
    use crate::import::{Build, Import, Variant};

    fn findings(rows: &[(&str, &str, u32, &str)]) -> Vec<Finding> {
        let data = Import {
            build: Some(Build::Grch37),
            assumed_build: false,
            source: None,
            format: "test",
            strand: "Vorwärtsstrang",
            rows: rows
                .iter()
                .map(|(id, chr, pos, call)| Variant { id: (*id).into(), chromosome: (*chr).into(), position: *pos, alleles: Some((*call).into()) })
                .collect(),
            skipped: 0,
        };
        crate::analysis::evaluate(&data, &Catalog::starter().unwrap()).unwrap()
    }

    #[test]
    fn every_rule_exists_in_the_catalog() {
        let ids: Vec<String> = Catalog::starter().unwrap().traits().unwrap().into_iter().map(|t| t.id).collect();
        for (id, _, _) in DRUGS {
            assert!(ids.iter().any(|i| i == id), "{id}");
        }
    }

    #[test]
    fn levels_follow_the_result() {
        let marker = |id: &str| {
            let catalog = Catalog::starter().unwrap();
            let m = catalog.marker(id).unwrap().clone();
            (m.2, m.3)
        };
        let (chr, pos) = marker("rs1799807");
        let (hchr, hpos) = marker("rs2395029");
        let usual = findings(&[("rs1799807", &chr, pos, "TT")]);
        assert_eq!(pass(&usual)[0].level, Level::Usual);
        let one = findings(&[("rs1799807", &chr, pos, "CT")]);
        assert_eq!(pass(&one)[0].level, Level::Check);
        let two = findings(&[("rs1799807", &chr, pos, "CC"), ("rs2395029", &hchr, hpos, "GT")]);
        let entries = pass(&two);
        assert!(entries.iter().all(|e| e.level == Level::Strong), "{entries:?}");
    }
}
