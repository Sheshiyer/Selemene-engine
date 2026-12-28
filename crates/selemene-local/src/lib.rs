//! Selemene on your own machine.
//!
//! This crate runs the Rust engines in-process: no server, no key, no
//! database and no network call. It has two faces, both in the `selemene`
//! binary: a command line (`selemene engines`, `selemene calc`) and a stdio
//! MCP server (`selemene mcp`).
//!
//! `calc` returns the JSON the hosted `POST /api/v1/engines/{id}/calculate`
//! route returns for the same body and level.

pub mod contract;
pub mod ephemeris;
pub mod inputs;
pub mod mcp;

use noesis_core::{ConsciousnessEngine, EngineError};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

pub use contract::{CalculateRequest, CalculateResponse, LocalError};
pub use inputs::InputFields;

/// The level a local run uses unless told otherwise. On the hosted API the
/// level belongs to the key: it gates engines and shapes some results. There
/// is no key here, so the default is the highest level, which opens every
/// engine.
pub const DEFAULT_LEVEL: u8 = 5;

/// The highest level the engines know.
pub const MAX_LEVEL: u8 = 5;

/// One engine as `selemene engines` and the MCP `list_engines` tool show it.
#[derive(Debug, Clone, Serialize)]
pub struct EngineInfo {
    pub id: String,
    pub name: String,
    /// Lowest level at which the engine runs (`--level`).
    pub required_level: u8,
    #[serde(flatten)]
    pub inputs: InputFields,
}

/// The engines that run with nothing but this process.
///
/// Two Rust engines are left out because they need something else:
/// `face-reading` (a Python computer-vision service over HTTP) and
/// `biofield-capture` (a Postgres database).
pub struct LocalEngines {
    engines: BTreeMap<String, Arc<dyn ConsciousnessEngine>>,
}

impl LocalEngines {
    /// Build the engines with the wiring the hosted API uses
    /// (`WorkflowOrchestrator::register_native_runtime_engines`): Gene Keys
    /// and Vimshottari share the Human Design engine, and the financial
    /// biosensor reads five of the others.
    pub fn new() -> Self {
        let human_design = Arc::new(engine_human_design::HumanDesignEngine::new());
        let gene_keys = Arc::new(engine_gene_keys::GeneKeysEngine::with_hd_engine(
            human_design.clone(),
        ));
        let vimshottari = Arc::new(engine_vimshottari::VimshottariEngine::with_hd_engine(
            human_design.clone(),
        ));
        let biorhythm = Arc::new(engine_biorhythm::BiorhythmEngine::new());
        let transits = Arc::new(engine_transits::TransitsEngine::new());
        let financial_biosensor = Arc::new(
            engine_financial_biosensor::FinancialBiosensorEngine::with_sources(
                engine_financial_biosensor::SourceEngines {
                    human_design: human_design.clone(),
                    gene_keys: gene_keys.clone(),
                    vimshottari: vimshottari.clone(),
                    transits: transits.clone(),
                    biorhythm: biorhythm.clone(),
                },
            ),
        );

        let all: Vec<Arc<dyn ConsciousnessEngine>> = vec![
            Arc::new(engine_panchanga::PanchangaEngine::new()),
            Arc::new(engine_numerology::NumerologyEngine::new()),
            biorhythm,
            human_design,
            gene_keys,
            vimshottari,
            Arc::new(engine_biofield::BiofieldEngine::new()),
            Arc::new(engine_vedic_clock::VedicClockEngine::new()),
            Arc::new(engine_nadabrahman::NadaBrahmanEngine::new()),
            transits,
            financial_biosensor,
        ];
        let engines = all
            .into_iter()
            .map(|engine| (engine.engine_id().to_string(), engine))
            .collect();
        Self { engines }
    }

    /// Engine ids, sorted.
    pub fn ids(&self) -> Vec<&str> {
        self.engines.keys().map(String::as_str).collect()
    }

    /// Every engine with its input fields, sorted by id.
    pub fn list(&self) -> Vec<EngineInfo> {
        self.engines
            .values()
            .map(|engine| EngineInfo {
                id: engine.engine_id().to_string(),
                name: engine.engine_name().to_string(),
                required_level: engine.required_phase(),
                inputs: inputs::for_engine(engine.engine_id()),
            })
            .collect()
    }

    /// Calculate one engine from a request body.
    ///
    /// The steps and their order are the hosted handler's: parse and validate
    /// the body, set the level, find the engine, check the level against the
    /// engine's, calculate, wrap the output in the response envelope.
    pub async fn calculate(
        &self,
        engine_id: &str,
        body: Value,
        level: u8,
    ) -> Result<CalculateResponse, LocalError> {
        let input = CalculateRequest::from_json(body)?.into_engine_input(engine_id, level)?;
        let engine = self
            .engines
            .get(engine_id)
            .ok_or_else(|| EngineError::EngineNotFound(engine_id.to_string()))?;
        let required = engine.required_phase();
        if required > level {
            return Err(EngineError::PhaseAccessDenied {
                required,
                current: level,
            }
            .into());
        }
        let output = engine.calculate(input).await?;
        Ok(CalculateResponse::from_engine_output(output))
    }
}

impl Default for LocalEngines {
    fn default() -> Self {
        Self::new()
    }
}
