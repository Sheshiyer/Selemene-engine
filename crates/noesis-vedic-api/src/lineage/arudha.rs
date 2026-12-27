//! Parashara -> Jaimini Arudha Pada calculator (`AL`, `A4`, `A7`, `UL`) and cross-chart locks.
//!
//! Always returns the Parashara house/lord/natural-karaka foundation BEFORE the Jaimini Arudha
//! pada projection (with BPHS 29.4 1st->10th and 7th->4th exceptions). Dual lordship for
//! Scorpio (`Mars/Ketu`) and Aquarius (`Saturn/Rahu`) is explicitly noted as unapplied pending
//! primary own-sign and tie-breaker confirmation.

use serde::{Deserialize, Serialize};

use crate::birth_chart::types::{Planet, ZodiacSign};
use crate::error::VedicApiResult;

use super::types::{
    classical_lord, sign_from_index, sign_index, sign_of, whole_sign_house, GrahaPositions,
    LineageChart, ProvenanceStatus, SutraCitation,
};

/// Canonical Arudha labels computed in `noesis.vedic-lineage.v1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArudhaLabel {
    #[serde(rename = "AL")]
    Al,
    #[serde(rename = "A4")]
    A4,
    #[serde(rename = "A7")]
    A7,
    #[serde(rename = "UL")]
    Ul,
}

impl ArudhaLabel {
    pub fn as_str(&self) -> &'static str {
        match self {
            ArudhaLabel::Al => "AL",
            ArudhaLabel::A4 => "A4",
            ArudhaLabel::A7 => "A7",
            ArudhaLabel::Ul => "UL",
        }
    }

    pub fn house_number(&self) -> u8 {
        match self {
            ArudhaLabel::Al => 1,
            ArudhaLabel::A4 => 4,
            ArudhaLabel::A7 => 7,
            ArudhaLabel::Ul => 12,
        }
    }

    pub fn natural_karaka(&self) -> Planet {
        match self {
            ArudhaLabel::Al => Planet::Sun,
            ArudhaLabel::A4 => Planet::Moon,
            ArudhaLabel::A7 => Planet::Venus,
            ArudhaLabel::Ul => Planet::Saturn,
        }
    }
}

/// Classical BPHS 29.4 Arudha exception applied when raw pada falls in the 1st or 7th from source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ArudhaException {
    /// Raw Arudha landed in the source sign itself -> shifted to 10th from source.
    SameToTenth,
    /// Raw Arudha landed in the 7th from source -> shifted to 4th from source.
    SeventhToFourth,
}

/// Parashara foundation layer (always emitted before the Jaimini Arudha projection).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParasharaFoundation {
    pub house: u8,
    pub sign: ZodiacSign,
    pub lord: Planet,
    pub co_lord: Option<Planet>,
    pub lord_sign: ZodiacSign,
    pub lord_house: u8,
    pub natural_karaka: Planet,
}

/// Jaimini Arudha Pada projection result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JaiminiArudha {
    pub sign: ZodiacSign,
    pub house: u8,
    pub source_sign: ZodiacSign,
    pub lord: Planet,
    pub lord_sign: ZodiacSign,
    pub raw_sign: ZodiacSign,
    pub exception: Option<ArudhaException>,
}

/// Explicit dual-lordship guardrail for Scorpio (`Mars/Ketu`) and Aquarius (`Saturn/Rahu`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DualLordshipNote {
    pub co_lords: [Planet; 2],
    pub dual_lordship_applied: bool,
    pub status: String,
    pub policy_options: Vec<String>,
}

/// Single Parashara -> Jaimini Arudha entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArudhaEntry {
    pub label: ArudhaLabel,
    pub order: String,
    pub parashara: ParasharaFoundation,
    pub jaimini: JaiminiArudha,
    pub dual_lordship_note: Option<DualLordshipNote>,
}

