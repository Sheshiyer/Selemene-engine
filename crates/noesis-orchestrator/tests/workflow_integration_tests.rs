//! Integration tests for Noesis Orchestrator workflows
//!
//! Tests all 6 workflows with mock engines to verify:
//! - Correct engine coordination
//! - Partial failure handling

use async_trait::async_trait;
use chrono::Utc;
use noesis_core::{
    BirthData, CalculationMetadata, Coordinates, EngineError, EngineInput, EngineOutput, Precision,
    ValidationResult,
};
use noesis_orchestrator::{ConsciousnessEngine, WorkflowOrchestrator};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

// ---------------------------------------------------------------------------
// Mock Engine Implementation
// ---------------------------------------------------------------------------

/// Configurable mock engine for testing
struct MockEngine {
    id: String,
    name: String,
    phase: u8,
    delay_ms: u64,
    should_fail: bool,
    result_data: serde_json::Value,
}

impl MockEngine {
    fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            name: format!("Mock {}", id),
            phase: 0,
            delay_ms: 0,
            should_fail: false,
            result_data: json!({ "mock": true, "engine": id }),
        }
    }

    fn with_phase(mut self, phase: u8) -> Self {
        self.phase = phase;
        self
    }

    fn failing(mut self) -> Self {
        self.should_fail = true;
        self
    }
}

#[async_trait]
impl ConsciousnessEngine for MockEngine {
    fn engine_id(&self) -> &str {
        &self.id
    }

    fn engine_name(&self) -> &str {
        &self.name
    }

    fn required_phase(&self) -> u8 {
        self.phase
    }

    async fn calculate(&self, _input: EngineInput) -> Result<EngineOutput, EngineError> {
        if self.delay_ms > 0 {
            tokio::time::sleep(Duration::from_millis(self.delay_ms)).await;
        }

        if self.should_fail {
            return Err(EngineError::CalculationError(format!(
                "{} intentionally failed",
                self.id
            )));
        }

        Ok(EngineOutput {
            engine_id: self.id.clone(),
            result: self.result_data.clone(),
            witness_prompt: format!("Witness prompt from {}", self.id),
            consciousness_level: self.phase,
            metadata: CalculationMetadata {
                calculation_time_ms: self.delay_ms as f64,
                backend: "mock".to_string(),
                precision_achieved: "standard".to_string(),
                cached: false,
                timestamp: Utc::now(),
                engine_version: String::new(),
                fallback_used: false,
                provider_id: None,
            },
        })
    }

    async fn validate(&self, _output: &EngineOutput) -> Result<ValidationResult, EngineError> {
        Ok(ValidationResult {
            valid: true,
            confidence: 1.0,
            messages: vec![],
        })
    }

    fn cache_key(&self, _input: &EngineInput) -> String {
        format!("mock-{}", self.id)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Test Helpers
// ---------------------------------------------------------------------------

fn create_test_orchestrator() -> WorkflowOrchestrator {
    let mut orchestrator = WorkflowOrchestrator::new();

    // Register mock engines for all workflow engines
    let engine_ids = [
        "numerology",
        "human-design",
        "gene-keys",
        "panchanga",
        "vedic-clock",
        "biorhythm",
        "vimshottari",
        "tarot",
        "i-ching",
        "enneagram",
        "sigil-forge",
        "sacred-geometry",
        "biofield",
        "face-reading",
    ];

    for id in engine_ids {
        orchestrator.register_engine(Arc::new(MockEngine::new(id)));
    }

    orchestrator
}

fn create_birth_input() -> EngineInput {
    EngineInput {
        birth_data: Some(BirthData {
            name: Some("Test User".to_string()),
            date: "1990-01-15".to_string(),
            time: Some("14:30".to_string()),
            latitude: 12.9716,
            longitude: 77.5946,
            timezone: "Asia/Kolkata".to_string(),
        }),
        current_time: Utc::now(),
        location: Some(Coordinates {
            latitude: 12.9716,
            longitude: 77.5946,
            altitude: None,
        }),
        precision: Precision::Standard,
        options: HashMap::new(),
    }
}

// ---------------------------------------------------------------------------
// Birth Blueprint Workflow Tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_birth_blueprint_workflow() {
    let orchestrator = create_test_orchestrator();
    let input = create_birth_input();
    let result = orchestrator
        .execute_workflow("birth-blueprint", input, 5)
        .await;

    assert!(result.is_ok(), "Birth blueprint should succeed");
    let output = result.unwrap();
    assert_eq!(output.workflow_id, "birth-blueprint");
    assert!(output.engine_outputs.contains_key("numerology"));
    assert!(output.engine_outputs.contains_key("human-design"));
    assert!(output.engine_outputs.contains_key("vimshottari"));
    assert!(output.engine_outputs.contains_key("biofield"));
    assert!(output.engine_outputs.contains_key("face-reading"));
    assert_eq!(output.engine_outputs.len(), 5);
}

// ---------------------------------------------------------------------------
// Daily Practice Workflow Tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_daily_practice_workflow() {
    let orchestrator = create_test_orchestrator();
    let input = create_birth_input();
    let result = orchestrator
        .execute_workflow("daily-practice", input, 5)
        .await;

