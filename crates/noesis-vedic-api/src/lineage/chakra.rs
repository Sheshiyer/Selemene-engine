//! Dig Chakra vs Kala Chakra wheels and AK <-> DK Kala Chakra synastry.

use serde::{Deserialize, Serialize};

use crate::birth_chart::types::{Planet, ZodiacSign};
use crate::error::VedicApiResult;

use super::karakas::{calculate_karakas, KarakaRole, KarakaScheme};
use super::types::{
    classical_lord, sign_of, ChartGender, LineageChart, ProvenanceStatus, SutraCitation,
};

/// Nine canonical chakra positions (8 compass spokes + center).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChakraDirection {
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
    North,
    NorthEast,
    Center,
}

impl ChakraDirection {
    /// All nine directions in canonical clockwise order starting from East, ending with Center.
    pub const ALL: [ChakraDirection; 9] = [
        ChakraDirection::East,
        ChakraDirection::SouthEast,
        ChakraDirection::South,
        ChakraDirection::SouthWest,
        ChakraDirection::West,
        ChakraDirection::NorthWest,
        ChakraDirection::North,
        ChakraDirection::NorthEast,
        ChakraDirection::Center,
    ];
}

/// Confirmed Dig Chakra graha for a given direction.
pub fn dig_chakra_graha(direction: ChakraDirection) -> Planet {
    match direction {
        ChakraDirection::East => Planet::Sun,
        ChakraDirection::SouthEast => Planet::Venus,
        ChakraDirection::South => Planet::Mars,
        ChakraDirection::SouthWest => Planet::Rahu,
        ChakraDirection::West => Planet::Saturn,
        ChakraDirection::NorthWest => Planet::Moon,
        ChakraDirection::North => Planet::Mercury,
        ChakraDirection::NorthEast => Planet::Jupiter,
        ChakraDirection::Center => Planet::Ketu,
    }
}

/// Confirmed Kala Chakra graha for a given direction.
pub fn kala_chakra_graha(direction: ChakraDirection) -> Planet {
    match direction {
        ChakraDirection::East => Planet::Sun,
        ChakraDirection::SouthEast => Planet::Mars,
        ChakraDirection::South => Planet::Jupiter,
        ChakraDirection::SouthWest => Planet::Mercury,
        ChakraDirection::West => Planet::Venus,
        ChakraDirection::NorthWest => Planet::Saturn,
        ChakraDirection::North => Planet::Moon,
        ChakraDirection::NorthEast => Planet::Rahu,
        ChakraDirection::Center => Planet::Ketu,
    }
}

/// Confirmed Kala Chakra opposite-spoke pair (`Sun<->Venus`, `Mars<->Saturn`,
/// `Jupiter<->Moon`, `Mercury<->Rahu`; Center `Ketu` returns `None`).
pub fn kala_chakra_opposite(planet: Planet) -> Option<Planet> {
    match planet {
        Planet::Sun => Some(Planet::Venus),
        Planet::Venus => Some(Planet::Sun),
        Planet::Mars => Some(Planet::Saturn),
        Planet::Saturn => Some(Planet::Mars),
        Planet::Jupiter => Some(Planet::Moon),
        Planet::Moon => Some(Planet::Jupiter),
        Planet::Mercury => Some(Planet::Rahu),
        Planet::Rahu => Some(Planet::Mercury),
        Planet::Ketu | Planet::Ascendant => None,
    }
}

/// Single directional comparison between Dig Chakra and Kala Chakra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DigKalaEntry {
    pub direction: ChakraDirection,
    pub dig_graha: Planet,
    pub kala_graha: Planet,
    pub kala_opposite: Option<Planet>,
}

/// Full 9-position Dig Chakra vs Kala Chakra overlay with provenance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DigKalaOverlay {
    pub entries: Vec<DigKalaEntry>,
    pub citations: Vec<SutraCitation>,
}

/// Build the Dig Chakra vs Kala Chakra entry for a single direction.
pub fn dig_vs_kala_entry(direction: ChakraDirection) -> DigKalaEntry {
    let dig_graha = dig_chakra_graha(direction);
    let kala_graha = kala_chakra_graha(direction);
    DigKalaEntry {
        direction,
        dig_graha,
        kala_graha,
        kala_opposite: kala_chakra_opposite(kala_graha),
    }
}

/// Build the full 8-spoke + center Dig Chakra vs Kala Chakra overlay.
pub fn dig_vs_kala_overlay() -> DigKalaOverlay {
    let entries = ChakraDirection::ALL
        .iter()
        .copied()
        .map(dig_vs_kala_entry)
        .collect();
    let citations = vec![SutraCitation::new(
        "Ashta-Dik Astro-Vastu & SJVC Kala Chakra (Ashtadala Padma)",
        "Classical 8-dir Ashta-Dik (distinct from BPHS 3.35 4-dir Digbala); Narada Purana / Sanjay Rath Ashtadala Padma",
        ProvenanceStatus::ParamparaOral,
        "Confirmed 8-spoke + center Dig/Kala mappings and 4 Kala Chakra opposite pairs (Sun<->Venus, Mars<->Saturn, Jupiter<->Moon, Mercury<->Rahu; Center Ketu).",
    )];
    DigKalaOverlay { entries, citations }
}

