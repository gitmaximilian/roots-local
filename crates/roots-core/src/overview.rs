//! Turns single findings into what a person reads first: the findings that
//! matter most, the steps they lead to, and the area of life each belongs to.
//!
//! Steps come from `catalog/actions.json`. A rule links to a step only for the
//! results that carry a tip in the catalog; a score links to a step when its
//! percentile crosses a threshold. Several findings that lead to the same step
//! are merged into one step that lists all of them as its reasons.

use crate::{
    analysis::{Finding, Status},
    catalog::Confidence,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::OnceLock};

const ACTIONS: &str = include_str!("../../../catalog/actions.json");

/// The everyday areas the overview, the app, and the PDF are organized by.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum LifeArea {
    Food,
    Heart,
    Mind,
    Body,
    Medicines,
    Looks,
    Origins,
    Health,
}

impl LifeArea {
    pub const ALL: [LifeArea; 8] = [
        LifeArea::Food,
        LifeArea::Heart,
        LifeArea::Mind,
        LifeArea::Body,
        LifeArea::Medicines,
        LifeArea::Looks,
        LifeArea::Origins,
        LifeArea::Health,
    ];

    /// The area of a report section such as "07.2".
    pub fn of_section(section: &str) -> LifeArea {
        let chapter = section.get(..2).unwrap_or_default();
        match chapter {
            "15" => LifeArea::Medicines,
            "07" => LifeArea::Food,
            "09" => LifeArea::Heart,
            "16" if section.starts_with("16.3") => LifeArea::Heart,
            "08" | "12" => LifeArea::Mind,
            "06" => LifeArea::Body,
            "04" if section.starts_with("04.4") => LifeArea::Body,
            "04" | "05" => LifeArea::Looks,
            "01" | "02" | "03" => LifeArea::Origins,
            _ => LifeArea::Health,
        }
    }
}

/// When a step is due.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum When {
    Now,
    Checkup,
    Yearly,
    Situation,
    Habit,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub id: String,
    pub area: LifeArea,
    pub when: When,
    /// "self", "doctor", or "pharmacy".
    pub who: String,
    pub clinical: bool,
    pub title: String,
    pub short: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScoreTrigger {
    score: String,
    #[serde(default)]
    at_most: Option<f64>,
    #[serde(default)]
    at_least: Option<f64>,
    action: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Actions {
    actions: Vec<Action>,
    rules: HashMap<String, String>,
    scores: Vec<ScoreTrigger>,
}

fn actions() -> &'static Actions {
    static SET: OnceLock<Actions> = OnceLock::new();
    SET.get_or_init(|| serde_json::from_str(ACTIONS).expect("valid built-in actions"))
}

/// One finding with its place in the overview.
#[derive(Clone, Debug, Serialize)]
pub struct Ranked {
    pub id: String,
    pub area: LifeArea,
    /// Higher means more worth reading first. Only findings with a result rank.
    pub rank: f64,
    /// The step this finding leads to, if any.
    pub action: Option<String>,
    pub clinical: bool,
}

/// One step of "your next steps", with every finding that led to it.
#[derive(Clone, Debug, Serialize)]
pub struct Step {
    #[serde(flatten)]
    pub action: Action,
    /// Finding ids, most important first.
    pub reasons: Vec<String>,
    pub rank: f64,
    /// Why the step fits the reader's own context, in German; empty if it
    /// does not.
    pub fits: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Overview {
    /// Every finding with a result, most important first.
    pub findings: Vec<Ranked>,
    /// Steps, most important first.
    pub steps: Vec<Step>,
}

fn confidence_weight(value: Option<Confidence>) -> f64 {
    match value {
        Some(Confidence::High) => 3.0,
        Some(Confidence::Moderate) => 2.0,
        Some(Confidence::Low) | None => 1.0,
    }
}

/// How far the result is from what most people have, from 0 to 1.
fn unusual(finding: &Finding) -> f64 {
    if let Some(p) = finding.score.as_ref().and_then(|s| s.percentile) {
        return ((p - 50.0).abs() / 50.0).clamp(0.0, 1.0);
    }
    match finding.share {
        Some(share) => (1.0 - share).clamp(0.0, 1.0),
        None => 0.5,
    }
}

fn action_for(finding: &Finding) -> Option<&'static str> {
    let set = actions();
    if let Some(p) = finding.score.as_ref().and_then(|s| s.percentile) {
        return set
            .scores
            .iter()
            .find(|t| {
                t.score == finding.item.id
                    && t.at_most.is_none_or(|v| p <= v)
                    && t.at_least.is_none_or(|v| p >= v)
            })
            .map(|t| t.action.as_str());
    }
    finding.tip.as_ref()?;
    set.rules.get(&finding.item.id).map(String::as_str)
}

