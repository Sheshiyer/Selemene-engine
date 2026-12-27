//! Chara Karakas calculator (`7-graha` default + `8-graha-visti` variant).
//!
//! Preserves `together-vedic.v1` 7-graha default (Sun–Saturn, nodes excluded) while providing
//! the labelled 8-graha Visti/SJVC variant (Sun–Saturn + Rahu reversed as `30.0 - deg_in_sign`,
//! Ketu excluded, direct planets always measured forward even when retrograde).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::birth_chart::types::{Planet, ZodiacSign};
use crate::error::VedicApiResult;

use super::types::{
    normalize_longitude, sign_of, ChartGender, GrahaPositions, ProvenanceStatus, SutraCitation,
};

/// Degree-tie threshold below which Chara Karaka ranking is marked unresolved.
pub const KARAKA_DEGREE_TIE_EPSILON: f64 = 1e-9;

/// Shallow Darakaraka threshold in degrees.
pub const SHALLOW_DK_THRESHOLD_DEG: f64 = 2.0;

/// Chara Karaka calculation scheme.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KarakaScheme {
    /// Classical 7-graha scheme (Sun–Saturn, nodes excluded). Default preserving `together-vedic.v1`.
    #[default]
    #[serde(rename = "7-graha")]
    SevenGraha,
    /// SJC / Visti Larsen 8-graha scheme (Sun–Saturn + Rahu reversed `30 - deg`, Ketu excluded).
    #[serde(rename = "8-graha-visti")]
    EightGrahaVisti,
}

/// Chara Karaka role label in canonical Jaimini Upadesa Sutras 1.1.11-18 order (`PiK` is 5th).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum KarakaRole {
    #[serde(rename = "AK")]
    Ak,
    #[serde(rename = "AmK")]
    Amk,
    #[serde(rename = "BK")]
    Bk,
    #[serde(rename = "MK")]
    Mk,
    #[serde(rename = "PiK")]
    Pik,
    #[serde(rename = "PK")]
    Pk,
    #[serde(rename = "GK")]
    Gk,
    #[serde(rename = "DK")]
    Dk,
}

impl KarakaRole {
    /// Canonical Jaimini abbreviation (`"AK"`, `"AmK"`, ..., `"DK"`).
    pub fn as_str(&self) -> &'static str {
        match self {
            KarakaRole::Ak => "AK",
            KarakaRole::Amk => "AmK",
            KarakaRole::Bk => "BK",
            KarakaRole::Mk => "MK",
            KarakaRole::Pk => "PK",
            KarakaRole::Gk => "GK",
            KarakaRole::Pik => "PiK",
            KarakaRole::Dk => "DK",
        }
    }

    /// Role ordering for the 7-graha scheme.
    pub const ROLES_7: [KarakaRole; 7] = [
        KarakaRole::Ak,
        KarakaRole::Amk,
        KarakaRole::Bk,
        KarakaRole::Mk,
        KarakaRole::Pk,
        KarakaRole::Gk,
        KarakaRole::Dk,
    ];

    /// Role ordering for the 8-graha scheme (canonical JUS 1.1.11-18 / BPHS Ch. 32: PiK is 5th).
    pub const ROLES_8: [KarakaRole; 8] = [
        KarakaRole::Ak,
        KarakaRole::Amk,
        KarakaRole::Bk,
        KarakaRole::Mk,
        KarakaRole::Pik,
        KarakaRole::Pk,
        KarakaRole::Gk,
        KarakaRole::Dk,
    ];
}

/// Resolution status of Chara Karaka ranking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KarakaStatus {
    /// All graha ages are strictly distinct (`>= 1e-9` separation) and roles are assigned.
    Available,
    /// Two or more grahas share an age within `1e-9` degrees; roles are not assigned.
    UnresolvedDegreeTie,
}

/// Single ranked graha in Chara Karaka evaluation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KarakaEntry {
    pub body: Planet,
    /// Degree within sign (`0.0..30.0`).
    pub degree: f64,
    /// Effective karaka age (`30.0 - degree` for Rahu in 8-graha, `degree` otherwise).
    pub age: f64,
    pub sign: ZodiacSign,
    /// `true` only for Rahu under `EightGrahaVisti`.
    pub reversed: bool,
}

