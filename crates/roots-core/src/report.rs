use crate::{
    analysis::{Finding, Status, Summary},
    catalog::{structure, Chapter},
    external::{External, Family},
    locale::{self, Language},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Options {
    pub short: bool,
    pub name: Option<String>,
    pub include_calls: bool,
    pub include_relatives: bool,
    pub include_clinical: bool,
    pub include_lineage: bool,
    pub language: Language,
    /// Render the one-page medicine pass instead of the report. Exporting the
    /// pass is the explicit opt-in for its medication findings.
    pub pass: bool,
    /// The QR code of the medicine pass as rows of 0 and 1, drawn by the app.
    pub qr: Option<Vec<String>>,
}

#[derive(Clone, Serialize)]
pub struct Model {
    pub summary: Summary,
    pub catalog_version: String,
    pub findings: Vec<Finding>,
    pub chapters: Vec<Chapter>,
    pub external: External,
    pub family: Option<Family>,
    pub trio: Option<crate::external::Trio>,
    /// What two people could pass on together, after a partner file was read.
    pub couple: Option<crate::couple::Couple>,
    pub clinical: Option<crate::clinical::Matches>,
    pub maternal_lineage: Option<crate::lineage::Maternal>,
    pub sequence: Option<crate::cram::Coverage>,
    pub example: bool,
    pub scores: Vec<crate::pgs::Result>,
    pub provenance: Option<crate::catalog::Manifest>,
    pub gwas_total: usize,
    /// Findings ranked by importance and the steps they lead to.
    pub overview: crate::overview::Overview,
    /// Drugs per drug-response result, for the medicine pass.
    pub medicines: Vec<crate::medicines::Entry>,
    /// The ancestry estimate as numbers, when the file has enough markers.
    pub ancestry: Option<crate::ancestry::View>,
    /// Maternal and paternal haplogroups read from the file itself.
    pub lineages: crate::haplogroups::Lineages,
    /// Ancestry along the chromosomes, for whole-genome files.
    pub painting: Option<crate::painting::Painting>,
    /// The reader's own context, only in memory; see `context`.
    pub context: crate::context::Context,
    /// The medicines the context can name, with their German names.
    pub context_medicines: Vec<(crate::context::Medicine, String)>,
}
#[derive(Serialize)]
struct Document {
    #[serde(flatten)]
    model: Model,
    options: Options,
    personal: usize,
    research: usize,
    missing: usize,
    variant_index: Vec<(String, String, String)>,
    /// How each result is backed, 0 (a single study) to 3 (a guideline), by id.
    evidence: std::collections::BTreeMap<String, u8>,
    /// Positions of each rule with a genotype, and all of its positions.
    measured: std::collections::BTreeMap<String, (usize, usize)>,
    version: &'static str,
}

/// The one evidence scale: every evidence text of the built-in catalog and
/// its step, shared with the app.
pub fn evidence_scale() -> &'static std::collections::HashMap<String, u8> {
    static SCALE: std::sync::OnceLock<std::collections::HashMap<String, u8>> = std::sync::OnceLock::new();
    SCALE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../catalog/evidence-scale.json")).expect("valid built-in evidence scale")
    })
}

/// How a result is backed: 3 a treatment guideline, 2 clinically studied,
/// 1 several large studies, 0 a single study or a score. None for readings
/// of the whole genome. The app's `evidenceTier` uses the same rules.
pub fn evidence_tier(finding: &crate::analysis::Finding) -> Option<u8> {
    use crate::catalog::Method;
    match finding.item.method {
        Method::Genome => return None,
        Method::Score | Method::Gwas => return Some(0),
        _ => {}
    }
    if finding.item.study.is_some() {
        return Some(0);
    }
    let e = finding.item.evidence.as_str();
    if let Some(tier) = evidence_scale().get(e) {
        return Some(*tier);
    }
    // Texts from catalogs loaded later, which the scale does not list yet.
    let any = |words: &[&str]| words.iter().any(|w| e.contains(w));
    Some(if any(&["Leitlinie", "Gen-Wirkstoff"]) {
        3
    } else if any(&["Klinisch", "Risikofaktor", "Gut untersucht", "Funktionelle Variante"]) {
        2
    } else if any(&["Repliziert", "Genomweit", "Pigmentierung", "Kombination", "Bevölkerungsgenetik"]) {
        1
    } else {
        0
    })
}