/// Like `build`, then moves the steps that fit the reader's context to the
/// front, keeping their order otherwise.
pub fn build_with(findings: &[Finding], context: &crate::context::Context) -> Overview {
    let mut overview = build(findings);
    for step in &mut overview.steps {
        step.fits = context.fits(&step.action.id, &step.reasons);
    }
    overview.steps.sort_by_key(|step| step.fits.is_empty());
    overview
}

/// Ranks findings and merges the steps they lead to.
pub fn build(findings: &[Finding]) -> Overview {
    let set = actions();
    let mut ranked: Vec<Ranked> = findings
        .iter()
        .filter(|f| f.status == Status::Personal && (f.headline.is_some() || f.conclusion.is_some()))
        .map(|f| {
            let action = action_for(f);
            let rank = confidence_weight(f.confidence)
                * (0.4 + unusual(f))
                * if action.is_some() { 2.0 } else { 1.0 };
            Ranked {
                id: f.item.id.clone(),
                area: LifeArea::of_section(&f.item.section),
                rank: (rank * 1000.0).round() / 1000.0,
                action: action.map(str::to_owned),
                clinical: f.item.is_clinical(),
            }
        })
        .collect();
    ranked.sort_by(|a, b| b.rank.total_cmp(&a.rank).then_with(|| a.id.cmp(&b.id)));

    let mut steps: Vec<Step> = Vec::new();
    for finding in &ranked {
        let Some(id) = &finding.action else { continue };
        if let Some(step) = steps.iter_mut().find(|s| &s.action.id == id) {
            step.reasons.push(finding.id.clone());
            continue;
        }
        let Some(action) = set.actions.iter().find(|a| &a.id == id) else {
            continue;
        };
        steps.push(Step {
            action: action.clone(),
            reasons: vec![finding.id.clone()],
            rank: finding.rank,
            fits: Vec::new(),
        });
    }
    Overview {
        findings: ranked,
        steps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_are_consistent() {
        let set = actions();
        let ids: std::collections::HashSet<_> = set.actions.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids.len(), set.actions.len(), "duplicate action id");
        for (rule, action) in &set.rules {
            assert!(ids.contains(action.as_str()), "{rule} -> {action}");
        }
        for trigger in &set.scores {
            assert!(ids.contains(trigger.action.as_str()), "{}", trigger.score);
            assert!(trigger.at_most.is_some() != trigger.at_least.is_some(), "{}", trigger.score);
        }
        for action in &set.actions {
            assert!(["self", "doctor", "pharmacy"].contains(&action.who.as_str()), "{}", action.id);
            assert!(action.title.chars().count() <= 60, "{}", action.id);
            assert!(action.short.chars().count() <= 90, "{}", action.id);
            assert_ne!(crate::locale::english(&action.title), action.title, "no English title {}", action.id);
            assert_ne!(crate::locale::english(&action.short), action.short, "no English text {}", action.id);
            assert!(set.rules.values().any(|a| a == &action.id)
                || set.scores.iter().any(|t| t.action == action.id), "unused {}", action.id);
        }
    }

    #[test]
    fn every_rule_with_a_tip_leads_to_a_step() {
        let catalog: serde_json::Value = serde_json::from_str(crate::catalog::STARTER).unwrap();
        let rules = &actions().rules;
        for item in catalog["traits"].as_array().unwrap() {
            let outcome_tip = item["outcomes"].as_array().is_some_and(|o| o.iter().any(|o| o["tip"].is_string()));
            let effect_tip = item["effect"]["tips"].as_array().is_some_and(|t| t.iter().any(|t| t.is_string()));
            let id = item["id"].as_str().unwrap();
            if outcome_tip || effect_tip {
                assert!(rules.contains_key(id), "rule {id} has a tip but no step");
            } else {
                assert!(!rules.contains_key(id), "rule {id} has no tip but a step");
            }
        }
    }

    #[test]
    fn score_ids_exist() {
        let scores: serde_json::Value =
            serde_json::from_str(include_str!("../../../catalog/gwas-scores.json")).unwrap();
        let ids: Vec<_> = scores["traits"].as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap()).collect();
        for trigger in &actions().scores {
            assert!(ids.contains(&trigger.score.as_str()), "{}", trigger.score);
        }
    }

    #[test]
    fn sections_map_to_areas() {
        assert_eq!(LifeArea::of_section("15.2"), LifeArea::Medicines);
        assert_eq!(LifeArea::of_section("16.3"), LifeArea::Heart);
        assert_eq!(LifeArea::of_section("16.1"), LifeArea::Health);
        assert_eq!(LifeArea::of_section("04.4"), LifeArea::Body);
        assert_eq!(LifeArea::of_section("04.1"), LifeArea::Looks);
        assert_eq!(LifeArea::of_section("01.5"), LifeArea::Origins);
    }
}
