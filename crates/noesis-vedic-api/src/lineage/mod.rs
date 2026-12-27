//! Deterministic `noesis.vedic-lineage.v1` Vedic lineage calculators.
//!
//! Provides exact Rust parity with the canonical `noesis.vedic-lineage.v1` contract:
//! - Classical BPHS / Jaimini Upadesa Sutra provenance (`SutraCitation`) on every calculator output
//! - Chara Karakas (`SevenGraha` default preserving `together-vedic.v1` + `EightGrahaVisti` variant,
//!   degree-tie guard, shallow DK flag, and SJC `FemaleChartGuidance`)
//! - Gandanta 3°20′ junctions, near-boundary detection, and practice-only `ShreemReference`
//! - Confirmed Dig Chakra & Kala Chakra 8-spoke + center wheels and AK <-> DK synastry
//! - Parashara -> Jaimini Arudhas (`AL`, `A4`, `A7`, `UL`) with BPHS 29.4 exceptions,
//!   explicit unapplied dual-lordship notes, and cross-chart Arudha locks
//! - D10 Dasamsa, 5th-lord specialization axis, and 12-sign D10 Jupiter niche table
//! - Personal Akshaya Tritiya (lord of 3rd from natal Jupiter)
//! - Spec-only non-emitting `LongevitySelectorSpec` guardrail
//! - Composite two-subject `derive_lineage_bundle` builder with zero raw birth data emitted.

pub mod arudha;
pub mod chakra;
pub mod gandanta;
pub mod karakas;
pub mod longevity;
pub mod specialization;
pub mod timing;
pub mod types;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

use crate::birth_chart::types::ZodiacSign;
use crate::error::{VedicApiError, VedicApiResult};

pub use arudha::{
    arudhas_parashara_jaimini, calculate_arudha, cross_chart_arudha_locks, ArudhaEntry,
    ArudhaException, ArudhaLabel, CrossChartArudhaLock, DualLordshipNote, JaiminiArudha,
    ParasharaFoundation, ParasharaJaiminiArudhas,
};
pub use chakra::{
    dig_chakra_graha, dig_vs_kala_entry, dig_vs_kala_overlay, kala_chakra_graha,
    kala_chakra_opposite, kala_chakra_synastry, ChakraDirection, ChakraGrahaAnchor,
    ConjunctionModifiers, DigKalaEntry, DigKalaOverlay, KalaChakraLink, KalaChakraLinkStatus,
    KalaChakraSynastry, SignLordLinkage, SynastryAsymmetry,
};
pub use gandanta::{
    calculate_gandanta, gandanta_point, GandantaEdge, GandantaPoint, GandantaReport,
    ShreemComponents, ShreemReference, GANDANTA_BOUNDARY_EPSILON, GANDANTA_JUNCTION_WIDTH_DEG,
    GANDANTA_NEAR_BOUNDARY_DEG,
};
pub use karakas::{
    calculate_karakas, karakas_eight_graha_visti, karakas_seven_graha, FemaleChartGuidance,
    KarakaEntry, KarakaRole, KarakaScheme, KarakaStatus, KarakasReport, ShallowDkFlag,
    KARAKA_DEGREE_TIE_EPSILON, SHALLOW_DK_THRESHOLD_DEG,
};
pub use longevity::LongevitySelectorSpec;
pub use specialization::{
    d10_jupiter_niche_table, dasamsa_sign, lookup_d10_jupiter_niche, specialization_and_niche,
    D10JupiterNiche, D10JupiterReport, DasamsaPosition, FifthLordAxisSignal, FifthLordEntry,
    SpecializationReport, DASAMSA_BOUNDARY_EPSILON,
};
pub use timing::{personal_akshaya_tritiya, ActivePeriods, PersonalAkshayaTritiya};
pub use types::{
    classical_lord, from_chart_sign, normalize_longitude, sign_from_index, sign_index, sign_of,
    to_chart_sign, validate_natal_longitude, whole_sign_house, ChartGender, GrahaPositions,
    LineageChart, ProvenanceStatus, SutraCitation,
};