impl Model {
    pub fn new(
        summary: Summary,
        catalog_version: String,
        findings: Vec<Finding>,
        example: bool,
    ) -> Self {
        let overview = crate::overview::build(&findings);
        let context_medicines = crate::context::MEDICINES.iter().map(|(id, name, _)| (*id, (*name).to_owned())).collect();
        let medicines = crate::medicines::pass(&findings);
        Self {
            summary,
            catalog_version,
            findings,
            chapters: structure(),
            external: External::default(),
            family: None,
            trio: None,
            couple: None,
            clinical: None,
            maternal_lineage: None,
            sequence: None,
            example,
            scores: Vec::new(),
            provenance: None,
            gwas_total: 0,
            overview,
            medicines,
            ancestry: None,
            lineages: Default::default(),
            painting: None,
            context: Default::default(),
            context_medicines,
        }
    }
    pub fn apply_catalog(
        &mut self,
        data: &crate::import::Import,
        catalog: &crate::catalog::Catalog,
    ) -> Result<(), String> {
        let (gwas_total, mut findings) = crate::analysis::evaluate_with_coverage(data, catalog)?;
        let (ancestry, view) = crate::ancestry::analyse(data);
        // Scores are compared with people of the same ancestry mix when there is an estimate.
        let shares: Option<std::collections::HashMap<String, f64>> =
            view.as_ref().map(|v| v.regions.iter().map(|r| (r.id.clone(), r.share)).collect());
        findings.extend(crate::trait_scores::evaluate_with(data, shares.as_ref()));
        findings.extend(crate::genome::evaluate(data));
        findings.extend(ancestry);
        self.painting = view.as_ref().and_then(|v| {
            let shares: Vec<f64> = v.regions.iter().map(|r| r.share).collect();
            crate::painting::paint(data, &shares)
        });
        self.ancestry = view;
        self.lineages = crate::haplogroups::analyse(data);
        self.findings = findings;
        if let Some(trio) = &self.trio {
            crate::analysis::resolve_bitter_phase(&mut self.findings, trio);
        }
        self.gwas_total = gwas_total;
        self.catalog_version = catalog.version.clone();
        self.scores = crate::pgs::calculate(data, &catalog.scores);
        self.provenance = catalog.provenance.clone();
        self.refresh_overview();
        Ok(())
    }

    pub fn apply_trio(&mut self, trio: crate::external::Trio) {
        crate::analysis::resolve_bitter_phase(&mut self.findings, &trio);
        self.trio = Some(trio);
        self.refresh_overview();
    }

    /// Adds genotypes read from a CRAM file to the analysis.
    ///
    /// Positions the raw data file lacks are filled from the reads and every
    /// finding is evaluated again. `coverage` holds all positions read; the
    /// stored copy keeps only catalog markers, so the app and the PDF list
    /// those and not the thousands of score variants.
    pub fn apply_sequence(
        &mut self,
        data: &crate::import::Import,
        catalog: &crate::catalog::Catalog,
        coverage: &crate::cram::Coverage,
    ) -> Result<(), String> {
        let mut coverage = coverage.clone();
        let merged = crate::cram::merge(data, &mut coverage);
        self.apply_catalog(&merged, catalog)?;
        let ids: std::collections::HashSet<String> =
            catalog.markers()?.into_iter().map(|m| m.0).collect();
        coverage.targets.retain(|t| ids.contains(&t.id));
        self.sequence = Some(coverage);
        Ok(())
    }

    /// Ranks the findings again after they changed.
    pub fn refresh_overview(&mut self) {
        self.overview = crate::overview::build_with(&self.findings, &self.context);
        self.medicines = crate::medicines::pass(&self.findings);
    }
}

