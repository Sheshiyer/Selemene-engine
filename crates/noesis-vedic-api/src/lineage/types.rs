//! Core types, provenance citations, and chart helpers for `noesis.vedic-lineage.v1`.

use serde::{Deserialize, Serialize};

use crate::birth_chart::types::{Planet, ZodiacSign};
use crate::chart::{BirthChart, ZodiacSign as ChartZodiacSign};
use crate::error::{VedicApiError, VedicApiResult};

/// Provenance confidence level for classical and parampara rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProvenanceStatus {
    /// Confirmed directly in primary classical texts (e.g., BPHS, Jaimini Upadesa Sutras).
    TextuallyConfirmed,
    /// Documented in oral/parampara lineage teachings (e.g., SJC / Visti Larsen).
    ParamparaOral,
    /// Explicitly open / unconfirmed pending primary source or tie-breaker verification.
    OpenUnconfirmed,
}

/// First-class classical or parampara citation attached to every calculator output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SutraCitation {
    /// Source text or lineage tradition (e.g., `"BPHS"`, `"Jaimini Upadesa Sutras"`).
    pub text: String,
    /// Chapter/sutra or reference locator (e.g., `"29.1-4"`, `"1.1.11-18"`).
    pub reference: String,
    /// Confirmation status of this rule.
    pub status: ProvenanceStatus,
    /// Concise provenance note describing what is confirmed or open.
    pub note: String,
}

impl SutraCitation {
    /// Construct a new provenance citation.
    pub fn new(
        text: impl Into<String>,
        reference: impl Into<String>,
        status: ProvenanceStatus,
        note: impl Into<String>,
    ) -> Self {
        Self {
            text: text.into(),
            reference: reference.into(),
            status,
            note: note.into(),
        }
    }
}

/// Chart gender context for optional SJC female-chart wording guardrails.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChartGender {
    #[default]
    Unspecified,
    Male,
    Female,
}

/// Sidereal longitudes (`[0.0, 360.0)`) for the nine Vedic grahas.
///
/// Contains only derived sidereal longitudes—never raw birth dates, times, or coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GrahaPositions {
    #[serde(alias = "Sun")]
    pub sun: f64,
    #[serde(alias = "Moon")]
    pub moon: f64,
    #[serde(alias = "Mars")]
    pub mars: f64,
    #[serde(alias = "Mercury")]
    pub mercury: f64,
    #[serde(alias = "Jupiter")]
    pub jupiter: f64,
    #[serde(alias = "Venus")]
    pub venus: f64,
    #[serde(alias = "Saturn")]
    pub saturn: f64,
    #[serde(alias = "Rahu")]
    pub rahu: f64,
    #[serde(alias = "Ketu")]
    pub ketu: f64,
}

impl GrahaPositions {
    /// Look up the sidereal longitude for a graha.
    pub fn get(&self, planet: Planet) -> Option<f64> {
        match planet {
            Planet::Sun => Some(self.sun),
            Planet::Moon => Some(self.moon),
            Planet::Mars => Some(self.mars),
            Planet::Mercury => Some(self.mercury),
            Planet::Jupiter => Some(self.jupiter),
            Planet::Venus => Some(self.venus),
            Planet::Saturn => Some(self.saturn),
            Planet::Rahu => Some(self.rahu),
            Planet::Ketu => Some(self.ketu),
            Planet::Ascendant => None,
        }
    }

    /// Validate that all requested grahas have finite longitudes in `[0.0, 360.0)`.
    pub fn validate_bodies(&self, bodies: &[Planet]) -> VedicApiResult<()> {
        for &body in bodies {
            let lon = self.get(body).ok_or_else(|| VedicApiError::InvalidInput {
                field: body.to_string(),
                message: format!("Missing natal longitude for {}", body),
            })?;
            validate_natal_longitude(body.to_string(), lon)?;
        }
        Ok(())
    }

    /// Validate all nine grahas have finite longitudes in `[0.0, 360.0)`.
    pub fn validate_all(&self) -> VedicApiResult<()> {
        self.validate_bodies(&Planet::all_grahas())
    }
}

/// Minimal sidereal chart input for lineage calculations (zero raw birth data).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LineageChart {
    /// Sidereal Lagna (Ascendant) longitude in `[0.0, 360.0)`.
    pub lagna: f64,
    /// Sidereal longitudes of all nine grahas in `[0.0, 360.0)`.
    pub positions: GrahaPositions,
}

