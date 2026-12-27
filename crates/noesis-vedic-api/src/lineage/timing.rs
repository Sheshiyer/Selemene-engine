//! Personal Akshaya Tritiya timing calculator (lord of 3rd sign from natal Jupiter).

use serde::{Deserialize, Serialize};

use crate::birth_chart::types::{Planet, ZodiacSign};
use crate::error::VedicApiResult;

use super::types::{
    classical_lord, sign_from_index, sign_index, sign_of, LineageChart, ProvenanceStatus,
    SutraCitation,
};

/// Active Vimshottari (or equivalent) dasha lords at an evaluation moment.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivePeriods {
    /// Active Mahadasha lord.
    pub md: Option<Planet>,
    /// Active Antardasha lord.
    pub ad: Option<Planet>,
    /// Active Pratyantardasha lord.
    pub pd: Option<Planet>,
}

/// Personal Akshaya Tritiya report derived from the 3rd sign from natal Jupiter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonalAkshayaTritiya {
    pub jupiter_sign: ZodiacSign,
    pub third_from_jupiter_sign: ZodiacSign,
    pub lord: Planet,
    pub active_md_or_ad: bool,
    pub active_pd: bool,
    pub pratyantardasha_scope: String,
    pub citations: Vec<SutraCitation>,
}

/// Compute the Personal Akshaya Tritiya lord (ruler of the 3rd sign from natal Jupiter)
/// and evaluate whether it is active in the provided MD/AD/PD periods.
pub fn personal_akshaya_tritiya(
    chart: &LineageChart,
    active_periods: Option<&ActivePeriods>,
) -> VedicApiResult<PersonalAkshayaTritiya> {
    chart.validate()?;

    let jupiter_sign = sign_of(chart.positions.jupiter);
    let third_from_jupiter_sign = sign_from_index((sign_index(jupiter_sign) + 2) % 12);
    let lord = classical_lord(third_from_jupiter_sign);

    let active_md_or_ad =
        active_periods.is_some_and(|p| p.md == Some(lord) || p.ad == Some(lord));
    let active_pd = active_periods.is_some_and(|p| p.pd == Some(lord));

    let citations = vec![
        SutraCitation::new(
            "Visti Larsen / SJVC Oral Parampara",
            "SJVC Acchadana Drishti (3rd from natal Jupiter)",
            ProvenanceStatus::ParamparaOral,
            "Lord of the 3rd sign from natal Jupiter acts as the Personal Akshaya Tritiya timing indicator in Mahadasha/Antardasha.",
        ),
        SutraCitation::new(
            "noesis.vedic-lineage.v1",
            "Pratyantardasha activation scope",
            ProvenanceStatus::OpenUnconfirmed,
            "Whether standalone Pratyantardasha (PD) qualifies remains open-unconfirmed pending lineage confirmation.",
        ),
    ];

    Ok(PersonalAkshayaTritiya {
        jupiter_sign,
        third_from_jupiter_sign,
        lord,
        active_md_or_ad,
        active_pd,
        pratyantardasha_scope: "open-unconfirmed".to_string(),
        citations,
    })
}
