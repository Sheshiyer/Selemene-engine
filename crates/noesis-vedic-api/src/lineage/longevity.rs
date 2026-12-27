//! Spec-only longevity selector guardrail.
//!
//! Strictly non-emitting: NEVER computes or outputs a longevity tier, lifespan, or mortality claim.

use serde::{Deserialize, Serialize};

use super::types::{ProvenanceStatus, SutraCitation};

/// Spec-only longevity guardrail record.
///
/// Always carries `status = "spec-only-not-emitted"`, `tier = None`, and
/// `guardrail = "non-medical-non-mortality"`. No longevity calculator exists in this module.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LongevitySelectorSpec {
    pub status: String,
    pub tier: Option<String>,
    pub guardrail: String,
    pub prohibited_outputs: Vec<String>,
    pub open_taxonomy: String,
    pub citations: Vec<SutraCitation>,
}

impl Default for LongevitySelectorSpec {
    fn default() -> Self {
        Self {
            status: "spec-only-not-emitted".to_string(),
            tier: None,
            guardrail: "non-medical-non-mortality".to_string(),
            prohibited_outputs: vec![
                "lifespan_years".to_string(),
                "death_date".to_string(),
                "mortality_prediction".to_string(),
                "medical_diagnosis".to_string(),
            ],
            open_taxonomy: "Pinda/Anitya/Nitya 4-tier labels vs Jaimini Three Pairs (Alpayu/Madhyayu/Purnayu + Balarishta) remain open pending primary source verification".to_string(),
            citations: vec![
                SutraCitation::new(
                    "Jaimini Upadesa Sutras",
                    "2.1.1-4",
                    ProvenanceStatus::OpenUnconfirmed,
                    "Three Pairs longevity taxonomy (Alpayu/Madhyayu/Purnayu) vs 4-tier labels remains spec-only and is never emitted.",
                ),
                SutraCitation::new(
                    "noesis.vedic-lineage.v1 Policy",
                    "Non-medical / non-mortality guardrail",
                    ProvenanceStatus::TextuallyConfirmed,
                    "Prohibits emitting lifespan years, death dates, mortality predictions, or medical diagnoses.",
                ),
            ],
        }
    }
}
