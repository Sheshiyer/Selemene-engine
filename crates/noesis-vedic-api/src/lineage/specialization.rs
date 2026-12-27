//! Specialization, 5th-lord axis, D10 Dasamsa, and 12-sign D10 Jupiter niche table.

use serde::{Deserialize, Serialize};

use crate::birth_chart::types::{Planet, ZodiacSign};
use crate::error::{VedicApiError, VedicApiResult};

use super::types::{
    classical_lord, normalize_longitude, sign_from_index, sign_index, sign_of, whole_sign_house,
    LineageChart, ProvenanceStatus, SutraCitation,
};

/// Epsilon for snapping IEEE-754 floating-point drift back to exact 3° D10 boundaries.
pub const DASAMSA_BOUNDARY_EPSILON: f64 = 1e-12;

/// Computed D10 (Dasamsa) position for a sidereal longitude.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DasamsaPosition {
    pub sign: ZodiacSign,
    /// Projected D10 longitude in `[0.0, 360.0)`.
    pub longitude: f64,
    /// 1-indexed Dasamsa division within the D1 sign (`1..=10`).
    pub division: u8,
}

/// Calculate D10 (Dasamsa) sign, projected longitude, and 1..=10 division from a sidereal longitude.
///
/// Classical BPHS 6.13-14 rule:
/// - Odd signs (Aries, Gemini, Leo, Libra, Sagittarius, Aquarius) count from the same sign.
/// - Even signs (Taurus, Cancer, Virgo, Scorpio, Capricorn, Pisces) count from the 9th from that sign.
/// - Computes total division across `0..120` with `1e-12` boundary snapping so upper sign
///   boundaries (e.g., `59.9999999999999°`) snap cleanly into the next sign's division 1.
pub fn dasamsa_sign(longitude: f64) -> VedicApiResult<DasamsaPosition> {
    if !longitude.is_finite() {
        return Err(VedicApiError::InvalidInput {
            field: "longitude".to_string(),
            message: format!("Invalid longitude for Dasamsa: {}", longitude),
        });
    }

    let n = normalize_longitude(longitude);
    let x_total = n / 3.0;
    let nearest_total = x_total.round();
    let snapped = (x_total - nearest_total).abs() < DASAMSA_BOUNDARY_EPSILON;
    let abs_part: u8 = if snapped {
        (nearest_total as i64).rem_euclid(120) as u8
    } else {
        (x_total.floor() as i64).rem_euclid(120) as u8
    };
    let s = abs_part / 10;
    let part = abs_part % 10;

    // 0-indexed even `s` corresponds to 1-indexed odd signs (Aries=0, Gemini=2, ...).
    let start = if s % 2 == 0 { s } else { (s + 8) % 12 };
    let d10_idx = (start + part) % 12;
    let d10_sign = sign_from_index(d10_idx);
    let d10_longitude = if snapped {
        (d10_idx as f64) * 30.0
    } else {
        normalize_longitude((d10_idx as f64) * 30.0 + (n % 3.0) * 10.0)
    };

    Ok(DasamsaPosition {
        sign: d10_sign,
        longitude: d10_longitude,
        division: part + 1,
    })
}

/// 5th-lord placement axis signal for lineage vs original-niche synthesis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FifthLordAxisSignal {
    /// 5th lord placed in 12th house: lineage preservation axis.
    LineagePreservation,
    /// 5th lord placed in 3rd house: original niche synthesis axis.
    OriginalNicheSynthesis,
    /// Any other whole-sign house placement.
    Neutral,
}

/// Evaluated 5th-house lord (or co-lord) with its whole-sign house and axis signal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FifthLordEntry {
    pub body: Planet,
    pub sign: ZodiacSign,
    pub house: u8,
    pub axis_signal: FifthLordAxisSignal,
}

/// Twelve-sign D10 Jupiter niche lookup entry.
///
/// Only Aries, Leo, Scorpio, and Capricorn carry `SourceNoteOnly` descriptions from the
/// documented Visti Larsen source note; all other 8 signs (including Sagittarius) stay
/// explicitly `OpenUnconfirmed { niche: None }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum D10JupiterNiche {
    SourceNoteOnly {
        sign: ZodiacSign,
        niche: String,
    },
    OpenUnconfirmed {
        sign: ZodiacSign,
        niche: Option<String>,
    },
}

impl D10JupiterNiche {
    /// Zodiac sign for this entry.
    pub fn sign(&self) -> ZodiacSign {
        match self {
            D10JupiterNiche::SourceNoteOnly { sign, .. }
            | D10JupiterNiche::OpenUnconfirmed { sign, .. } => *sign,
        }
    }

    /// Optional niche description (`Some` only for the 4 `SourceNoteOnly` signs).
    pub fn niche(&self) -> Option<&str> {
        match self {
            D10JupiterNiche::SourceNoteOnly { niche, .. } => Some(niche.as_str()),
            D10JupiterNiche::OpenUnconfirmed { niche, .. } => niche.as_deref(),
        }
    }

    /// Returns `true` when this sign's D10 Jupiter niche remains open/unconfirmed.
    pub fn is_open_unconfirmed(&self) -> bool {
        matches!(self, D10JupiterNiche::OpenUnconfirmed { .. })
    }
}