/// Diagnostic flag indicating whether the Darakaraka (DK) sits at `<= 2.0°` effective age.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShallowDkFlag {
    pub flagged: bool,
    pub threshold_deg: f64,
    pub dk_body: Planet,
    pub dk_age_deg: f64,
}

/// Structured SJC female-chart interpretive guardrail attached when `ChartGender::Female`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FemaleChartGuidance {
    pub apply_male_wife_wording: bool,
    pub natural_spouse_karaka: Planet,
    pub romantic_suitor_reference: String,
    pub family_spouse_reference: String,
    pub mars_note: String,
    pub eighth_house_note: String,
    pub dk_note: String,
    pub ul_note: String,
}

impl Default for FemaleChartGuidance {
    fn default() -> Self {
        Self {
            apply_male_wife_wording: false,
            natural_spouse_karaka: Planet::Jupiter,
            romantic_suitor_reference:
                "7th from Venus (lovers/romantic arrival for all charts)".to_string(),
            family_spouse_reference:
                "7th from Jupiter (spouse/family foundation in female charts)".to_string(),
            mars_note: "Mars governs drive/passion/transition in SJC female-chart notes"
                .to_string(),
            eighth_house_note:
                "8th house (Mangalya) is weighted alongside 2nd from UL for marital continuity"
                    .to_string(),
            dk_note: "Chara DK is a gender-neutral partner soul (Atma) / grounding indicator"
                .to_string(),
            ul_note:
                "Upapada Lagna (UL/A12) is the formal marital contract; 2nd from UL governs sustenance"
                    .to_string(),
        }
    }
}

/// Output of Chara Karaka calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KarakasReport {
    pub scheme: KarakaScheme,
    pub status: KarakaStatus,
    /// Assigned karaka roles keyed by canonical role name (`"AK"`, `"AmK"`, ..., `"DK"`).
    /// Empty when `status == KarakaStatus::UnresolvedDegreeTie`.
    pub roles: BTreeMap<String, KarakaEntry>,
    /// All participating grahas sorted descending by effective `age`.
    pub ranked: Vec<KarakaEntry>,
    pub shallow_dk: Option<ShallowDkFlag>,
    pub gender_chart: ChartGender,
    pub gender_caveat: Option<FemaleChartGuidance>,
    pub citations: Vec<SutraCitation>,
}

impl KarakasReport {
    /// Look up the graha assigned to a given `KarakaRole`.
    pub fn role(&self, role: KarakaRole) -> Option<&KarakaEntry> {
        self.roles.get(role.as_str())
    }
}