fn document(model: &Model, mut options: Options) -> Document {
    if options.pass {
        options.include_clinical = true;
    }
    options.name = options
        .name
        .take()
        .map(|v| {
            v.trim()
                .chars()
                .filter(|c| !c.is_control())
                .take(120)
                .collect()
        })
        .filter(|s: &String| !s.is_empty());
    let evidence = model
        .findings
        .iter()
        .filter_map(|f| Some((f.item.id.clone(), evidence_tier(f)?)))
        .collect();
    let measured = model
        .findings
        .iter()
        .filter(|f| !f.checks.is_empty() && f.score.is_none())
        .map(|f| (f.item.id.clone(), (f.checks.iter().filter(|c| c.call.is_some()).count(), f.checks.len())))
        .collect();
    let mut model = model.clone();
    model.chapters = crate::catalog::localized_structure(options.language);
    if options.language == Language::En {
        for finding in &mut model.findings {
            locale::translate(&mut finding.item.title);
            locale::translate(&mut finding.item.evidence);
            locale::translate(&mut finding.item.summary);
            locale::translate(&mut finding.item.population);
            locale::translate(&mut finding.item.limits);
            locale::translate(&mut finding.message);
            if let Some(conclusion) = &mut finding.conclusion {
                locale::translate(conclusion);
            }
            if let Some(meaning) = &mut finding.meaning {
                locale::translate(meaning);
            }
            if let Some(headline) = &mut finding.headline {
                locale::translate(headline);
            }
            if let Some(tip) = &mut finding.tip {
                locale::translate(tip);
            }
            if let Some(plain) = &mut finding.item.plain {
                locale::translate(&mut plain.about);
                locale::translate(&mut plain.action);
                if let Some(background) = &mut plain.background {
                    locale::translate(background);
                }
                if let Some(numbers) = &mut plain.numbers {
                    locale::translate(numbers);
                }
            }
            for (label, _) in &mut finding.item.sources {
                locale::translate(label);
            }
            for check in &mut finding.checks {
                check.status = locale::english(check.status);
                locale::translate(&mut check.gene);
            }
        }
        for score in &mut model.scores {
            locale::translate(&mut score.title);
            locale::translate(&mut score.population);
        }
    }
    if options.language == Language::En {
        for step in &mut model.overview.steps {
            locale::translate(&mut step.action.title);
            locale::translate(&mut step.action.short);
            step.fits.iter_mut().for_each(locale::translate);
        }
    }
    // A QR code is a square of at most 177 modules (version 40), only for the pass.
    if !options.pass
        || options.qr.as_ref().is_some_and(|rows| {
            rows.len() > 177 || rows.iter().any(|r| r.len() != rows.len() || !r.bytes().all(|b| b == b'0' || b == b'1'))
        })
    {
        options.qr = None;
    }
    if !options.include_clinical {
        model.medicines.clear();
        model.couple = None;
        let hidden: std::collections::HashSet<String> = model
            .overview
            .findings
            .iter()
            .filter(|f| f.clinical)
            .map(|f| f.id.clone())
            .collect();
        model.overview.findings.retain(|f| !f.clinical);
        model.overview.steps.retain_mut(|step| {
            step.reasons.retain(|id| !hidden.contains(id));
            !step.action.clinical && !step.reasons.is_empty()
        });
        model.clinical = None;
        for finding in &mut model.findings {
            if finding.item.is_clinical() {
                for check in &mut finding.checks {
                    check.call = None;
                }
                finding.headline = None;
                finding.share = None;
                finding.tip = None;
                if finding.conclusion.is_none() {
                    continue;
                }
                finding.conclusion = None;
                finding.meaning = None;
                finding.confidence = None;
                finding.dosage = None;
                finding.score = None;
                finding.status = Status::Research;
                finding.message = locale::english_if(
                    options.language,
                    "Medizinischer Befund ausgeblendet. Aktiviere medizinische Befunde, um ihn zu sehen.",
                );
            }
        }
    }
    let personal = model
        .findings
        .iter()
        .filter(|f| f.status == Status::Personal)
        .count();
    let research = model
        .findings
        .iter()
        .filter(|f| f.status == Status::Research)
        .count();
    let missing = model.findings.len() - personal - research;
    if !options.include_lineage {
        model.maternal_lineage = None;
    }
    if !options.include_relatives {
        for (i, relative) in model.external.matches.iter_mut().enumerate() {
            relative.name = format!(
                "{} {}",
                if options.language == Language::En {
                    "Match"
                } else {
                    "Treffer"
                },
                i + 1
            );
        }
        for (i, segment) in model.external.segments.iter_mut().enumerate() {
            segment.name = format!("Segment {}", i + 1);
        }
    }
    if !options.include_calls {
        for finding in &mut model.findings {
            finding.dosage = None;
            for check in &mut finding.checks {
                check.call = None;
            }
        }
        if let Some(trio) = &mut model.trio {
            trio.assignments.clear();
        }
        if let Some(sequence) = &mut model.sequence {
            for target in &mut sequence.targets {
                target.bases = [0; 4];
            }
        }
        if let Some(clinical) = &mut model.clinical {
            for variant in &mut clinical.variants {
                variant.alternate = ' ';
                variant.copies = 0;
            }
        }
    }
    let mut variant_index: Vec<_> = model
        .findings
        .iter()
        .flat_map(|item| {
            item.checks
                .iter()
                .map(|c| (c.id.clone(), c.gene.clone(), item.item.id.clone()))
        })
        .collect();
    variant_index.sort();
    variant_index.dedup();
    Document {
        model,
        options,
        personal,
        research,
        missing,
        variant_index,
        evidence,
        measured,
        version: env!("CARGO_PKG_VERSION"),
    }
}

/// The input for one PDF: which template to use and its `report.json` data.
pub struct Prepared {
    /// Render the one-page medicine pass instead of the report.
    pub pass: bool,
    pub data: Vec<u8>,
}

/// Applies the export options (language, privacy choices) and serializes the
/// data that the Typst templates read.
pub fn prepare(model: &Model, options: Options) -> Result<Prepared, String> {
    let pass = options.pass;
    let document = document(model, options);
    let data = serde_json::to_vec(&document).map_err(|_| "Das Reportmodell ist ungültig.")?;
    Ok(Prepared { pass, data })
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_built_in_rule_sits_on_the_evidence_scale() {
        let scale = super::evidence_scale();
        assert!(scale.values().all(|tier| *tier <= 3));
        for item in crate::catalog::Catalog::starter().unwrap().traits().unwrap() {
            assert!(scale.contains_key(&item.evidence), "{}: {}", item.id, item.evidence);
            assert_ne!(crate::locale::english(&item.evidence), item.evidence, "no English for {}", item.evidence);
        }
        // Medicine rules that a guideline names sit on its step.
        for item in crate::catalog::Catalog::starter().unwrap().traits().unwrap() {
            if item.sources.iter().any(|s| s.1.contains("cpicpgx.org")) && item.section.starts_with("15.") {
                assert_eq!(scale[&item.evidence], 3, "{}", item.id);
            }
        }
    }
}
