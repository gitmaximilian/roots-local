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
    ("vkorc1", &[("Phenprocoumon (Marcumar)", "Phenprocoumon"), ("Warfarin", "Warfarin")], Some(2)),
    ("warfarin", &[("Warfarin", "Warfarin")], None),
    ("cyp4f2-warfarin", &[("Warfarin", "Warfarin")], None),
    ("slco", &[("Simvastatin und andere Statine", "Simvastatin and other statins")], Some(2)),
    ("tpmt", &[("Azathioprin, Mercaptopurin, Tioguanin", "Azathioprine, mercaptopurine, thioguanine")], None),
    ("nudt15", &[("Azathioprin, Mercaptopurin, Tioguanin", "Azathioprine, mercaptopurine, thioguanine")], Some(2)),
    ("dpyd-splice-fluoropyrimidines", &[("5-Fluorouracil, Capecitabin", "5-fluorouracil, capecitabine")], Some(2)),
    ("dpyd-ile560ser-fluoropyrimidines", &[("5-Fluorouracil, Capecitabin", "5-fluorouracil, capecitabine")], Some(2)),
    ("dpyd", &[("5-Fluorouracil, Capecitabin", "5-fluorouracil, capecitabine")], None),
    ("cyp3a5-tacrolimus", &[("Tacrolimus", "Tacrolimus")], None),
    ("cyp3a5", &[("Tacrolimus", "Tacrolimus")], None),
    ("cyp2b6", &[("Efavirenz", "Efavirenz")], Some(2)),
    ("hla-b5701", &[("Abacavir", "Abacavir")], Some(1)),
    ("bche-atypical", &[("Succinylcholin, Mivacurium (Narkose)", "Succinylcholine, mivacurium (anaesthesia)")], Some(2)),
    ("nat2", &[("Isoniazid, Hydralazin", "Isoniazid, hydralazine")], None),
    ("g6pd", &[("Rasburicase, Primaquin, Tafenoquin, Dapson", "Rasburicase, primaquine, tafenoquine, dapsone")], None),
];