    assert!(result.is_ok());
    let output = result.unwrap();
    assert_eq!(output.workflow_id, "daily-practice");
    assert!(output.engine_outputs.contains_key("panchanga"));
    assert!(output.engine_outputs.contains_key("vedic-clock"));
    assert!(output.engine_outputs.contains_key("biorhythm"));
}

// ---------------------------------------------------------------------------
// Decision Support Workflow Tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_decision_support_workflow() {
    let orchestrator = create_test_orchestrator();
    let input = create_birth_input();
    let result = orchestrator
        .execute_workflow("decision-support", input, 5)
        .await;

    assert!(result.is_ok());
    let output = result.unwrap();
    assert_eq!(output.workflow_id, "decision-support");
    assert!(output.engine_outputs.contains_key("tarot"));
    assert!(output.engine_outputs.contains_key("i-ching"));
    assert!(output.engine_outputs.contains_key("human-design"));
}

// ---------------------------------------------------------------------------
// Self-Inquiry Workflow Tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_self_inquiry_workflow() {
    let orchestrator = create_test_orchestrator();
    let input = create_birth_input();
    let result = orchestrator
        .execute_workflow("self-inquiry", input, 5)
        .await;

    assert!(result.is_ok());
    let output = result.unwrap();
    assert_eq!(output.workflow_id, "self-inquiry");
    assert!(output.engine_outputs.contains_key("gene-keys"));
    assert!(output.engine_outputs.contains_key("enneagram"));
}

// ---------------------------------------------------------------------------
// Creative Expression Workflow Tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_creative_expression_workflow() {
    let orchestrator = create_test_orchestrator();
    let input = create_birth_input();
    let result = orchestrator
        .execute_workflow("creative-expression", input, 5)
        .await;

    assert!(result.is_ok());
    let output = result.unwrap();
    assert_eq!(output.workflow_id, "creative-expression");
    assert!(output.engine_outputs.contains_key("sigil-forge"));
    assert!(output.engine_outputs.contains_key("sacred-geometry"));
}

// ---------------------------------------------------------------------------
// Workflow Error Handling Tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_workflow_handles_engine_failure() {
    let mut orchestrator = WorkflowOrchestrator::new();

    orchestrator.register_engine(Arc::new(MockEngine::new("numerology")));
    orchestrator.register_engine(Arc::new(MockEngine::new("human-design").failing()));
    orchestrator.register_engine(Arc::new(MockEngine::new("vimshottari")));

    let result = orchestrator
        .execute_workflow("birth-blueprint", create_birth_input(), 5)
        .await;

    assert!(
        result.is_ok(),
        "Workflow should succeed despite engine failure"
    );
    let output = result.unwrap();

    // Two engines succeeded, one failed
    assert_eq!(output.engine_outputs.len(), 2);
    assert!(output.engine_outputs.contains_key("numerology"));
    assert!(!output.engine_outputs.contains_key("human-design"));
    assert!(output.engine_outputs.contains_key("vimshottari"));
}

#[tokio::test]
async fn test_workflow_not_found() {
    let orchestrator = create_test_orchestrator();
    let result = orchestrator
        .execute_workflow("nonexistent-workflow", create_birth_input(), 5)
        .await;

    assert!(matches!(result, Err(EngineError::WorkflowNotFound(_))));
}

// ---------------------------------------------------------------------------
// Phase Gating Tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_phase_access_control() {
    let mut orchestrator = WorkflowOrchestrator::new();

    orchestrator.register_engine(Arc::new(MockEngine::new("numerology").with_phase(0)));
    orchestrator.register_engine(Arc::new(MockEngine::new("human-design").with_phase(0)));
    orchestrator.register_engine(Arc::new(MockEngine::new("vimshottari").with_phase(3)));

    // User at phase 1 cannot access vimshottari (requires phase 3)
    let result = orchestrator
        .execute_workflow("birth-blueprint", create_birth_input(), 1)
        .await
        .unwrap();

    assert_eq!(result.engine_outputs.len(), 2);
    assert!(result.engine_outputs.contains_key("numerology"));
    assert!(result.engine_outputs.contains_key("human-design"));
    assert!(!result.engine_outputs.contains_key("vimshottari"));
}