/// Complete Parashara -> Jaimini Arudha report (`AL`, `A4`, `A7`, `UL`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParasharaJaiminiArudhas {
    #[serde(rename = "AL")]
    pub al: ArudhaEntry,
    #[serde(rename = "A4")]
    pub a4: ArudhaEntry,
    #[serde(rename = "A7")]
    pub a7: ArudhaEntry,
    #[serde(rename = "UL")]
    pub ul: ArudhaEntry,
    pub citations: Vec<SutraCitation>,
}

impl ParasharaJaiminiArudhas {
    /// Iterate over the four canonical Arudha entries in `[AL, A4, A7, UL]` order.
    pub fn entries(&self) -> [&ArudhaEntry; 4] {
        [&self.al, &self.a4, &self.a7, &self.ul]
    }
}

/// Cross-chart placement of one subject's Arudha in the partner's whole-sign houses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrossChartArudhaLock {
    pub id: String,
    pub from_subject: String,
    pub to_subject: String,
    pub arudha: ArudhaLabel,
    pub sign: ZodiacSign,
    pub in_partner_house: u8,
    pub citations: Vec<SutraCitation>,
}

/// Compute a single Jaimini Arudha Pada from `source_sign` using classical 7-planet sign lords
/// and BPHS 29.4 exceptions (1st -> 10th, 7th -> 4th).
pub fn calculate_arudha(
    source_sign: ZodiacSign,
    lagna_sign: ZodiacSign,
    positions: &GrahaPositions,
) -> VedicApiResult<JaiminiArudha> {
    positions.validate_bodies(&Planet::classical())?;
    let lord = classical_lord(source_sign);
    let lord_lon = positions.get(lord).expect("classical lord exists");
    let lord_sign = sign_of(lord_lon);

    let src_idx = sign_index(source_sign);
    let lord_idx = sign_index(lord_sign);
    let distance = (lord_idx + 12 - src_idx) % 12;
    let raw_idx = (lord_idx + distance) % 12;
    let offset = (raw_idx + 12 - src_idx) % 12;

    let (final_idx, exception) = match offset {
        0 => ((src_idx + 9) % 12, Some(ArudhaException::SameToTenth)),
        6 => ((src_idx + 3) % 12, Some(ArudhaException::SeventhToFourth)),
        _ => (raw_idx, None),
    };

    let sign = sign_from_index(final_idx);
    Ok(JaiminiArudha {
        sign,
        house: whole_sign_house(sign, lagna_sign),
        source_sign,
        lord,
        lord_sign,
        raw_sign: sign_from_index(raw_idx),
        exception,
    })
}

fn build_arudha_entry(chart: &LineageChart, label: ArudhaLabel) -> VedicApiResult<ArudhaEntry> {
    let lagna_sign = chart.lagna_sign();
    let lag_idx = sign_index(lagna_sign);
    let house_num = label.house_number();
    let source_sign = sign_from_index((lag_idx + house_num - 1) % 12);
    let lord = classical_lord(source_sign);
    let lord_sign = sign_of(chart.positions.get(lord).expect("classical lord exists"));
    let co_lord = match source_sign {
        ZodiacSign::Scorpio => Some(Planet::Ketu),
        ZodiacSign::Aquarius => Some(Planet::Rahu),
        _ => None,
    };

    let parashara = ParasharaFoundation {
        house: house_num,
        sign: source_sign,
        lord,
        co_lord,
        lord_sign,
        lord_house: whole_sign_house(lord_sign, lagna_sign),
        natural_karaka: label.natural_karaka(),
    };

    let jaimini = calculate_arudha(source_sign, lagna_sign, &chart.positions)?;

    let dual_lordship_note = co_lord.map(|co| DualLordshipNote {
        co_lords: [lord, co],
        dual_lordship_applied: false,
        status: "open-pending-own-sign-and-tiebreaker-pin".to_string(),
        policy_options: vec![
            "SjvcDiscardInSign".to_string(),
            "OwnSignStronger".to_string(),
            "SingleClassicalLord".to_string(),
        ],
    });

    Ok(ArudhaEntry {
        label,
        order: "parashara-then-jaimini".to_string(),
        parashara,
        jaimini,
        dual_lordship_note,
    })
}

