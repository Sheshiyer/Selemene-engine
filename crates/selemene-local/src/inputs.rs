//! What each local engine reads from a calculate request.
//!
//! The engines share one input type and do not describe which parts of it
//! they use, so this table was written from each engine's `calculate` code.
//! `tests/local_tool.rs` fails if an engine is added without an entry here.

use serde::Serialize;

/// One `options` key an engine reads.
#[derive(Debug, Clone, Serialize)]
pub struct OptionField {
    pub name: &'static str,
    pub about: &'static str,
}

/// The input fields of one engine.
#[derive(Debug, Clone, Serialize)]
pub struct InputFields {
    /// Fields the engine refuses to run without.
    pub required: Vec<&'static str>,
    /// Fields the engine uses when they are present.
    pub optional: Vec<&'static str>,
    /// Keys read from `options` (or from `parameters` in a v1 body).
    pub options: Vec<OptionField>,
    /// Anything a caller should know before sending a request.
    #[serde(skip_serializing_if = "str::is_empty")]
    pub note: &'static str,
}

/// Shape rules that hold for every engine.
pub const COMMON_NOTE: &str = "Every body is JSON with optional birth_data, current_time, \
location, precision and options. When birth_data is present it must carry date (YYYY-MM-DD), \
latitude, longitude and timezone; name and time (HH:MM) are optional. current_time is RFC 3339 \
in UTC and defaults to now. Unknown top-level fields are refused.";

const IANA: &str =
    "birth_data.timezone as an IANA name such as Europe/Paris (numeric offsets are refused)";
const NOON: &str = "birth_data.time (local noon is assumed without it, and the result says so)";

fn fields(
    required: &[&'static str],
    optional: &[&'static str],
    options: &[(&'static str, &'static str)],
    note: &'static str,
) -> InputFields {
    InputFields {
        required: required.to_vec(),
        optional: optional.to_vec(),
        options: options
            .iter()
            .map(|(name, about)| OptionField { name, about })
            .collect(),
        note,
    }
}

/// Input fields for an engine id. An id without an entry gets an empty one
/// with a note, never a guess.
pub fn for_engine(id: &str) -> InputFields {
    match id {
        "panchanga" => fields(
            &["birth_data.date", "birth_data.timezone"],
            &[NOON, "current_time (the instant used when options.mode is \"daily\")"],
            &[(
                "mode",
                "\"daily\" calculates for current_time and needs no birth_data; anything else calculates for the birth moment",
            )],
            "Timezone may be an IANA name or an offset such as +05:30.",
        ),
        "numerology" => fields(
            &["birth_data.name", "birth_data.date"],
            &[],
            &[
                ("name", "used when birth_data.name is absent"),
                ("birth_date", "YYYY-MM-DD, used when birth_data is absent"),
            ],
            "The name is read exactly as spelled.",
        ),
        "biorhythm" => fields(
            &["birth_data.date"],
            &["current_time (its UTC date is the day calculated)"],
            &[
                ("target_date", "YYYY-MM-DD day to calculate instead of current_time"),
                ("forecast_days", "whole number of days to forecast, default 7"),
                ("partner_birth_date", "YYYY-MM-DD, adds a compatibility block"),
                ("birth_date", "YYYY-MM-DD, used when birth_data is absent"),
            ],
            "",
        ),
        "human-design" => fields(
            &["birth_data.date", "birth_data.time", IANA],
            &[],
            &[],
            "A local time that does not exist or occurs twice on a clock-change day is refused.",
        ),
        "gene-keys" => fields(
            &["birth_data.date", "birth_data.time", IANA],
            &[],
            &[(
                "hd_gates",
                "object with personality_sun, personality_earth, design_sun and design_earth (gates 1-64); replaces birth_data",
            )],
            "Runs Human Design on the same body first. The level changes the suggested frequency in the result.",
        ),
        "vimshottari" => fields(
            &["birth_data.date"],
            &[NOON, "current_time (selects the current period and the upcoming changes)"],
            &[
                ("moon_longitude", "sidereal Moon longitude 0-360, used when birth_data is absent"),
                ("birth_date", "YYYY-MM-DD, with moon_longitude"),
                ("birth_time", "HH:MM, with moon_longitude"),
                ("timezone", "with moon_longitude; same rule as birth_data.timezone"),
            ],
            "This engine understands only UTC, GMT, Asia/Kolkata and offsets such as +05:30 as timezone; any other zone name is read as UTC without an error.",
        ),
        "transits" => fields(
            &["birth_data.date", IANA],
            &[NOON, "current_time (the moment of the transits)"],
            &[],
            "",
        ),
        "nadabrahman" => fields(
            &[],
            &["current_time (its local hour selects the time of day)"],
            &[
                ("timezone", "IANA name, default UTC"),
                ("timezone_offset", "minutes from UTC, used when timezone is absent"),
                ("dosha", "adds matching ragas"),
                ("rasa", "mood; adds matching ragas (alias: mood)"),
                ("chakra", "adds the chakra's frequency"),
            ],
            "birth_data and location are not read.",
        ),
        "vedic-clock" => fields(
            &[],
            &[
                "current_time (the instant calculated)",
                "location (or birth_data coordinates); without coordinates the day periods are not computed",
                "birth_data.timezone (IANA name or offset; UTC without it)",
            ],
            &[
                ("timezone_offset", "minutes from UTC; wins over birth_data.timezone"),
                ("latitude", "with longitude; wins over location"),
                ("longitude", "with latitude"),
                ("activity", "meditation, exercise, work, eating, sleep, creative or social"),
                ("tithi_index", "0-29, feeds the recommendation"),
                ("nakshatra_index", "0-26, feeds the recommendation"),
            ],
            "The level is part of the result's replay block.",
        ),
        "biofield" => fields(
            &[],
            &[
                "birth_data (with it the result is computed from planetary positions; without it the result is simulated and labelled as such)",
                "current_time (with birth_data)",
            ],
            &[
                ("seed", "whole number; makes a simulated result repeatable"),
                ("consent", "object with granted and scopes; required with image_data"),
            ],
            "This engine does not read an image or a capture; a real capture needs the hosted biofield-capture engine.",
        ),
        "financial-biosensor" => fields(
            &[],
            &[
                "birth_data with time and an IANA timezone (each source engine that cannot run is reported as absent)",
                "current_time (the day calculated)",
            ],
            &[
                ("hrv", "object with rmssd_ms, baseline_rmssd_ms and optional source and captured_at"),
                ("deliberation_hours", "hours already spent on the decision"),
                ("gene_keys_frequency", "shadow, gift or siddhi; replaces the Gene Keys reading"),
                ("decision_context", "text echoed in the reflection"),
            ],
            "Composes Human Design, Gene Keys, Vimshottari, transits and biorhythm from the same body.",
        ),
        _ => fields(&[], &[], &[], "Input fields are not described for this engine."),
    }
}
