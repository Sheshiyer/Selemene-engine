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
            open_taxonomy: "Pedagogical fusion of BPHS 43.31-39 (Pindayu/Amsayu/Nisargayu), JUS 2.1.1-66 (Three Pairs + Balarishta), and Charaka Indriya Sthana / Prasna Marga (Niyata/Aniyata); never emits a tier or lifespan.".to_string(),
            citations: vec![
                SutraCitation::new(
                    "BPHS, JUS & Charaka Samhita / Prasna Marga",
                    "BPHS 43.31-39; JUS 2.1.1-66; Charaka Indriya Sthana / Prasna Marga (Niyata/Aniyata)",
                    ProvenanceStatus::ParamparaOral,
                    "Pedagogical fusion of BPHS Ayurdaya, JUS Three Pairs, and Niyata/Aniyata karma; strictly spec-only-not-emitted with tier = None.",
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
