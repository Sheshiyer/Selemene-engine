//! ConsciousnessEngine implementation for Transit Analysis
//!
//! Calculates natal and transit planetary positions using Swiss Ephemeris,
//! detects aspects, Sade Sati status, and generates witness prompts.

use async_trait::async_trait;
use chrono::{NaiveDate, TimeZone, Utc};
use engine_human_design::EphemerisCalculator;
use noesis_core::{
    BirthData, BirthTime, CalculationMetadata, ConsciousnessEngine, EngineError, EngineInput,
    EngineOutput, ValidationResult,
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::time::Instant;

use crate::aspects::{calculate_aspects, significant_aspects};
use crate::ephemeris::calculate_all_positions;
use crate::models::{AspectNature, PeriodQuality, TransitAnalysisResult, TransitPlanet};
use crate::sade_sati::detect_sade_sati;
use crate::witness::generate_witness_prompt;

/// Transit analysis consciousness engine
///
/// Calculates current planetary transits relative to natal positions
/// and generates consciousness-level tiered witness prompts.
pub struct TransitsEngine {
    engine_id: String,
    engine_name: String,
    calculator: EphemerisCalculator,
}

impl TransitsEngine {
    pub fn new() -> Self {
        Self {
            engine_id: "transits".to_string(),
            engine_name: "Planetary Transits".to_string(),
            calculator: EphemerisCalculator::new(""),
        }
    }

    /// Parse BirthData into a DateTime<Utc>
    fn parse_birth_datetime(birth_data: &BirthData) -> Result<chrono::DateTime<Utc>, EngineError> {
        let date = NaiveDate::parse_from_str(&birth_data.date, "%Y-%m-%d")
            .map_err(|e| EngineError::ValidationError(format!("Invalid date: {}", e)))?;

        let time = BirthTime::resolve(birth_data.time.as_deref())?.time;

        let timezone: chrono_tz::Tz = birth_data.timezone.parse().map_err(|e| {
            EngineError::ValidationError(format!(
                "Invalid timezone '{}': {}",
                birth_data.timezone, e
            ))
        })?;

        let naive_dt = date.and_time(time);
        let local_dt = timezone
            .from_local_datetime(&naive_dt)
            .single()
            .ok_or_else(|| {
                EngineError::ValidationError("Ambiguous local birth time".to_string())
            })?;

        Ok(local_dt.with_timezone(&Utc))
    }

    /// Perform transit analysis
    fn analyze(&self, input: &EngineInput) -> Result<TransitAnalysisResult, EngineError> {
        // Calculate natal positions (requires birth_data)
        let birth_data = input.birth_data.as_ref().ok_or_else(|| {
            EngineError::ValidationError("Transit analysis requires birth_data".to_string())
        })?;
        let birth_dt = Self::parse_birth_datetime(birth_data)?;

        let natal_positions = calculate_all_positions(&self.calculator, &birth_dt)?;

        // Calculate current transit positions
        let transit_time = input.current_time;
        let transit_positions = calculate_all_positions(&self.calculator, &transit_time)?;

        // Calculate aspects between transits and natal
        let all_aspects = calculate_aspects(&transit_positions, &natal_positions);
        let aspects = significant_aspects(&all_aspects);

        // Detect Sade Sati
        let sade_sati = detect_sade_sati(&transit_positions, &natal_positions);

        // Detect retrograde planets
        let retrograde_planets: Vec<TransitPlanet> = transit_positions
            .iter()
            .filter(|p| p.is_retrograde)
            .map(|p| p.planet)
            .collect();

        // Assess period quality
        let period_quality = assess_period_quality(&aspects, &sade_sati, &retrograde_planets);

        Ok(TransitAnalysisResult {
            natal_positions,
            transit_positions,
            aspects,
            sade_sati,
            period_quality,
            retrograde_planets,
        })
    }

    /// Serialize analysis result to JSON
    fn serialize_result(analysis: &TransitAnalysisResult) -> serde_json::Value {
        let natal: Vec<_> = analysis
            .natal_positions
            .iter()
            .map(|p| {
                json!({
                    "planet": p.planet,
                    "longitude": (p.longitude * 1000.0).round() / 1000.0,
                    "sign": p.sign.name(),
                    "degree_in_sign": (p.degree_in_sign * 100.0).round() / 100.0,
                    "is_retrograde": p.is_retrograde,
                })
            })
            .collect();

        let transits: Vec<_> = analysis
            .transit_positions
            .iter()
            .map(|p| {
                json!({
                    "planet": p.planet,
                    "longitude": (p.longitude * 1000.0).round() / 1000.0,
                    "sign": p.sign.name(),
                    "degree_in_sign": (p.degree_in_sign * 100.0).round() / 100.0,
                    "speed": (p.speed * 10000.0).round() / 10000.0,
                    "is_retrograde": p.is_retrograde,
                })
            })
            .collect();

        let aspects: Vec<_> = analysis
            .aspects
            .iter()
            .map(|a| {
                json!({
                    "transiting_planet": a.transiting_planet.name(),
                    "natal_planet": a.natal_planet.name(),
                    "aspect_type": a.aspect_type.to_string(),
                    "orb": (a.orb * 100.0).round() / 100.0,
                    "is_applying": a.is_applying,
                    "nature": format!("{:?}", a.nature),
                })
            })
            .collect();

        let retrogrades: Vec<_> = analysis
            .retrograde_planets
            .iter()
            .map(|p| p.name())
            .collect();

        json!({
            "natal_positions": natal,
            "transit_positions": transits,
            "aspects": aspects,
            "sade_sati": {
                "is_active": analysis.sade_sati.is_active,
                "phase": analysis.sade_sati.phase.as_ref().map(|p| format!("{}", p)),
                "saturn_sign": analysis.sade_sati.saturn_sign.name(),
                "moon_sign": analysis.sade_sati.moon_sign.name(),
            },
            "period_quality": analysis.period_quality.to_string(),
            "retrograde_planets": retrogrades,
        })
    }
}

impl Default for TransitsEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ConsciousnessEngine for TransitsEngine {
    fn engine_id(&self) -> &str {
        &self.engine_id
    }

    fn engine_name(&self) -> &str {
        &self.engine_name
    }

    fn required_phase(&self) -> u8 {
        0 // Available at all consciousness levels
    }

    async fn calculate(&self, input: EngineInput) -> Result<EngineOutput, EngineError> {
        let start = Instant::now();

        // Synchronous Swiss Ephemeris section: observe Moshier substitution.
        engine_human_design::ephemeris::reset_moshier_observed();
        let analysis = self.analyze(&input)?;
        let fallback_used = engine_human_design::ephemeris::moshier_observed();
        // `analyze` already required birth_data and accepted its time.
        let birth_time =
            BirthTime::resolve(input.birth_data.as_ref().and_then(|b| b.time.as_deref()))?;

        let consciousness_level = input
            .options
            .get("consciousness_level")
            .and_then(|v| v.as_u64())
            .map(|v| v as u8)
            .unwrap_or(1);

        let witness_prompt = generate_witness_prompt(&analysis, consciousness_level);

        if witness_prompt.is_empty() {
            return Err(EngineError::CalculationError(
                "Witness prompt generation failed: empty result".to_string(),
            ));
        }

        let mut result = Self::serialize_result(&analysis);
        birth_time.write_to(&mut result);
        let elapsed = start.elapsed();

        Ok(EngineOutput {
            engine_id: self.engine_id.clone(),
            result,
            witness_prompt,
            consciousness_level,
            metadata: CalculationMetadata {
                calculation_time_ms: elapsed.as_secs_f64() * 1000.0,
                backend: "swiss-ephemeris".to_string(),
                precision_achieved: format!("{:?}", input.precision),
                cached: false,
                timestamp: Utc::now(),
                engine_version: env!("CARGO_PKG_VERSION").to_string(),
                // Swiss Ephemeris substituted Moshier for the .se1 files.
                fallback_used,
                provider_id: None,
            },
        })
    }

    async fn validate(&self, output: &EngineOutput) -> Result<ValidationResult, EngineError> {
        let mut messages = Vec::new();
        let mut valid = true;

        if output.witness_prompt.is_empty() {
            messages.push("Witness prompt is empty".to_string());
            valid = false;
        }

        if output.result.get("natal_positions").is_none() {
            messages.push("Missing natal_positions".to_string());
            valid = false;
        }

        if output.result.get("transit_positions").is_none() {
            messages.push("Missing transit_positions".to_string());
            valid = false;
        }

        if output.result.get("aspects").is_none() {
            messages.push("Missing aspects".to_string());
            valid = false;
        }

        if output.result.get("sade_sati").is_none() {
            messages.push("Missing sade_sati".to_string());
            valid = false;
        }

        if output.result.get("period_quality").is_none() {
            messages.push("Missing period_quality".to_string());
            valid = false;
        }

        // Check natal positions count
        if let Some(natal) = output
            .result
            .get("natal_positions")
            .and_then(|v| v.as_array())
        {
            if natal.len() != 12 {
                messages.push(format!("Expected 12 natal positions, got {}", natal.len()));
                valid = false;
            }
        }

        // Check transit positions count
        if let Some(transits) = output
            .result
            .get("transit_positions")
            .and_then(|v| v.as_array())
        {
            if transits.len() != 12 {
                messages.push(format!(
                    "Expected 12 transit positions, got {}",
                    transits.len()
                ));
                valid = false;
            }
        }

        let confidence = if valid { 1.0 } else { 0.0 };

        Ok(ValidationResult {
            valid,
            confidence,
            messages,
        })
    }

    fn cache_key(&self, input: &EngineInput) -> String {
        // The timezone is part of the key because it decides the birth
        // instant. A missing time is keyed as "-", not "12:00": it computes the
        // same chart as an explicit noon but reports `birth_time_assumed: true`.
        let birth_str = input
            .birth_data
            .as_ref()
            .map(|b| {
                format!(
                    "{}_{}_{}",
                    b.date,
                    b.time.as_deref().unwrap_or("-"),
                    b.timezone
                )
            })
            .unwrap_or_default();

        // Cache with hour granularity for transits
        let transit_hour = input.current_time.format("%Y-%m-%d-%H").to_string();

        let raw = format!("transits:{}:{}", birth_str, transit_hour);
        let hash = format!("{:x}", Sha256::digest(raw.as_bytes()));
        format!("transits:{}", hash)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Assess overall period quality from aspects, Sade Sati, and retrogrades.
fn assess_period_quality(
    aspects: &[crate::models::TransitAspect],
    sade_sati: &crate::models::SadeSatiStatus,
    retrograde_planets: &[TransitPlanet],
) -> PeriodQuality {
    let mut score: i32 = 0;

    // Aspect scoring
    for aspect in aspects {
        match aspect.nature {
            AspectNature::Harmonious => score += 2,
            AspectNature::Challenging => score -= 2,
            AspectNature::Neutral => score += 1,
        }
    }

    // Sade Sati is challenging
    if sade_sati.is_active {
        score -= 3;
    }

    // Many retrogrades signal a reflective/slower period
    let retrograde_count = retrograde_planets.len();
    if retrograde_count >= 4 {
        score -= 2;
    } else if retrograde_count >= 2 {
        score -= 1;
    }

    match score {
        6.. => PeriodQuality::HighlyFavorable,
        3..=5 => PeriodQuality::Favorable,
        -2..=2 => PeriodQuality::Mixed,
        -5..=-3 => PeriodQuality::Challenging,
        _ => PeriodQuality::Difficult,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{SadeSatiStatus, TransitPlanet, ZodiacSign};
    use chrono::TimeZone;
    use noesis_core::{BirthData, EngineInput, Precision};
    use std::collections::HashMap;

    fn canonical_birth_data() -> BirthData {
        BirthData {
            name: None,
            date: "1991-08-13".to_string(),
            time: Some("13:31".to_string()),
            latitude: 12.9340,
            longitude: 77.6214,
            timezone: "Asia/Kolkata".to_string(),
        }
    }

    /// A missing time and an explicit 12:00 compute the same chart but report
    /// `birth_time_assumed` differently, so they must not share a cache entry.
    #[test]
    fn cache_key_separates_missing_time_from_noon() {
        let engine = TransitsEngine::new();
        let current_time = Utc.with_ymd_and_hms(2026, 10, 24, 4, 43, 21).unwrap();
        let input = |time: Option<&str>| EngineInput {
            birth_data: Some(BirthData {
                time: time.map(str::to_string),
                ..canonical_birth_data()
            }),
            current_time,
            location: None,
            precision: Precision::Standard,
            options: HashMap::new(),
        };
        assert_ne!(
            engine.cache_key(&input(None)),
            engine.cache_key(&input(Some("12:00")))
        );
    }

    /// The timezone decides the birth instant, so the same local date and time
    /// in two zones are different natal charts and must not share an entry.
    #[test]
    fn cache_key_depends_on_birth_timezone() {
        let engine = TransitsEngine::new();
        let current_time = Utc.with_ymd_and_hms(2026, 10, 24, 4, 43, 21).unwrap();
        let input = |timezone: &str| EngineInput {
            birth_data: Some(BirthData {
                timezone: timezone.to_string(),
                ..canonical_birth_data()
            }),
            current_time,
            location: None,
            precision: Precision::Standard,
            options: HashMap::new(),
        };
        assert_ne!(
            engine.cache_key(&input("Asia/Kolkata")),
            engine.cache_key(&input("America/New_York"))
        );
        assert_eq!(
            engine.cache_key(&input("Asia/Kolkata")),
            engine.cache_key(&input("Asia/Kolkata"))
        );
    }

    #[tokio::test]
    async fn missing_birth_time_is_reported_as_assumed_local_noon() {
        let engine = TransitsEngine::new();
        let current_time = Utc.with_ymd_and_hms(2026, 10, 24, 4, 43, 21).unwrap();
        let input = |time: Option<&str>| EngineInput {
            birth_data: Some(BirthData {
                time: time.map(str::to_string),
                ..canonical_birth_data()
            }),
            current_time,
            location: None,
            precision: Precision::Standard,
            options: HashMap::new(),
        };

        let untimed = engine.calculate(input(None)).await.unwrap();
        let noon = engine.calculate(input(Some("12:00"))).await.unwrap();

        assert_eq!(
            untimed.result["natal_positions"],
            noon.result["natal_positions"]
        );
        assert_eq!(untimed.result["birth_time_assumed"], json!(true));
        assert_eq!(untimed.result["assumed_birth_time"], json!("12:00"));
        assert_eq!(noon.result["birth_time_assumed"], json!(false));
        assert!(noon.result.get("assumed_birth_time").is_none());
        // Input defaulting is not a calculation fallback.
        assert_eq!(untimed.metadata.fallback_used, noon.metadata.fallback_used);
    }

    fn position_for(
        positions: &[crate::models::PlanetaryPosition],
        planet: TransitPlanet,
    ) -> &crate::models::PlanetaryPosition {
        positions
            .iter()
            .find(|position| position.planet == planet)
            .expect("planet should be present")
    }

    fn reference_chart_b_birth_data() -> BirthData {
        BirthData {
            name: Some("Reference chart B".to_string()),
            date: "1960-11-20".to_string(),
            time: Some("17:15".to_string()),
            latitude: 13.0,
            longitude: 77.5833,
            timezone: "Asia/Kolkata".to_string(),
        }
    }

    fn reference_chart_c_birth_data() -> BirthData {
        BirthData {
            name: Some("Reference chart C".to_string()),
            date: "1965-06-01".to_string(),
            time: Some("00:35".to_string()),
            latitude: 12.9667,
            longitude: 77.5833,
            timezone: "Asia/Kolkata".to_string(),
        }
    }

    fn nakshatra_and_pada(longitude: f64) -> (&'static str, u8) {
        const NAKSHATRA_NAMES: [&str; 27] = [
            "Ashwini",
            "Bharani",
            "Krittika",
            "Rohini",
            "Mrigashira",
            "Ardra",
            "Punarvasu",
            "Pushya",
            "Ashlesha",
            "Magha",
            "Purva Phalguni",
            "Uttara Phalguni",
            "Hasta",
            "Chitra",
            "Swati",
            "Vishakha",
            "Anuradha",
            "Jyeshtha",
            "Mula",
            "Purva Ashadha",
            "Uttara Ashadha",
            "Shravana",
            "Dhanishta",
            "Shatabhisha",
            "Purva Bhadrapada",
            "Uttara Bhadrapada",
            "Revati",
        ];

        let normalized = longitude.rem_euclid(360.0);
        let nakshatra_span = 360.0 / 27.0;
        let pada_span = nakshatra_span / 4.0;
        let nakshatra_index = (normalized / nakshatra_span).floor() as usize;
        let pada = ((normalized % nakshatra_span) / pada_span).floor() as u8 + 1;
        (NAKSHATRA_NAMES[nakshatra_index], pada)
    }

    #[test]
    fn test_engine_creation() {
        let engine = TransitsEngine::new();
        assert_eq!(engine.engine_id(), "transits");
        assert_eq!(engine.engine_name(), "Planetary Transits");
        assert_eq!(engine.required_phase(), 0);
    }

    #[test]
    fn test_period_quality_favorable() {
        let aspects = vec![];
        let sade_sati = SadeSatiStatus {
            is_active: false,
            phase: None,
            saturn_sign: ZodiacSign::Aries,
            moon_sign: ZodiacSign::Aries,
        };
        let retrogrades = vec![];

        let quality = assess_period_quality(&aspects, &sade_sati, &retrogrades);
        assert_eq!(quality, PeriodQuality::Mixed);
    }

    #[test]
    fn test_period_quality_with_sade_sati() {
        let aspects = vec![];
        let sade_sati = SadeSatiStatus {
            is_active: true,
            phase: Some(crate::models::SadeSatiPhase::Peak),
            saturn_sign: ZodiacSign::Aquarius,
            moon_sign: ZodiacSign::Aquarius,
        };
        let retrogrades = vec![TransitPlanet::Mercury, TransitPlanet::Saturn];

        let quality = assess_period_quality(&aspects, &sade_sati, &retrogrades);
        assert!(
            matches!(
                quality,
                PeriodQuality::Challenging | PeriodQuality::Difficult
            ),
            "Sade Sati + retrogrades should be challenging: {:?}",
            quality
        );
    }

    #[test]
    fn test_parse_birth_datetime_respects_birth_timezone() {
        let utc_dt = TransitsEngine::parse_birth_datetime(&canonical_birth_data())
            .expect("timezone-aware birth parsing should succeed");

        assert_eq!(utc_dt, Utc.with_ymd_and_hms(1991, 8, 13, 8, 1, 0).unwrap());
    }

    #[test]
    fn test_birth_and_transit_signs_match_trusted_references() {
        let engine = TransitsEngine::new();
        let input = EngineInput {
            birth_data: Some(canonical_birth_data()),
            current_time: Utc.with_ymd_and_hms(2026, 3, 10, 1, 0, 0).unwrap(),
            location: None,
            precision: Precision::Standard,
            options: HashMap::new(),
        };

        let analysis = engine
            .analyze(&input)
            .expect("transits analysis should succeed");

        let natal_sun = position_for(&analysis.natal_positions, TransitPlanet::Sun);
        let natal_moon = position_for(&analysis.natal_positions, TransitPlanet::Moon);
        let transit_sun = position_for(&analysis.transit_positions, TransitPlanet::Sun);
        let transit_moon = position_for(&analysis.transit_positions, TransitPlanet::Moon);

        assert_eq!(natal_sun.sign, ZodiacSign::Cancer);
        assert_eq!(natal_moon.sign, ZodiacSign::Virgo);
        assert_eq!(transit_sun.sign, ZodiacSign::Aquarius);
        assert_eq!(transit_moon.sign, ZodiacSign::Scorpio);
    }

    #[test]
    fn test_reference_chart_b_natal_positions_match_pdf_reference() {
        let engine = TransitsEngine::new();
        let input = EngineInput {
            birth_data: Some(reference_chart_b_birth_data()),
            current_time: Utc.with_ymd_and_hms(2026, 3, 10, 1, 0, 0).unwrap(),
            location: None,
            precision: Precision::Standard,
            options: HashMap::new(),
        };

        let analysis = engine
            .analyze(&input)
            .expect("transits analysis should succeed");

        let natal_sun = position_for(&analysis.natal_positions, TransitPlanet::Sun);
        let natal_moon = position_for(&analysis.natal_positions, TransitPlanet::Moon);

        assert_eq!(natal_sun.sign, ZodiacSign::Scorpio);
        assert_eq!(natal_moon.sign, ZodiacSign::Scorpio);
        assert_eq!(nakshatra_and_pada(natal_sun.longitude), ("Anuradha", 1));
        assert_eq!(nakshatra_and_pada(natal_moon.longitude), ("Jyeshtha", 3));
    }

    #[test]
    fn test_reference_chart_c_natal_positions_match_pdf_reference() {
        let engine = TransitsEngine::new();
        let input = EngineInput {
            birth_data: Some(reference_chart_c_birth_data()),
            current_time: Utc.with_ymd_and_hms(2026, 3, 10, 1, 0, 0).unwrap(),
            location: None,
            precision: Precision::Standard,
            options: HashMap::new(),
        };

        let analysis = engine
            .analyze(&input)
            .expect("transits analysis should succeed");

        let natal_sun = position_for(&analysis.natal_positions, TransitPlanet::Sun);
        let natal_moon = position_for(&analysis.natal_positions, TransitPlanet::Moon);

        assert_eq!(natal_sun.sign, ZodiacSign::Taurus);
        assert_eq!(natal_moon.sign, ZodiacSign::Taurus);
        assert_eq!(nakshatra_and_pada(natal_sun.longitude), ("Rohini", 3));
        assert_eq!(nakshatra_and_pada(natal_moon.longitude), ("Mrigashira", 2));
    }
}