/// Graha anchor summary for an AK or DK participating in Kala Chakra synastry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChakraGrahaAnchor {
    pub body: Planet,
    pub sign: ZodiacSign,
    pub dispositor: Planet,
}

/// Sign-lord (dispositor) Kala Chakra opposition linkage between AK and DK.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignLordLinkage {
    pub ak_dispositor_opposite_dk: bool,
    pub dk_dispositor_opposite_ak: bool,
    pub matched_pair: Option<(Planet, Planet)>,
    /// All matched dispositor opposition pairs so dual matches are never dropped.
    pub matched_pairs: Vec<(String, String)>,
}

/// Conjunction modifiers co-present in the AK's sign.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConjunctionModifiers {
    /// All grahas (including center-axis Ketu) co-occupying AK's sign.
    pub bodies_with_ak: Vec<Planet>,
    /// Eight wheel grahas (Sun-Saturn + Rahu, excluding center-axis Ketu) co-occupying AK's sign.
    pub wheel_bodies_with_ak: Vec<Planet>,
    /// Subset of `wheel_bodies_with_ak` opposite DK on the Kala Chakra.
    pub opposite_to_dk: Vec<Planet>,
}

/// Availability status for a directional AK -> DK link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KalaChakraLinkStatus {
    Available,
    Unavailable,
}

/// One directional AK -> DK Kala Chakra link from `from_subject` to `to_subject`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KalaChakraLink {
    pub from_subject: String,
    pub to_subject: String,
    pub status: KalaChakraLinkStatus,
    pub ak: Option<ChakraGrahaAnchor>,
    pub dk: Option<ChakraGrahaAnchor>,
    pub same_planet: bool,
    pub direct_opposite: bool,
    pub sign_lord_linkage: Option<SignLordLinkage>,
    pub conjunction_modifiers: Option<ConjunctionModifiers>,
    pub anchored: bool,
    pub link_type_ranking: String,
}

/// Mutual symmetry classification across both directions of Kala Chakra synastry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SynastryAsymmetry {
    MutualAnchored,
    OneSided,
    Unlinked,
    /// One or both subjects had an unresolved karaka degree tie; synastry cannot be classified.
    Unavailable,
}

/// Complete bidirectional AK <-> DK Kala Chakra synastry report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KalaChakraSynastry {
    pub scheme: KarakaScheme,
    pub pairs_source: String,
    pub links: [KalaChakraLink; 2],
    pub asymmetry: SynastryAsymmetry,
    pub citations: Vec<SutraCitation>,
}