/// Results that join several genes the way the guidelines do. When one of them
/// is settled, it speaks for its drugs, and the single-gene results below it
/// no longer list those drugs.
const COMBINED: &[(&str, &[&str])] = &[
    ("dpyd", &["dpyd-splice-fluoropyrimidines", "dpyd-ile560ser-fluoropyrimidines"]),
    ("cyp3a5", &["cyp3a5-tacrolimus"]),
    ("warfarin", &["vkorc1", "cyp4f2-warfarin"]),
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
    /// Single-gene results this combined result speaks for.
    pub covers: Vec<String>,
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
                covers: Vec::new(),
            })
        })
        .collect();
    for (combined, parts) in COMBINED {
        let Some(drugs) = out.iter().find(|e| e.id == *combined && e.level != Level::Unclear).map(|e| e.drugs.clone()) else {
            continue;
        };
        for entry in out.iter_mut().filter(|e| parts.contains(&e.id.as_str())) {
            entry.drugs.retain(|d| !drugs.contains(d));
        }
        if let Some(entry) = out.iter_mut().find(|e| e.id == *combined) {
            entry.covers = parts.iter().map(|p| (*p).to_owned()).collect();
        }
        out.retain(|e| !e.drugs.is_empty());
    }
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

    fn marker(id: &str) -> (String, u32) {
        let m = Catalog::starter().unwrap().marker(id).unwrap().clone();
        (m.2, m.3)
    }

    fn rows(calls: &[(&str, &str)]) -> Vec<Finding> {
        let owned: Vec<_> = calls.iter().map(|(id, call)| {
            let (chr, pos) = marker(id);
            ((*id).to_string(), chr, pos, (*call).to_string())
        }).collect();
        let refs: Vec<_> = owned.iter().map(|(a, b, c, d)| (a.as_str(), b.as_str(), *c, d.as_str())).collect();
        findings(&refs)
    }

    fn headline(found: &[Finding], id: &str) -> Option<String> {
        found.iter().find(|f| f.item.id == id && f.status == Status::Personal)?.headline.clone()
    }

    #[test]
    fn warfarin_follows_the_label_table() {
        // VKORC1 −1639A copies (T), CYP2C9 *2 (T at rs1799853), *3 (C at rs1057910).
        let cases = [
            ("CC", "CC", "AA", "Übliche Empfindlichkeit für Warfarin"),
            ("CC", "CT", "AA", "Übliche Empfindlichkeit für Warfarin"),
            ("CC", "CC", "AC", "Erhöhte Empfindlichkeit für Warfarin"),
            ("CC", "CC", "CC", "Deutlich erhöhte Empfindlichkeit für Warfarin"),
            ("CT", "CT", "AA", "Erhöhte Empfindlichkeit für Warfarin"),
            ("CT", "CT", "AC", "Deutlich erhöhte Empfindlichkeit für Warfarin"),
            ("TT", "CC", "AA", "Erhöhte Empfindlichkeit für Warfarin"),
            ("TT", "CC", "AC", "Deutlich erhöhte Empfindlichkeit für Warfarin"),
        ];
        for (v, s2, s3, want) in cases {
            let found = rows(&[("rs9923231", v), ("rs1799853", s2), ("rs1057910", s3)]);
            assert_eq!(headline(&found, "warfarin").as_deref(), Some(want), "{v}/{s2}/{s3}");
        }
        // Three CYP2C9 variants do not fit two gene copies.
        let found = rows(&[("rs9923231", "CC"), ("rs1799853", "TT"), ("rs1057910", "AC")]);
        assert_eq!(headline(&found, "warfarin"), None);
        // The combined result speaks for warfarin; VKORC1 keeps phenprocoumon.
        let found = rows(&[("rs9923231", "TT"), ("rs1799853", "CC"), ("rs1057910", "AA"), ("rs2108622", "CC")]);
        let entries = pass(&found);
        let warfarin = entries.iter().filter(|e| e.drugs.iter().any(|d| d.0 == "Warfarin")).count();
        assert_eq!(warfarin, 1, "{entries:?}");
        let vkorc1 = entries.iter().find(|e| e.id == "vkorc1").unwrap();
        assert_eq!(vkorc1.drugs, vec![("Phenprocoumon (Marcumar)".to_string(), "Phenprocoumon".to_string())]);
        assert!(!entries.iter().any(|e| e.id == "cyp4f2-warfarin"));
    }

    #[test]
    fn dpyd_activity_score() {
        let cases = [
            (["CC", "AA", "TT", "CC"], Some("Üblicher DPD-Abbau (Aktivitätswert 2)"), Level::Usual),
            (["CC", "AA", "TT", "CT"], Some("Etwas langsamerer DPD-Abbau (Aktivitätswert 1,5)"), Level::Check),
            (["CT", "AA", "TT", "CC"], Some("Langsamerer DPD-Abbau (Aktivitätswert 1)"), Level::Check),
            (["CC", "AA", "AA", "CC"], Some("Langsamerer DPD-Abbau (Aktivitätswert 1)"), Level::Check),
            (["CT", "AA", "AT", "CC"], Some("Deutlich langsamerer DPD-Abbau (Aktivitätswert 0,5)"), Level::Strong),
            (["CT", "AC", "TT", "CC"], Some("Kaum DPD-Abbau (Aktivitätswert 0)"), Level::Strong),
            (["CT", "AC", "AT", "CC"], None, Level::Unclear),
        ];
        for (calls, want, level) in cases {
            let found = rows(&[("rs3918290", calls[0]), ("rs55886062", calls[1]), ("rs67376798", calls[2]), ("rs56038477", calls[3])]);
            assert_eq!(headline(&found, "dpyd").as_deref(), want, "{calls:?}");
            let entries = pass(&found);
            if want.is_some() {
                assert_eq!(entries.iter().find(|e| e.id == "dpyd").unwrap().level, level, "{calls:?}");
                assert!(!entries.iter().any(|e| e.id.starts_with("dpyd-")), "{entries:?}");
            } else {
                assert!(!entries.iter().any(|e| e.id == "dpyd"));
                assert!(entries.iter().any(|e| e.id.starts_with("dpyd-")), "single results stay without a score");
            }
        }
    }

    #[test]
    fn cyp3a5_counts_star_3_and_star_6() {
        let cases = [
            ("TT", "CC", "Du bildest CYP3A5"),
            ("CT", "CC", "Du bildest CYP3A5 teilweise"),
            ("TT", "CT", "Du bildest CYP3A5 teilweise"),
            ("CT", "CT", "Du bildest kein CYP3A5"),
            ("CC", "CC", "Du bildest kein CYP3A5"),
        ];
        for (s3, s6, want) in cases {
            let found = rows(&[("rs776746", s3), ("rs10264272", s6)]);
            assert_eq!(headline(&found, "cyp3a5").as_deref(), Some(want), "{s3}/{s6}");
        }
    }
}
