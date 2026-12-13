//! What the reader tells about themself: an age range, sex, smoking and the
//! medicines taken today. Every part is optional. The context lives only in
//! the session's memory and is never stored. It never changes a result: it
//! moves the next steps that fit it to the front and says why they fit.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Age {
    #[serde(rename = "under-30")]
    Under30,
    #[serde(rename = "30-49")]
    From30,
    #[serde(rename = "50-69")]
    From50,
    #[serde(rename = "70-plus")]
    From70,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sex {
    Female,
    Male,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Medicine {
    Statin,
    Clopidogrel,
    Coumarin,
    AcidBlocker,
    Antidepressant,
    Painkiller,
    Thiopurine,
    Fluoropyrimidine,
    Tacrolimus,
    Hormones,
    Tuberculosis,
    Hiv,
}

/// Each medicine with its German name, as the app lists it, and the rules
/// whose results concern it.
pub const MEDICINES: &[(Medicine, &str, &[&str])] = &[
    (Medicine::Statin, "Statine gegen Cholesterin", &["slco"]),
    (Medicine::Clopidogrel, "Clopidogrel", &["cyp2c19-clopidogrel"]),
    (Medicine::Coumarin, "Marcumar oder Warfarin", &["vkorc1", "warfarin", "cyp4f2-warfarin"]),
    (Medicine::AcidBlocker, "Magenschutz wie Pantoprazol", &["cyp2c19"]),
    (Medicine::Antidepressant, "Citalopram, Escitalopram oder Sertralin", &["cyp2c19"]),
    (Medicine::Painkiller, "Ibuprofen oder Celecoxib", &["cyp2c9"]),
    (Medicine::Thiopurine, "Azathioprin oder Mercaptopurin", &["tpmt", "nudt15"]),
    (Medicine::Fluoropyrimidine, "5-FU oder Capecitabin", &["dpyd", "dpyd-splice-fluoropyrimidines", "dpyd-ile560ser-fluoropyrimidines"]),
    (Medicine::Tacrolimus, "Tacrolimus", &["cyp3a5", "cyp3a5-tacrolimus"]),
    (Medicine::Hormones, "Pille oder Hormone", &["prothrombin", "clotting-study"]),
    (Medicine::Tuberculosis, "Isoniazid oder Hydralazin", &["nat2"]),
    (Medicine::Hiv, "Abacavir oder Efavirenz", &["hla-b5701", "cyp2b6"]),
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Context {
    pub age: Option<Age>,
    pub sex: Option<Sex>,
    pub smoking: Option<bool>,
    #[serde(default)]
    pub medicines: Vec<Medicine>,
}

impl Context {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Why a step fits this context, in German, given the step and the
    /// findings that led to it. Empty when it does not fit.
    pub fn fits(&self, step: &str, reasons: &[String]) -> Vec<String> {
        let mut out = Vec::new();
        for (medicine, name, rules) in MEDICINES {
            if self.medicines.contains(medicine) && reasons.iter().any(|r| rules.contains(&r.as_str())) {
                out.push(format!("Du nimmst gerade {name}."));
            }
        }
        if self.smoking == Some(true)
            && ["smoke-stop", "lungs-protect", "heart-habits", "eyes-check"].contains(&step)
        {
            out.push("Du rauchst.".into());
        }
        if matches!(self.age, Some(Age::From50 | Age::From70))
            && ["eyes-check", "pulse-check", "brain-habits"].contains(&step)
        {
            out.push("Du bist 50 oder älter.".into());
        }
        match (self.sex, step) {
            (Some(Sex::Male), "iron-check") => out.push("Bei Männern zeigt sich zu viel Eisen früher.".into()),
            (Some(Sex::Male), "hair-dermatologist") => out.push("Erblicher Haarausfall betrifft vor allem Männer.".into()),
            (Some(Sex::Female), "clot-mention") => out.push("Pille, Schwangerschaft und Wechseljahre zählen bei Frauen mit.".into()),
            _ => {}
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_app_format() {
        let context: Context =
            serde_json::from_str(r#"{"age":"50-69","sex":"female","smoking":true,"medicines":["statin","hormones"]}"#).unwrap();
        assert_eq!(context.age, Some(Age::From50));
        assert_eq!(context.medicines, [Medicine::Statin, Medicine::Hormones]);
        assert!(serde_json::from_str::<Context>(r#"{"weight":80}"#).is_err());
        assert!(Context::default().is_empty());
    }

    #[test]
    fn fits_name_the_reason() {
        let context = Context { medicines: vec![Medicine::Statin], smoking: Some(true), ..Default::default() };
        assert_eq!(context.fits("medicine-pass", &["slco".into()]), ["Du nimmst gerade Statine gegen Cholesterin."]);
        assert!(context.fits("medicine-pass", &["tpmt".into()]).is_empty());
        assert_eq!(context.fits("lungs-protect", &["serpina1-pi-z".into()]), ["Du rauchst."]);
    }

    #[test]
    fn every_rule_and_step_exists() {
        let ids: Vec<String> = crate::catalog::Catalog::starter().unwrap().traits().unwrap().into_iter().map(|t| t.id).collect();
        for (_, _, rules) in MEDICINES {
            for rule in *rules {
                assert!(ids.iter().any(|i| i == rule), "{rule}");
            }
        }
        let actions: serde_json::Value = serde_json::from_str(include_str!("../../../catalog/actions.json")).unwrap();
        let steps: Vec<&str> = actions["actions"].as_array().unwrap().iter().map(|a| a["id"].as_str().unwrap()).collect();
        for step in ["smoke-stop", "lungs-protect", "heart-habits", "eyes-check", "pulse-check", "brain-habits", "iron-check", "hair-dermatologist", "clot-mention"] {
            assert!(steps.contains(&step), "{step}");
        }
        // Every reason has an English text.
        let all = Context {
            age: Some(Age::From70),
            sex: Some(Sex::Male),
            smoking: Some(true),
            medicines: MEDICINES.iter().map(|m| m.0).collect(),
        };
        let female = Context { sex: Some(Sex::Female), ..Default::default() };
        let every_rule: Vec<String> = ids.clone();
        for step in steps {
            for reason in all.fits(step, &every_rule).into_iter().chain(female.fits(step, &every_rule)) {
                assert_ne!(crate::locale::english(&reason), reason, "no English for {reason}");
            }
        }
    }
}
