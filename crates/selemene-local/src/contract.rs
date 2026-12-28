//! The request and response shapes of the hosted
//! `POST /api/v1/engines/{id}/calculate` route, restated for local use.
//!
//! The originals (`ApiEngineInput`, `ApiEngineOutputResponse` and the checks
//! around them) are private to `noesis-api`, which this crate must not depend
//! on: it would bring the HTTP server, the database driver and authentication
//! into a tool that needs none of them. `tests/local_tool.rs` compares every
//! local result with the function the hosted handler calls, so a change on
//! either side that makes them differ fails the build.

use chrono::{DateTime, Utc};
use noesis_core::contract::{
    AudioReference, Consent, ImageData, Provenance, Quality, RuntimeKind, WitnessPrompt,
    CONTRACT_VERSION,
};
use noesis_core::{
    BirthData, CalculationMetadata, Coordinates, EngineError, EngineInput, EngineOutput, Precision,
    CONTRACT_PROVENANCE_KEY, CONTRACT_WITNESS_PROMPTS_KEY,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;

/// The hosted route refuses an `options` map larger than this.
const MAX_OPTIONS: usize = 64;

/// Body of a calculate request: the legacy `options` envelope and the
/// canonical v1 fields, exactly as the hosted route accepts them.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalculateRequest {
    #[serde(default)]
    contract_version: Option<String>,
    #[serde(default)]
    consciousness_level: Option<u8>,
    #[serde(default)]
    parameters: Option<HashMap<String, Value>>,
    #[serde(default)]
    seed: Option<u64>,
    #[serde(default)]
    question: Option<String>,
    #[serde(default)]
    image_data: Option<ImageData>,
    #[serde(default)]
    audio_ref: Option<AudioReference>,
    #[serde(default)]
    consent: Option<Consent>,
    #[serde(default)]
    quality: Option<Quality>,
    #[serde(default)]
    birth_data: Option<BirthData>,
    #[serde(default)]
    current_time: Option<DateTime<Utc>>,
    #[serde(default)]
    location: Option<Coordinates>,
    #[serde(default)]
    precision: Precision,
    #[serde(default)]
    options: HashMap<String, Value>,
}

impl CalculateRequest {
    /// Parse a request body. Unknown top-level fields are refused, as they
    /// are by the hosted route.
    pub fn from_json(body: Value) -> Result<Self, LocalError> {
        serde_json::from_value(body).map_err(|error| {
            LocalError::validation(format!(
                "request body does not satisfy the engine contract: {error}"
            ))
        })
    }

    /// Rules that apply only when the caller declares `contract_version`.
    fn validate_contract_version(&self) -> Result<(), EngineError> {
        let invalid = |message: &str| Err(EngineError::ValidationError(message.to_string()));
        let Some(version) = self.contract_version.as_deref() else {
            return Ok(());
        };
        if version != CONTRACT_VERSION {
            return invalid(&format!(
                "unsupported contract_version {version}; expected {CONTRACT_VERSION}"
            ));
        }
        match self.consciousness_level {
            None => return invalid("canonical v1 requests require consciousness_level"),
            Some(level) if level > 5 => {
                return invalid("consciousness_level must be between 0 and 5")
            }
            Some(_) => {}
        }
        if self.parameters.is_none() {
            return invalid("canonical v1 requests require parameters");
        }
        if let Some(birth_data) = &self.birth_data {
            if chrono::NaiveDate::parse_from_str(&birth_data.date, "%Y-%m-%d").is_err() {
                return invalid("birth_data.date must be a valid YYYY-MM-DD date");
            }
        }
        if let Some(location) = &self.location {
            if !(-90.0..=90.0).contains(&location.latitude)
                || !(-180.0..=180.0).contains(&location.longitude)
            {
                return invalid("location coordinates are outside canonical bounds");
            }
        }
        if let Some(consent) = &self.consent {
            validate_consent(consent, "consent")?;
        }
        if let Some(image) = &self.image_data {
            if image.b64.as_deref().is_none_or(str::is_empty)
                && image.reference.as_deref().is_none_or(str::is_empty)
            {
                return invalid("image_data requires nonempty b64 or reference");
            }
            if image.mime_type.as_deref().is_some_and(str::is_empty) {
                return invalid("image_data.mime_type cannot be empty");
            }
            if let Some(consent) = &image.consent {
                validate_consent(consent, "image_data.consent")?;
            }
        }
        if let Some(audio) = &self.audio_ref {
            if audio.reference.is_empty() {
                return invalid("audio_ref.reference cannot be empty");
            }
            if let Some(consent) = &audio.consent {
                validate_consent(consent, "audio_ref.consent")?;
            }
        }
        if let Some(quality) = &self.quality {
            let bounded = |value: f64| value.is_finite() && (0.0..=1.0).contains(&value);
            if quality.score.is_some_and(|value| !bounded(value))
                || quality.min_coherence.is_some_and(|value| !bounded(value))
                || quality
                    .scores
                    .as_ref()
                    .is_some_and(|scores| scores.values().any(|value| !bounded(*value)))
            {
                return invalid("quality scores must be finite values between 0 and 1");
            }
        }
        Ok(())
    }