/// Compute `AL`, `A4`, `A7`, and `UL` with Parashara foundation preceding Jaimini Arudha projection.
pub fn arudhas_parashara_jaimini(chart: &LineageChart) -> VedicApiResult<ParasharaJaiminiArudhas> {
    chart.validate()?;
    let al = build_arudha_entry(chart, ArudhaLabel::Al)?;
    let a4 = build_arudha_entry(chart, ArudhaLabel::A4)?;
    let a7 = build_arudha_entry(chart, ArudhaLabel::A7)?;
    let ul = build_arudha_entry(chart, ArudhaLabel::Ul)?;

    let citations = vec![
        SutraCitation::new(
            "BPHS & Jaimini Upadesa Sutras",
            "BPHS 29.1-5, 30.1-6; JUS 1.1.29-31, 1.4.1-3",
            ProvenanceStatus::TextuallyConfirmed,
            "Arudha Pada calculation with classical 7-planet lords, 1st->10th / 7th->4th exceptions, and Upapada (UL = A12) evaluated after Parashara foundation.",
        ),
        SutraCitation::new(
            "BPHS & Jaimini Upadesa Sutras",
            "BPHS 46.157; JUS 2.3.5-14",
            ProvenanceStatus::OpenUnconfirmed,
            "Only Scorpio (Mars/Ketu) and Aquarius (Saturn/Rahu) are dual-ruled; Step-0 own-sign policy split (SjvcDiscardInSign vs OwnSignStronger per JUS 2.3.8) remains open and dual lordship is NOT applied.",
        ),
    ];

    Ok(ParasharaJaiminiArudhas {
        al,
        a4,
        a7,
        ul,
        citations,
    })
}

/// Compute cross-chart whole-sign house placements for each partner's `AL`, `A4`, `A7`, and `UL`.
pub fn cross_chart_arudha_locks(
    subject_a_id: &str,
    chart_a: &LineageChart,
    subject_b_id: &str,
    chart_b: &LineageChart,
) -> VedicApiResult<Vec<CrossChartArudhaLock>> {
    let arudhas_a = arudhas_parashara_jaimini(chart_a)?;
    let arudhas_b = arudhas_parashara_jaimini(chart_b)?;
    let lagna_a = chart_a.lagna_sign();
    let lagna_b = chart_b.lagna_sign();

    let lock_citation = vec![SutraCitation::new(
        "BPHS & Jaimini Upadesa Sutras",
        "BPHS 29.1-5, 30.1-6; JUS 1.1.29-31, 1.4.1-3",
        ProvenanceStatus::ParamparaOral,
        "Maps each subject's Arudha signs (AL, A4, A7, UL) into the partner's whole-sign houses from D1 Lagna.",
    )];

    let mut locks = Vec::with_capacity(8);
    for entry in arudhas_a.entries() {
        locks.push(CrossChartArudhaLock {
            id: format!(
                "arudha-lock:{}:{}:{}",
                subject_a_id,
                entry.label.as_str(),
                subject_b_id
            ),
            from_subject: subject_a_id.to_string(),
            to_subject: subject_b_id.to_string(),
            arudha: entry.label,
            sign: entry.jaimini.sign,
            in_partner_house: whole_sign_house(entry.jaimini.sign, lagna_b),
            citations: lock_citation.clone(),
        });
    }
    for entry in arudhas_b.entries() {
        locks.push(CrossChartArudhaLock {
            id: format!(
                "arudha-lock:{}:{}:{}",
                subject_b_id,
                entry.label.as_str(),
                subject_a_id
            ),
            from_subject: subject_b_id.to_string(),
            to_subject: subject_a_id.to_string(),
            arudha: entry.label,
            sign: entry.jaimini.sign,
            in_partner_house: whole_sign_house(entry.jaimini.sign, lagna_a),
            citations: lock_citation.clone(),
        });
    }

    Ok(locks)
}
