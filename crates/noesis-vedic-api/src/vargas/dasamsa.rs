//! Dasamsa (D10) chart implementation
//!
//! FAPI-058: Implement D10 (Dasamsa) for career analysis

use crate::birth_chart::types::ZodiacSign;

/// Epsilon for snapping IEEE-754 floating-point drift back to exact 3° D10 boundaries.
const DASAMSA_BOUNDARY_EPSILON: f64 = 1e-12;

/// Calculate Dasamsa sign from longitude.
///
/// Classical BPHS 6.13-14 rule:
/// - Odd signs (Aries, Gemini, Leo, Libra, Sagittarius, Aquarius): start from same sign.
/// - Even signs (Taurus, Cancer, Virgo, Scorpio, Capricorn, Pisces): start from 9th from sign.
/// - Computes total division across `0..120` with `1e-12` snapping so upper sign boundaries
///   (e.g. `59.9999999999999°`) snap cleanly into the next sign's first division.
/// - Non-finite inputs (`NaN`, `±inf`) safely fall back to `ZodiacSign::Aries`.
pub fn calculate_dasamsa_sign(longitude: f64) -> ZodiacSign {
    if !longitude.is_finite() {
        return ZodiacSign::Aries;
    }
    let rem = longitude.rem_euclid(360.0);
    let normalized = if rem >= 360.0 { 0.0 } else { rem };
    let x_total = normalized / 3.0;
    let nearest_total = x_total.round();
    let snapped = (x_total - nearest_total).abs() < DASAMSA_BOUNDARY_EPSILON;
    let abs_part: u8 = if snapped {
        (nearest_total as i64).rem_euclid(120) as u8
    } else {
        (x_total.floor() as i64).rem_euclid(120) as u8
    };
    let rashi_idx = abs_part / 10;
    let dasamsa_in_sign = abs_part % 10;

    // 0-indexed even rashi_idx == 1-indexed odd sign (Aries=0, Gemini=2, ...).
    let starting_idx = if rashi_idx % 2 == 0 {
        rashi_idx
    } else {
        (rashi_idx + 8) % 12 // 9th from sign
    };

    let final_sign = ((starting_idx + dasamsa_in_sign) % 12) + 1;
    ZodiacSign::from_number(final_sign).unwrap_or(ZodiacSign::Aries)
}

/// Dasamsa analysis for career
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DasamsaCareerAnalysis {
    /// Ascendant in Dasamsa
    pub dasamsa_ascendant: ZodiacSign,
    /// 10th lord position in Dasamsa
    pub tenth_lord_dasamsa: Option<ZodiacSign>,
    /// Sun position in Dasamsa (authority, government)
    pub sun_dasamsa: Option<ZodiacSign>,
    /// Saturn position in Dasamsa (service, discipline)
    pub saturn_dasamsa: Option<ZodiacSign>,
    /// Mercury position in Dasamsa (communication, intellect)
    pub mercury_dasamsa: Option<ZodiacSign>,
    /// Career indicators based on planetary positions
    pub career_indicators: Vec<String>,
    /// Overall career strength
    pub career_strength: CareerStrength,
}

/// Career strength assessment
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CareerStrength {
    Excellent,
    Good,
    Average,
    Challenging,
}

/// Determine career field from Dasamsa
pub fn suggest_career_field(dasamsa_ascendant: ZodiacSign, _tenth_lord_sign: Option<ZodiacSign>) -> Vec<String> {
    let mut fields = vec![];
    
    match dasamsa_ascendant {
        ZodiacSign::Aries | ZodiacSign::Scorpio => {
            fields.push("Defense, Military".to_string());
            fields.push("Sports, Athletics".to_string());
            fields.push("Surgery, Medicine".to_string());
        }
        ZodiacSign::Taurus | ZodiacSign::Libra => {
            fields.push("Finance, Banking".to_string());
            fields.push("Arts, Fashion".to_string());
            fields.push("Luxury goods".to_string());
        }
        ZodiacSign::Gemini | ZodiacSign::Virgo => {
            fields.push("Communication, Media".to_string());
            fields.push("Technology, IT".to_string());
            fields.push("Writing, Journalism".to_string());
        }
        ZodiacSign::Cancer => {
            fields.push("Real Estate, Property".to_string());
            fields.push("Hospitality, Food".to_string());
            fields.push("Nursing, Care services".to_string());
        }
        ZodiacSign::Leo => {
            fields.push("Government, Administration".to_string());
            fields.push("Entertainment, Acting".to_string());
            fields.push("Leadership roles".to_string());
        }
        ZodiacSign::Sagittarius | ZodiacSign::Pisces => {
            fields.push("Education, Teaching".to_string());
            fields.push("Law, Philosophy".to_string());
            fields.push("Spirituality, Counseling".to_string());
        }
        ZodiacSign::Capricorn | ZodiacSign::Aquarius => {
            fields.push("Engineering, Construction".to_string());
            fields.push("Research, Science".to_string());
            fields.push("Social work".to_string());
        }
    }
    
    fields
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dasamsa_calculation() {
        // Taurus (even sign 2) starts from 9th = Capricorn (10); 45° = Taurus 15° (division index 5)
        // (10 - 1 + 5) % 12 + 1 = 3 = Gemini
        assert_eq!(calculate_dasamsa_sign(45.0), ZodiacSign::Gemini);
        // Cancer 29.76° (119.76°): even sign 4 starts from Pisces (12), div 9 -> Sagittarius
        assert_eq!(calculate_dasamsa_sign(119.76), ZodiacSign::Sagittarius);
        // Aries 1.41° (1.41°): odd sign 1 starts from Aries (1), div 0 -> Aries
        assert_eq!(calculate_dasamsa_sign(1.41), ZodiacSign::Aries);
    }

    #[test]
    fn test_dasamsa_all_120_boundaries_and_epsilon_snap() {
        for rashi_idx in 0u8..12 {
            let start = if rashi_idx % 2 == 0 {
                rashi_idx
            } else {
                (rashi_idx + 8) % 12
            };
            for div in 0u8..10 {
                let expected = ZodiacSign::from_number(((start + div) % 12) + 1).unwrap();
                let boundary = (rashi_idx as f64) * 30.0 + (div as f64) * 3.0;
                assert_eq!(calculate_dasamsa_sign(boundary), expected);
                assert_eq!(calculate_dasamsa_sign(boundary + 1.5), expected);
                if div > 0 {
                    assert_eq!(calculate_dasamsa_sign(boundary - 1e-13), expected);
                }
            }
        }
        assert_eq!(calculate_dasamsa_sign(59.9999999999999_f64), ZodiacSign::Gemini);
        assert_eq!(calculate_dasamsa_sign(359.9999999999999_f64), ZodiacSign::Aries);
        assert_eq!(calculate_dasamsa_sign(360.0), ZodiacSign::Aries);
        assert_eq!(calculate_dasamsa_sign(-1e-16), ZodiacSign::Aries);
        assert_eq!(calculate_dasamsa_sign(f64::NAN), ZodiacSign::Aries);
        assert_eq!(calculate_dasamsa_sign(f64::INFINITY), ZodiacSign::Aries);
    }

    #[test]
    fn test_career_suggestions() {
        let fields = suggest_career_field(ZodiacSign::Gemini, None);
        assert!(!fields.is_empty());
        assert!(fields.iter().any(|f| f.contains("Communication")));
    }
}