    /// Fold the canonical fields into `options`, as the hosted route does:
    /// `parameters` win over duplicate `options` keys, and the top-level
    /// fields win over both.
    fn normalize(self) -> EngineInput {
        let mut options = self.options;
        if let Some(parameters) = self.parameters {
            options.extend(parameters);
        }
        if let Some(value) = self.consciousness_level {
            options.insert("consciousness_level".to_string(), Value::from(value));
        }
        if let Some(value) = self.seed {
            options.insert("seed".to_string(), Value::from(value));
        }
        if let Some(value) = self.question {
            options.insert("question".to_string(), Value::from(value));
        }
        if let Some(value) = self.image_data {
            options.insert(
                "image_data".to_string(),
                serde_json::to_value(value).unwrap_or_default(),
            );
        }
        if let Some(value) = self.audio_ref {
            options.insert(
                "audio_ref".to_string(),
                serde_json::to_value(value).unwrap_or_default(),
            );
        }
        if let Some(value) = self.consent {
            options.insert(
                "consent".to_string(),
                serde_json::to_value(value).unwrap_or_default(),
            );
        }
        if let Some(value) = self.quality {
            options.insert(
                "quality".to_string(),
                serde_json::to_value(value).unwrap_or_default(),
            );
        }
        EngineInput {
            birth_data: self.birth_data,
            current_time: self.current_time.unwrap_or_else(Utc::now),
            location: self.location,
            precision: self.precision,
            options,
        }
    }

    /// Validate and turn the body into the input an engine receives.
    ///
    /// `level` plays the part of the hosted key's level: it is written to
    /// `options.consciousness_level` last, so it overrides any level the body
    /// carries, exactly as authentication does on the hosted route.
    pub fn into_engine_input(self, engine_id: &str, level: u8) -> Result<EngineInput, LocalError> {
        self.validate_contract_version()?;
        let mut input = self.normalize();
        if let Some(birth_data) = &input.birth_data {
            birth_data.validate().map_err(LocalError::validation)?;
        }
        if input.options.len() > MAX_OPTIONS {
            return Err(LocalError::validation(format!(
                "options map exceeds the maximum allowed size of {MAX_OPTIONS} entries (got {})",
                input.options.len()
            )));
        }
        require_media_consent(engine_id, &input)?;
        input
            .options
            .insert("consciousness_level".to_string(), Value::from(level));
        Ok(input)
    }
}

/// A consent block must name unique, nonempty scopes and, when it carries a
/// token, a nonempty one.
fn validate_consent(consent: &Consent, field: &str) -> Result<(), EngineError> {
    let unique: std::collections::HashSet<_> = consent.scopes.iter().collect();
    if consent.scopes.is_empty()
        || consent.scopes.iter().any(String::is_empty)
        || unique.len() != consent.scopes.len()
        || consent.token.as_deref().is_some_and(str::is_empty)
    {
        return Err(EngineError::ValidationError(format!(
            "{field} must contain unique nonempty scopes and a nonempty token when present"
        )));
    }
    Ok(())
}

/// The hosted route's consent rule for the one local engine that accepts
/// media: a biofield request carrying `image_data` must also carry granted
/// consent with the `biofield-capture` scope.
fn require_media_consent(engine_id: &str, input: &EngineInput) -> Result<(), LocalError> {
    if engine_id != "biofield" || !input.options.contains_key("image_data") {
        return Ok(());
    }
    let consent = input.options.get("consent").or_else(|| {
        input
            .options
            .get("image_data")
            .and_then(|media| media.get("consent"))
    });
    let granted = consent
        .filter(|value| value.get("granted").and_then(Value::as_bool) == Some(true))
        .and_then(|value| value.get("scopes"))
        .and_then(Value::as_array)
        .is_some_and(|scopes| {
            scopes
                .iter()
                .any(|scope| scope.as_str() == Some("biofield-capture"))
        });
    if granted {
        return Ok(());
    }
    Err(LocalError {
        error_code: "CONSENT_REQUIRED".to_string(),
        message: "biofield requires granted consent with scope 'biofield-capture'.".to_string(),
        details: Some(json!({
            "engine_id": engine_id,
            "required_scope": "biofield-capture",
        })),
    })
}

/// One entry of the envelope's `witness_prompts` list.
#[derive(Debug, Clone, Serialize)]
pub struct ResponseWitnessPrompt {
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    pub themes: Vec<String>,
}

/// The JSON the hosted calculate route returns: the engine output with the
/// contract-v1 envelope fields beside it.
#[derive(Debug, Clone, Serialize)]
pub struct CalculateResponse {
    #[serde(flatten)]
    pub output: EngineOutput,
    pub contract_version: String,
    pub envelope_version: String,
    pub witness_prompts: Vec<ResponseWitnessPrompt>,
    pub calculated_at: String,
    pub processing_time_ms: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provenance: Option<Provenance>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_image: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_audio: Option<Value>,
}