/// Calculate Chara Karakas under the requested `KarakaScheme` and `ChartGender`.
pub fn calculate_karakas(
    positions: &GrahaPositions,
    scheme: KarakaScheme,
    chart_gender: ChartGender,
) -> VedicApiResult<KarakasReport> {
    let bodies: Vec<Planet> = match scheme {
        KarakaScheme::SevenGraha => Planet::classical().to_vec(),
        KarakaScheme::EightGrahaVisti => {
            let mut v = Planet::classical().to_vec();
            v.push(Planet::Rahu);
            v
        }
    };
    positions.validate_bodies(&bodies)?;

    let mut ranked: Vec<KarakaEntry> = bodies
        .into_iter()
        .map(|body| {
            let lon = positions.get(body).expect("validated body exists");
            let n = normalize_longitude(lon);
            let degree = n % 30.0;
            let reversed = scheme == KarakaScheme::EightGrahaVisti && body == Planet::Rahu;
            let age = if reversed { 30.0 - degree } else { degree };
            KarakaEntry {
                body,
                degree,
                age,
                sign: sign_of(n),
                reversed,
            }
        })
        .collect();

    ranked.sort_by(|a, b| b.age.total_cmp(&a.age));

    let has_tie = ranked
        .windows(2)
        .any(|w| (w[0].age - w[1].age).abs() < KARAKA_DEGREE_TIE_EPSILON);

    let gender_caveat = match chart_gender {
        ChartGender::Female => Some(FemaleChartGuidance::default()),
        ChartGender::Unspecified | ChartGender::Male => None,
    };

    let citations = karaka_citations(scheme, chart_gender);

    if has_tie {
        return Ok(KarakasReport {
            scheme,
            status: KarakaStatus::UnresolvedDegreeTie,
            roles: BTreeMap::new(),
            ranked,
            shallow_dk: None,
            gender_chart: chart_gender,
            gender_caveat,
            citations,
        });
    }

    let role_list: &[KarakaRole] = match scheme {
        KarakaScheme::SevenGraha => &KarakaRole::ROLES_7,
        KarakaScheme::EightGrahaVisti => &KarakaRole::ROLES_8,
    };

    let mut roles = BTreeMap::new();
    for (&role, entry) in role_list.iter().zip(ranked.iter()) {
        roles.insert(role.as_str().to_string(), entry.clone());
    }

    let shallow_dk = roles.get(KarakaRole::Dk.as_str()).map(|dk| ShallowDkFlag {
        flagged: dk.age <= SHALLOW_DK_THRESHOLD_DEG,
        threshold_deg: SHALLOW_DK_THRESHOLD_DEG,
        dk_body: dk.body,
        dk_age_deg: dk.age,
    });

    Ok(KarakasReport {
        scheme,
        status: KarakaStatus::Available,
        roles,
        ranked,
        shallow_dk,
        gender_chart: chart_gender,
        gender_caveat,
        citations,
    })
}

/// Convenience wrapper for the default 7-graha Chara Karaka scheme.
pub fn karakas_seven_graha(
    positions: &GrahaPositions,
    chart_gender: ChartGender,
) -> VedicApiResult<KarakasReport> {
    calculate_karakas(positions, KarakaScheme::SevenGraha, chart_gender)
}

/// Convenience wrapper for the 8-graha Visti/SJVC Chara Karaka scheme.
pub fn karakas_eight_graha_visti(
    positions: &GrahaPositions,
    chart_gender: ChartGender,
) -> VedicApiResult<KarakasReport> {
    calculate_karakas(positions, KarakaScheme::EightGrahaVisti, chart_gender)
}

fn karaka_citations(scheme: KarakaScheme, chart_gender: ChartGender) -> Vec<SutraCitation> {
    let mut out = vec![SutraCitation::new(
        "Jaimini Upadesa Sutras & BPHS",
        "JUS 1.1.10-18; BPHS 32.1-5",
        ProvenanceStatus::TextuallyConfirmed,
        match scheme {
            KarakaScheme::SevenGraha => {
                "Seven-graha Chara Karaka ranking (Sun-Saturn, nodes excluded); preserves together-vedic.v1 default; degree ties (< 1e-9°) remain unresolved."
            }
            KarakaScheme::EightGrahaVisti => {
                "Eight-graha SJVC/Visti variant includes Rahu (30° - deg) in canonical AK, AmK, BK, MK, PiK, PK, GK, DK order; Ketu excluded; direct planets stay forward even when retrograde."
            }
        },
    )];

    if scheme == KarakaScheme::EightGrahaVisti {
        out.push(SutraCitation::new(
            "Visti Larsen / SJVC Oral Parampara",
            "Visti Larsen / SJVC commentary on JUS 1.1.18",
            ProvenanceStatus::ParamparaOral,
            "Advisory shallow DK flag when DK degree-in-sign <= 2°.",
        ));
    }

    if chart_gender == ChartGender::Female {
        out.push(SutraCitation::new(
            "BPHS (Stri Jataka) & JUS",
            "BPHS Ch. 80 (Stri Jataka); JUS 1.1.18, 1.4.1-3",
            ProvenanceStatus::TextuallyConfirmed,
            "DK/UL math is gender-invariant; suppresses male-wife wording; Jupiter is natural spouse karaka, 7th from Venus shows romantic arrival, 7th from Jupiter shows family spouse, 8th weights marital continuity.",
        ));
    }

    out
}