/// Look up the D10 Jupiter niche entry for a single sign.
pub fn lookup_d10_jupiter_niche(sign: ZodiacSign) -> D10JupiterNiche {
    match sign {
        ZodiacSign::Aries => D10JupiterNiche::SourceNoteOnly {
            sign,
            niche: "character, personality, strength, individual drive".to_string(),
        },
        ZodiacSign::Leo => D10JupiterNiche::SourceNoteOnly {
            sign,
            niche: "authority, power, status, leadership".to_string(),
        },
        ZodiacSign::Scorpio => D10JupiterNiche::SourceNoteOnly {
            sign,
            niche: "longevity, crisis, occult/hidden mechanics".to_string(),
        },
        ZodiacSign::Capricorn => D10JupiterNiche::SourceNoteOnly {
            sign,
            niche: "labor, effort, debts, retirement, project completion, Muhurta".to_string(),
        },
        other => D10JupiterNiche::OpenUnconfirmed {
            sign: other,
            niche: None,
        },
    }
}

/// Complete 12-sign D10 Jupiter niche table ordered Aries through Pisces.
pub fn d10_jupiter_niche_table() -> [D10JupiterNiche; 12] {
    [
        lookup_d10_jupiter_niche(ZodiacSign::Aries),
        lookup_d10_jupiter_niche(ZodiacSign::Taurus),
        lookup_d10_jupiter_niche(ZodiacSign::Gemini),
        lookup_d10_jupiter_niche(ZodiacSign::Cancer),
        lookup_d10_jupiter_niche(ZodiacSign::Leo),
        lookup_d10_jupiter_niche(ZodiacSign::Virgo),
        lookup_d10_jupiter_niche(ZodiacSign::Libra),
        lookup_d10_jupiter_niche(ZodiacSign::Scorpio),
        lookup_d10_jupiter_niche(ZodiacSign::Sagittarius),
        lookup_d10_jupiter_niche(ZodiacSign::Capricorn),
        lookup_d10_jupiter_niche(ZodiacSign::Aquarius),
        lookup_d10_jupiter_niche(ZodiacSign::Pisces),
    ]
}

/// D10 Jupiter placement paired with its 12-sign niche lookup entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct D10JupiterReport {
    pub sign: ZodiacSign,
    pub longitude: f64,
    pub division: u8,
    pub lookup: D10JupiterNiche,
}

/// Combined 5th-lord specialization axis and D10 Jupiter niche report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpecializationReport {
    pub fifth_house_sign: ZodiacSign,
    pub fifth_lords: Vec<FifthLordEntry>,
    pub d10_jupiter: D10JupiterReport,
    pub citations: Vec<SutraCitation>,
}

/// Evaluate the 5th-lord specialization axis and D10 Jupiter niche for a chart.
pub fn specialization_and_niche(chart: &LineageChart) -> VedicApiResult<SpecializationReport> {
    chart.validate()?;
    let lagna_sign = chart.lagna_sign();
    let lag_idx = sign_index(lagna_sign);
    let fifth_house_sign = sign_from_index((lag_idx + 4) % 12);

    let primary_lord = classical_lord(fifth_house_sign);
    // BPHS 46.157: dual lordship applies strictly to Scorpio (Mars/Ketu) and Aquarius (Saturn/Rahu).
    // Pisces is ruled solely by Jupiter.
    let co_lord = match fifth_house_sign {
        ZodiacSign::Scorpio => Some(Planet::Ketu),
        ZodiacSign::Aquarius => Some(Planet::Rahu),
        _ => None,
    };

    let mut lord_bodies = vec![primary_lord];
    if let Some(co) = co_lord {
        lord_bodies.push(co);
    }

    let fifth_lords = lord_bodies
        .into_iter()
        .map(|body| {
            let s = sign_of(chart.positions.get(body).expect("validated graha exists"));
            let h = whole_sign_house(s, lagna_sign);
            let axis_signal = match h {
                12 => FifthLordAxisSignal::LineagePreservation,
                3 => FifthLordAxisSignal::OriginalNicheSynthesis,
                _ => FifthLordAxisSignal::Neutral,
            };
            FifthLordEntry {
                body,
                sign: s,
                house: h,
                axis_signal,
            }
        })
        .collect();

    let d10 = dasamsa_sign(chart.positions.jupiter)?;
    let lookup = lookup_d10_jupiter_niche(d10.sign);

    let d10_niche_status = if lookup.is_open_unconfirmed() {
        ProvenanceStatus::OpenUnconfirmed
    } else {
        ProvenanceStatus::ParamparaOral
    };

    let citations = vec![
        SutraCitation::new(
            "BPHS (Shodashavarga)",
            "BPHS 6.13-14",
            ProvenanceStatus::TextuallyConfirmed,
            "Dasamsa (D10): 3° divisions starting from same sign for odd signs and 9th from sign for even signs.",
        ),
        SutraCitation::new(
            "BPHS & SJC / Visti Larsen Parampara",
            "BPHS 46.157; 5th-lord H12/H3 specialization axis",
            ProvenanceStatus::ParamparaOral,
            "5th lord in H12 indicates lineage preservation; H3 indicates original niche synthesis; per BPHS 46.157 only Scorpio (Mars/Ketu) and Aquarius (Saturn/Rahu) carry dual lordship (Pisces is Jupiter-only).",
        ),
        SutraCitation::new(
            "SJC / Visti Larsen Source Note",
            "12-sign D10 Jupiter niche table",
            d10_niche_status,
            "Only 4 signs (Aries, Leo, Scorpio, Capricorn) carry SourceNoteOnly descriptions; remaining 8 signs (including Sagittarius) stay OpenUnconfirmed.",
        ),
    ];

    Ok(SpecializationReport {
        fifth_house_sign,
        fifth_lords,
        d10_jupiter: D10JupiterReport {
            sign: d10.sign,
            longitude: d10.longitude,
            division: d10.division,
            lookup,
        },
        citations,
    })
}