fn evaluate_directional_link(
    from_id: &str,
    from_chart: &LineageChart,
    from_ak: Option<(&Planet, ZodiacSign)>,
    to_id: &str,
    to_dk: Option<(&Planet, ZodiacSign)>,
) -> KalaChakraLink {
    let (Some((&ak_body, ak_sign)), Some((&dk_body, dk_sign))) = (from_ak, to_dk) else {
        return KalaChakraLink {
            from_subject: from_id.to_string(),
            to_subject: to_id.to_string(),
            status: KalaChakraLinkStatus::Unavailable,
            ak: None,
            dk: None,
            same_planet: false,
            direct_opposite: false,
            sign_lord_linkage: None,
            conjunction_modifiers: None,
            anchored: false,
            link_type_ranking: "tentative-unranked-in-source".to_string(),
        };
    };

    let ak_dispositor = classical_lord(ak_sign);
    let dk_dispositor = classical_lord(dk_sign);
    let same_planet = ak_body == dk_body;
    let direct_opposite = kala_chakra_opposite(ak_body) == Some(dk_body);
    let ak_dispositor_opposite_dk = kala_chakra_opposite(ak_dispositor) == Some(dk_body);
    let dk_dispositor_opposite_ak = kala_chakra_opposite(dk_dispositor) == Some(ak_body);

    let matched_pair = if ak_dispositor_opposite_dk {
        Some((ak_dispositor, dk_body))
    } else if dk_dispositor_opposite_ak {
        Some((dk_dispositor, ak_body))
    } else {
        None
    };

    let mut matched_pairs = Vec::new();
    if ak_dispositor_opposite_dk {
        matched_pairs.push((ak_dispositor.to_string(), dk_body.to_string()));
    }
    if dk_dispositor_opposite_ak {
        matched_pairs.push((dk_dispositor.to_string(), ak_body.to_string()));
    }

    let bodies_with_ak: Vec<Planet> = Planet::all_grahas()
        .into_iter()
        .filter(|&b| {
            b != ak_body
                && from_chart
                    .positions
                    .get(b)
                    .is_some_and(|lon| sign_of(lon) == ak_sign)
        })
        .collect();

    // Wheel modifiers exclude Ketu (center axis with no opposite spoke).
    let wheel_bodies_with_ak: Vec<Planet> = bodies_with_ak
        .iter()
        .copied()
        .filter(|&b| b != Planet::Ketu)
        .collect();

    let opposite_to_dk: Vec<Planet> = wheel_bodies_with_ak
        .iter()
        .copied()
        .filter(|&b| kala_chakra_opposite(b) == Some(dk_body))
        .collect();

    let anchored = same_planet
        || direct_opposite
        || ak_dispositor_opposite_dk
        || dk_dispositor_opposite_ak
        || !opposite_to_dk.is_empty();

    KalaChakraLink {
        from_subject: from_id.to_string(),
        to_subject: to_id.to_string(),
        status: KalaChakraLinkStatus::Available,
        ak: Some(ChakraGrahaAnchor {
            body: ak_body,
            sign: ak_sign,
            dispositor: ak_dispositor,
        }),
        dk: Some(ChakraGrahaAnchor {
            body: dk_body,
            sign: dk_sign,
            dispositor: dk_dispositor,
        }),
        same_planet,
        direct_opposite,
        sign_lord_linkage: Some(SignLordLinkage {
            ak_dispositor_opposite_dk,
            dk_dispositor_opposite_ak,
            matched_pair,
            matched_pairs,
        }),
        conjunction_modifiers: Some(ConjunctionModifiers {
            bodies_with_ak,
            wheel_bodies_with_ak,
            opposite_to_dk,
        }),
        anchored,
        link_type_ranking: "tentative-unranked-in-source".to_string(),
    }
}

/// Evaluate bidirectional Kala Chakra AK <-> DK synastry between two subjects.
pub fn kala_chakra_synastry(
    subject_a_id: &str,
    chart_a: &LineageChart,
    subject_b_id: &str,
    chart_b: &LineageChart,
    scheme: KarakaScheme,
) -> VedicApiResult<KalaChakraSynastry> {
    chart_a.validate()?;
    chart_b.validate()?;

    let ka = calculate_karakas(&chart_a.positions, scheme, ChartGender::Unspecified)?;
    let kb = calculate_karakas(&chart_b.positions, scheme, ChartGender::Unspecified)?;

    let ak_a = ka.role(KarakaRole::Ak).map(|e| (&e.body, e.sign));
    let dk_a = ka.role(KarakaRole::Dk).map(|e| (&e.body, e.sign));
    let ak_b = kb.role(KarakaRole::Ak).map(|e| (&e.body, e.sign));
    let dk_b = kb.role(KarakaRole::Dk).map(|e| (&e.body, e.sign));

    let a_to_b = evaluate_directional_link(subject_a_id, chart_a, ak_a, subject_b_id, dk_b);
    let b_to_a = evaluate_directional_link(subject_b_id, chart_b, ak_b, subject_a_id, dk_a);

    let unavailable = a_to_b.status != KalaChakraLinkStatus::Available
        || b_to_a.status != KalaChakraLinkStatus::Available;
    let asymmetry = if unavailable {
        SynastryAsymmetry::Unavailable
    } else {
        match (a_to_b.anchored, b_to_a.anchored) {
            (true, true) => SynastryAsymmetry::MutualAnchored,
            (true, false) | (false, true) => SynastryAsymmetry::OneSided,
            (false, false) => SynastryAsymmetry::Unlinked,
        }
    };

    let citations = vec![
        SutraCitation::new(
            "Ashta-Dik Astro-Vastu & SJVC Kala Chakra (Ashtadala Padma)",
            "Classical 8-dir Ashta-Dik (distinct from BPHS 3.35 4-dir Digbala); Narada Purana / Sanjay Rath Ashtadala Padma",
            ProvenanceStatus::ParamparaOral,
            "Evaluates same-planet, direct Kala Chakra opposite, sign-lord opposite, and wheel-graha AK-conjunction opposite links across the 4 confirmed pairs (Center Ketu excluded from wheel).",
        ),
        SutraCitation::new(
            "noesis.vedic-lineage.v1",
            "Link type relative strength ranking",
            ProvenanceStatus::OpenUnconfirmed,
            "Relative ranking among same-planet, direct-opposite, sign-lord, and conjunction links is marked tentative-unranked-in-source.",
        ),
    ];

    Ok(KalaChakraSynastry {
        scheme,
        pairs_source: "confirmed-sjc-kala-chakra-4-pairs".to_string(),
        links: [a_to_b, b_to_a],
        asymmetry,
        citations,
    })
}