/// Canonical schema identifier for `noesis.vedic-lineage.v1`.
pub const LINEAGE_SCHEMA_VERSION: &str = "noesis.vedic-lineage.v1";

/// Input describing one subject for `derive_lineage_bundle` (synthetic ID + derived longitudes only).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LineageSubjectInput {
    pub id: String,
    pub chart: LineageChart,
    #[serde(default)]
    pub chart_gender: ChartGender,
    #[serde(default)]
    pub active_periods: Option<ActivePeriods>,
}

/// Lagna summary emitted in each subject profile (derived longitude & sign only).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LagnaSummary {
    pub longitude: f64,
    pub sign: ZodiacSign,
}

/// Complete lineage profile computed for a single subject.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LineageProfile {
    pub id: String,
    pub lagna: LagnaSummary,
    pub karakas_default_7: KarakasReport,
    pub karakas_variant_visti8: KarakasReport,
    pub gandanta: GandantaReport,
    pub arudhas_parashara_jaimini: ParasharaJaiminiArudhas,
    pub specialization_niche: SpecializationReport,
    pub personal_akshaya_tritiya: PersonalAkshayaTritiya,
    pub longevity_selector: LongevitySelectorSpec,
}

/// Paired 7-graha default and 8-graha Visti Kala Chakra synastry reports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineageSynastryBundle {
    pub default_7_graha: KalaChakraSynastry,
    pub variant_8_graha_visti: KalaChakraSynastry,
}

/// Policy guardrails attached to every `VedicLineageBundle`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineagePolicy {
    pub deterministic_anchors_win_on_conflict: bool,
    pub generated_narrative_is_texture_only: bool,
    pub raw_birth_data_emitted: bool,
}

impl Default for LineagePolicy {
    fn default() -> Self {
        Self {
            deterministic_anchors_win_on_conflict: true,
            generated_narrative_is_texture_only: true,
            raw_birth_data_emitted: false,
        }
    }
}

/// Complete composite `noesis.vedic-lineage.v1` bundle for two subjects.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VedicLineageBundle {
    pub schema: String,
    pub source: String,
    pub default_karaka_scheme: KarakaScheme,
    pub dig_vs_kala_chakra: DigKalaOverlay,
    pub profiles: [LineageProfile; 2],
    pub kala_chakra_synastry: LineageSynastryBundle,
    pub cross_chart_arudhas: Vec<CrossChartArudhaLock>,
    pub longevity_selector: LongevitySelectorSpec,
    pub policy: LineagePolicy,
    pub citations: Vec<SutraCitation>,
}

/// Derive the complete `noesis.vedic-lineage.v1` profile for a single subject.
pub fn derive_lineage_profile(input: &LineageSubjectInput) -> VedicApiResult<LineageProfile> {
    if input.id.trim().is_empty() {
        return Err(VedicApiError::InvalidInput {
            field: "subject.id".to_string(),
            message: "Subject ID must be non-empty".to_string(),
        });
    }
    build_profile(input)
}

/// Canonical classical BPHS / JUS / Parampara citations for `noesis.vedic-lineage.v1`.
pub fn canonical_lineage_citations() -> Vec<SutraCitation> {
    vec![
        SutraCitation::new(
            "BPHS & Muhurta Chintamani",
            "BPHS 6.13-14, 29.1-5, 30.1-6, 32.1-5, 43.31-39, 46.157, Ch. 80, Ch. 92/94; Muhurta Chintamani Ch. 2",
            ProvenanceStatus::TextuallyConfirmed,
            "Core Dasamsa (D10), Arudha Pada exceptions, Chara Karaka ranking, dual-lordship scope, Stri Jataka female-chart adjustments, and Gandanta sandhi foundations.",
        ),
        SutraCitation::new(
            "Jaimini Upadesa Sutras",
            "JUS 1.1.10-18, 1.1.29-31, 1.4.1-3, 2.1.1-66, 2.3.5-14",
            ProvenanceStatus::TextuallyConfirmed,
            "Canonical Chara Karaka ordering (AK, AmK, BK, MK, PiK, PK, GK, DK), Arudha/Upapada projections, dual-lordship tie-breakers, and longevity taxonomy reference.",
        ),
        SutraCitation::new(
            "SJC / Visti Larsen & Sri Vidya Parampara",
            "Ashta-Dik / Narada Purana Ashtadala Padma; SJVC Acchadana Drishti; Mantra Shastra",
            ProvenanceStatus::ParamparaOral,
            "8-graha Visti karaka variant & shallow DK, Dig/Kala Chakra wheels, AK<->DK synastry, 5th-lord axis, Personal Akshaya Tritiya, and Shreem practice-only reference.",
        ),
    ]
}