impl LineageChart {
    /// Construct and validate a `LineageChart`.
    pub fn new(lagna: f64, positions: GrahaPositions) -> VedicApiResult<Self> {
        let chart = Self { lagna, positions };
        chart.validate()?;
        Ok(chart)
    }

    /// Validate Lagna and all nine graha longitudes are finite and in `[0.0, 360.0)`.
    pub fn validate(&self) -> VedicApiResult<()> {
        validate_natal_longitude("Lagna", self.lagna)?;
        self.positions.validate_all()
    }

    /// Extract derived sidereal longitudes from an existing crate `BirthChart`,
    /// discarding all `NativeInfo` birth date/time/location fields.
    pub fn from_birth_chart(chart: &BirthChart) -> VedicApiResult<Self> {
        let lagna = normalize_longitude(
            (chart.ascendant.sign.index() as f64) * 30.0 + chart.ascendant.degree,
        );
        let lookup = |name: &str| -> VedicApiResult<f64> {
            let planet = chart
                .get_planet(name)
                .ok_or_else(|| VedicApiError::InvalidInput {
                    field: name.to_string(),
                    message: format!("BirthChart missing planet '{}'", name),
                })?;
            Ok(normalize_longitude(planet.longitude))
        };

        let positions = GrahaPositions {
            sun: lookup("Sun")?,
            moon: lookup("Moon")?,
            mars: lookup("Mars")?,
            mercury: lookup("Mercury")?,
            jupiter: lookup("Jupiter")?,
            venus: lookup("Venus")?,
            saturn: lookup("Saturn")?,
            rahu: lookup("Rahu")?,
            ketu: lookup("Ketu")?,
        };
        Self::new(lagna, positions)
    }

    /// Lagna sign (0..11 mapped to `ZodiacSign`).
    pub fn lagna_sign(&self) -> ZodiacSign {
        sign_of(self.lagna)
    }
}

/// Validate a natal sidereal longitude is finite and strictly within `[0.0, 360.0)`.
pub fn validate_natal_longitude(field: impl Into<String>, longitude: f64) -> VedicApiResult<()> {
    if !longitude.is_finite() || !(0.0..360.0).contains(&longitude) {
        return Err(VedicApiError::InvalidInput {
            field: field.into(),
            message: format!(
                "Invalid natal longitude: {} (expected finite value in [0, 360))",
                longitude
            ),
        });
    }
    Ok(())
}

/// Normalize any finite longitude into `[0.0, 360.0)`.
///
/// Guards against IEEE-754 negative tiny values where `rem_euclid(360.0)` can round to `360.0`.
pub fn normalize_longitude(longitude: f64) -> f64 {
    let r = longitude.rem_euclid(360.0);
    if r >= 360.0 {
        0.0
    } else {
        r
    }
}

/// Convert a 0-based sign index (`0 = Aries .. 11 = Pisces`, wraps mod 12) to `ZodiacSign`.
pub fn sign_from_index(idx: u8) -> ZodiacSign {
    ZodiacSign::from_number((idx % 12) + 1).unwrap_or(ZodiacSign::Aries)
}

/// Get the 0-based sign index (`0 = Aries .. 11 = Pisces`) for a `ZodiacSign`.
pub fn sign_index(sign: ZodiacSign) -> u8 {
    sign.number().saturating_sub(1)
}

/// Determine the `ZodiacSign` for any finite longitude.
pub fn sign_of(longitude: f64) -> ZodiacSign {
    let n = normalize_longitude(longitude);
    let idx = ((n / 30.0).floor() as u8).min(11);
    sign_from_index(idx)
}

/// Whole-sign house number (`1..=12`) of `target_sign` counted from `lagna_sign`.
pub fn whole_sign_house(target_sign: ZodiacSign, lagna_sign: ZodiacSign) -> u8 {
    ((sign_index(target_sign) + 12 - sign_index(lagna_sign)) % 12) + 1
}

/// Classical seven-planet lord of a `ZodiacSign`.
pub fn classical_lord(sign: ZodiacSign) -> Planet {
    sign.ruler()
}

/// Convert from `crate::chart::ZodiacSign` to `crate::birth_chart::types::ZodiacSign`.
pub fn from_chart_sign(sign: ChartZodiacSign) -> ZodiacSign {
    sign_from_index(sign.index() as u8)
}

/// Convert from `crate::birth_chart::types::ZodiacSign` to `crate::chart::ZodiacSign`.
pub fn to_chart_sign(sign: ZodiacSign) -> ChartZodiacSign {
    ChartZodiacSign::from_index(sign_index(sign) as usize)
}