impl CalculateResponse {
    /// Build the envelope for a native engine's output. Every engine this
    /// crate runs is native, so provenance comes from the metadata the engine
    /// filled in unless the output already carries a reserved block.
    pub fn from_engine_output(mut output: EngineOutput) -> Self {
        let provenance = take_reserved::<Provenance>(&mut output, CONTRACT_PROVENANCE_KEY)
            .unwrap_or_else(|| native_provenance(&output.metadata));
        let generated_image = output.result.get("generated_image").cloned();
        let generated_audio = output.result.get("generated_audio").cloned();
        let witness_prompts =
            match take_reserved::<Vec<WitnessPrompt>>(&mut output, CONTRACT_WITNESS_PROMPTS_KEY) {
                Some(prompts) if !prompts.is_empty() => prompts
                    .into_iter()
                    .map(|prompt| ResponseWitnessPrompt {
                        prompt: prompt.prompt,
                        context: prompt.context,
                        themes: prompt.themes.unwrap_or_default(),
                    })
                    .collect(),
                _ => vec![ResponseWitnessPrompt {
                    prompt: output.witness_prompt.clone(),
                    context: None,
                    themes: Vec::new(),
                }],
            };
        let calculated_at = output.metadata.timestamp.to_rfc3339();
        let processing_time_ms = output.metadata.calculation_time_ms;
        Self {
            output,
            contract_version: CONTRACT_VERSION.to_string(),
            envelope_version: "1".to_string(),
            witness_prompts,
            calculated_at,
            processing_time_ms,
            provenance: Some(provenance),
            generated_image,
            generated_audio,
        }
    }
}

/// Remove a reserved scaffolding key from `result` and parse it. A block that
/// does not parse is still removed, so it never reaches the response.
fn take_reserved<T: serde::de::DeserializeOwned>(
    output: &mut EngineOutput,
    key: &str,
) -> Option<T> {
    let raw = output.result.as_object_mut()?.remove(key)?;
    serde_json::from_value(raw).ok()
}

fn native_provenance(metadata: &CalculationMetadata) -> Provenance {
    Provenance {
        runtime_kind: RuntimeKind::Native,
        implementation_version: metadata.engine_version.clone(),
        cached: metadata.cached,
        fallback_used: metadata.fallback_used,
        backend_id: Some(metadata.backend.clone()).filter(|backend| !backend.is_empty()),
        provider_id: metadata.provider_id.clone(),
        confidence: None,
    }
}

/// A refused or failed local calculation. The codes are the hosted route's;
/// the message is the engine's own, since there is no server to hide it from.
#[derive(Debug, Clone, Serialize)]
pub struct LocalError {
    pub error_code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Value>,
}

impl LocalError {
    pub fn validation(message: impl Into<String>) -> Self {
        Self {
            error_code: "VALIDATION_ERROR".to_string(),
            message: message.into(),
            details: None,
        }
    }
}

impl std::fmt::Display for LocalError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.error_code, self.message)
    }
}

impl std::error::Error for LocalError {}

impl From<EngineError> for LocalError {
    fn from(error: EngineError) -> Self {
        let message = error.to_string();
        let (error_code, details) = match &error {
            EngineError::EngineNotFound(id) => {
                ("ENGINE_NOT_FOUND", Some(json!({ "engine_id": id })))
            }
            EngineError::WorkflowNotFound(id) => {
                ("WORKFLOW_NOT_FOUND", Some(json!({ "workflow_id": id })))
            }
            EngineError::PhaseAccessDenied { required, current } => (
                "PHASE_ACCESS_DENIED",
                Some(json!({ "required_phase": required, "current_phase": current })),
            ),
            EngineError::AuthError(reason) => ("AUTH_ERROR", Some(json!({ "reason": reason }))),
            EngineError::RateLimitExceeded => ("RATE_LIMIT_EXCEEDED", None),
            EngineError::ValidationError(reason) => (
                "VALIDATION_ERROR",
                Some(json!({ "validation_message": reason })),
            ),
            EngineError::CalculationError(_) => ("CALCULATION_ERROR", None),
            EngineError::CacheError(_) => ("CACHE_ERROR", None),
            EngineError::ConfigError(_) => ("CONFIG_ERROR", None),
            EngineError::BridgeError(_) => ("BRIDGE_ERROR", None),
            EngineError::SwissEphemerisError(_) => ("SWISS_EPHEMERIS_ERROR", None),
            EngineError::InternalError(_) => ("INTERNAL_ERROR", None),
            EngineError::ServiceUnavailable(_) => ("SERVICE_UNAVAILABLE", None),
        };
        Self {
            error_code: error_code.to_string(),
            message,
            details,
        }
    }
}