fn build_profile(input: &LineageSubjectInput) -> VedicApiResult<LineageProfile> {
    input.chart.validate()?;
    let lagna = LagnaSummary {
        longitude: input.chart.lagna,
        sign: input.chart.lagna_sign(),
    };
    let karakas_default_7 = karakas_seven_graha(&input.chart.positions, input.chart_gender)?;
    let karakas_variant_visti8 =
        karakas_eight_graha_visti(&input.chart.positions, input.chart_gender)?;
    let gandanta = calculate_gandanta(&input.chart.positions, Some(input.chart.lagna))?;
    let arudhas_parashara_jaimini = arudhas_parashara_jaimini(&input.chart)?;
    let specialization_niche = specialization_and_niche(&input.chart)?;
    let personal_akshaya_tritiya =
        personal_akshaya_tritiya(&input.chart, input.active_periods.as_ref())?;

    Ok(LineageProfile {
        id: input.id.clone(),
        lagna,
        karakas_default_7,
        karakas_variant_visti8,
        gandanta,
        arudhas_parashara_jaimini,
        specialization_niche,
        personal_akshaya_tritiya,
        longevity_selector: LongevitySelectorSpec::default(),
    })
}

/// Derive the complete `noesis.vedic-lineage.v1` composite bundle for two distinct subjects.
pub fn derive_lineage_bundle(
    subject_a: &LineageSubjectInput,
    subject_b: &LineageSubjectInput,
) -> VedicApiResult<VedicLineageBundle> {
    if subject_a.id.trim().is_empty() || subject_b.id.trim().is_empty() {
        return Err(VedicApiError::InvalidInput {
            field: "subject.id".to_string(),
            message: "Subject IDs must be non-empty".to_string(),
        });
    }
    if subject_a.id == subject_b.id {
        return Err(VedicApiError::InvalidInput {
            field: "subject.id".to_string(),
            message: format!("Duplicate subject ID: '{}'", subject_a.id),
        });
    }

    let profile_a = build_profile(subject_a)?;
    let profile_b = build_profile(subject_b)?;

    let default_7_graha = kala_chakra_synastry(
        &subject_a.id,
        &subject_a.chart,
        &subject_b.id,
        &subject_b.chart,
        KarakaScheme::SevenGraha,
    )?;
    let variant_8_graha_visti = kala_chakra_synastry(
        &subject_a.id,
        &subject_a.chart,
        &subject_b.id,
        &subject_b.chart,
        KarakaScheme::EightGrahaVisti,
    )?;

    let cross_chart_arudhas = cross_chart_arudha_locks(
        &subject_a.id,
        &subject_a.chart,
        &subject_b.id,
        &subject_b.chart,
    )?;

    let citations = canonical_lineage_citations();

    Ok(VedicLineageBundle {
        schema: LINEAGE_SCHEMA_VERSION.to_string(),
        source: "local-computation".to_string(),
        default_karaka_scheme: KarakaScheme::SevenGraha,
        dig_vs_kala_chakra: dig_vs_kala_overlay(),
        profiles: [profile_a, profile_b],
        kala_chakra_synastry: LineageSynastryBundle {
            default_7_graha,
            variant_8_graha_visti,
        },
        cross_chart_arudhas,
        longevity_selector: LongevitySelectorSpec::default(),
        policy: LineagePolicy::default(),
        citations,
    })
}
