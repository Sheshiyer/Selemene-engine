//! Gandanta (3°20′ water-to-fire junctions) and Shreem practice-guidance reference.

use serde::{Deserialize, Serialize};

use crate::birth_chart::types::{Planet, ZodiacSign};
use crate::error::VedicApiResult;

use super::types::{
    normalize_longitude, sign_of, validate_natal_longitude, GrahaPositions, ProvenanceStatus,
    SutraCitation,
};

/// Classical Gandanta junction width: 1 Nakshatra pada = 3°20′ = 10/3 degrees.
pub const GANDANTA_JUNCTION_WIDTH_DEG: f64 = 10.0 / 3.0;

/// Near-boundary flag threshold outside the Gandanta band (degrees).
pub const GANDANTA_NEAR_BOUNDARY_DEG: f64 = 0.5;

/// Float64 boundary tolerance for exact rational `10.0 / 3.0` (3°20′) Gandanta edges.
pub const GANDANTA_BOUNDARY_EPSILON: f64 = 1e-12;

/// Side of a water-to-fire Gandanta junction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GandantaEdge {
    /// Last 3°20′ of Cancer, Scorpio, or Pisces (`>= 26°40′`).
    WaterEnd,
    /// First 3°20′ of Aries, Leo, or Sagittarius (`<= 3°20′`).
    FireStart,
}

/// Evaluation of a single chart point (graha or Ascendant/Lagna) for Gandanta placement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GandantaPoint {
    pub body: Planet,
    pub sign: ZodiacSign,
    pub degree: f64,
    pub in_gandanta: bool,
    pub edge: Option<GandantaEdge>,
    pub near_boundary: bool,
    pub distance_to_band_deg: Option<f64>,
    pub diagnostic_flag: Option<String>,
}

/// Symbolic phonetic breakdown of Shreem explicitly scoped as practice guidance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShreemComponents {
    #[serde(rename = "Sha")]
    pub sha: String,
    #[serde(rename = "Ra")]
    pub ra: String,
    #[serde(rename = "Ee")]
    pub ee: String,
}

/// Shreem practice guidance reference — explicitly NOT a deterministic calculation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShreemReference {
    pub kind: String,
    pub components: ShreemComponents,
}

impl Default for ShreemReference {
    fn default() -> Self {
        Self {
            kind: "practice-guidance-not-calculation".to_string(),
            components: ShreemComponents {
                sha: "awakens desire/willingness".to_string(),
                ra: "ignites personal drive/pursuit".to_string(),
                ee: "sustains enduring effort".to_string(),
            },
        }
    }
}

/// Complete Gandanta evaluation across all nine grahas (and optional Lagna).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GandantaReport {
    pub junction_width_deg: f64,
    pub points: Vec<GandantaPoint>,
    pub flagged: Vec<GandantaPoint>,
    pub near_boundary: Vec<GandantaPoint>,
    pub shreem_reference: ShreemReference,
    pub citations: Vec<SutraCitation>,
}

/// Evaluate a single body and sidereal longitude for Gandanta placement.
pub fn gandanta_point(body: Planet, longitude: f64) -> VedicApiResult<GandantaPoint> {
    if !longitude.is_finite() {
        return Err(crate::error::VedicApiError::InvalidInput {
            field: body.to_string(),
            message: format!("Invalid longitude for {}: {}", body, longitude),
        });
    }
    let n = normalize_longitude(longitude);
    let sign = sign_of(n);
    let degree = n % 30.0;
    let band = GANDANTA_JUNCTION_WIDTH_DEG;

    let is_water_sign = matches!(
        sign,
        ZodiacSign::Cancer | ZodiacSign::Scorpio | ZodiacSign::Pisces
    );
    let is_fire_sign = matches!(
        sign,
        ZodiacSign::Aries | ZodiacSign::Leo | ZodiacSign::Sagittarius
    );

    let is_water_end = is_water_sign && degree >= (30.0 - band) - GANDANTA_BOUNDARY_EPSILON;
    let is_fire_start = is_fire_sign && degree <= band + GANDANTA_BOUNDARY_EPSILON;
    let in_gandanta = is_water_end || is_fire_start;

    let distance_to_band_deg = if is_water_sign {
        Some((30.0 - band - degree).max(0.0))
    } else if is_fire_sign {
        Some((degree - band).max(0.0))
    } else {
        None
    };

    let edge = if is_water_end {
        Some(GandantaEdge::WaterEnd)
    } else if is_fire_start {
        Some(GandantaEdge::FireStart)
    } else {
        None
    };

    let near_boundary = !in_gandanta
        && distance_to_band_deg
            .is_some_and(|d| d <= GANDANTA_NEAR_BOUNDARY_DEG + GANDANTA_BOUNDARY_EPSILON);

    let diagnostic_flag = if in_gandanta {
        Some("truth-testing-knot".to_string())
    } else {
        None
    };

    Ok(GandantaPoint {
        body,
        sign,
        degree,
        in_gandanta,
        edge,
        near_boundary,
        distance_to_band_deg,
        diagnostic_flag,
    })
}

/// Evaluate Gandanta across all nine grahas and optional Lagna longitude.
pub fn calculate_gandanta(
    positions: &GrahaPositions,
    lagna: Option<f64>,
) -> VedicApiResult<GandantaReport> {
    positions.validate_all()?;
    if let Some(lag) = lagna {
        validate_natal_longitude("Lagna", lag)?;
    }

    let mut points = Vec::with_capacity(if lagna.is_some() { 10 } else { 9 });
    if let Some(lag) = lagna {
        points.push(gandanta_point(Planet::Ascendant, lag)?);
    }
    for body in Planet::all_grahas() {
        let lon = positions.get(body).expect("validated graha exists");
        points.push(gandanta_point(body, lon)?);
    }

    let flagged = points.iter().filter(|p| p.in_gandanta).cloned().collect();
    let near_boundary = points.iter().filter(|p| p.near_boundary).cloned().collect();

    let citations = vec![
        SutraCitation::new(
            "BPHS & Muhurta Chintamani",
            "BPHS Ch. 92/94; Muhurta Chintamani Ch. 2",
            ProvenanceStatus::TextuallyConfirmed,
            "3°20′ (one Nakshatra pada) water-to-fire Gandanta junctions at Ashlesha-Magha (Cancer/Leo), Jyeshtha-Mula (Scorpio/Sagittarius), and Revati-Ashwini (Pisces/Aries).",
        ),
        SutraCitation::new(
            "Mantra Shastra / Sri Vidya",
            "Mantra Shastra / Sri Vidya",
            ProvenanceStatus::ParamparaOral,
            "Shreem (Sha + Ra + Ee + Bindu) attached strictly as practice guidance (not calculation); truth-testing-knot is an advisory diagnostic flag.",
        ),
    ];

    Ok(GandantaReport {
        junction_width_deg: GANDANTA_JUNCTION_WIDTH_DEG,
        points,
        flagged,
        near_boundary,
        shreem_reference: ShreemReference::default(),
        citations,
    })
}
