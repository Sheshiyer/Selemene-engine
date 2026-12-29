//! Performance benchmarks for Noesis Orchestrator workflows
//!
//! Benchmarks full spectrum and individual workflow execution times.
//! Targets:
//! - Full spectrum (14 engines): <2 seconds
//! - Single workflow: <500ms

use async_trait::async_trait;
use chrono::Utc;
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use noesis_core::{
    CalculationMetadata, EngineError, EngineInput, EngineOutput, Precision, ValidationResult,
};
use noesis_orchestrator::{ConsciousnessEngine, WorkflowOrchestrator};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::runtime::Runtime;

// ---------------------------------------------------------------------------
// Mock Engine for Benchmarks
// ---------------------------------------------------------------------------

struct BenchMockEngine {
    id: String,
    delay_us: u64,
}

impl BenchMockEngine {
    fn new(id: &str, delay_us: u64) -> Self {
        Self {
            id: id.to_string(),
            delay_us,
        }
    }
}

#[async_trait]
impl ConsciousnessEngine for BenchMockEngine {
    fn engine_id(&self) -> &str {
        &self.id
    }

    fn engine_name(&self) -> &str {
        &self.id
    }

    fn required_phase(&self) -> u8 {
        0
    }

    async fn calculate(&self, _input: EngineInput) -> Result<EngineOutput, EngineError> {
        if self.delay_us > 0 {
            tokio::time::sleep(Duration::from_micros(self.delay_us)).await;
        }

        Ok(EngineOutput {
            engine_id: self.id.clone(),
            result: serde_json::json!({ "bench": true }),
            witness_prompt: "Benchmark prompt".to_string(),
            consciousness_level: 0,
            metadata: CalculationMetadata {
                calculation_time_ms: self.delay_us as f64 / 1000.0,
                backend: "bench".to_string(),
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
        format!("bench-{}", self.id)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Test Input
// ---------------------------------------------------------------------------

fn bench_input() -> EngineInput {
    EngineInput {
        birth_data: None,
        current_time: Utc::now(),
        location: None,
        precision: Precision::Standard,
        options: HashMap::new(),
    }
}

// ---------------------------------------------------------------------------
// Benchmark: Individual Workflows
// ---------------------------------------------------------------------------

fn bench_individual_workflows(c: &mut Criterion) {
    let runtime = Runtime::new().unwrap();

    let mut orchestrator = WorkflowOrchestrator::new();

    // Register all engines with 1ms simulated delay
    let all_engines = [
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

    for id in all_engines {
        orchestrator.register_engine(Arc::new(BenchMockEngine::new(id, 1000)));
    }

    let mut group = c.benchmark_group("workflows");
    group.measurement_time(Duration::from_secs(10));

    let workflows = [
        ("birth-blueprint", 3),
        ("daily-practice", 3),
        ("decision-support", 3),
        ("self-inquiry", 2),
        ("creative-expression", 2),
        ("full-spectrum", 14),
    ];

    for (workflow_id, engine_count) in workflows {
        let input = bench_input();
        group.bench_with_input(
            BenchmarkId::new(workflow_id, engine_count),
            &input,
            |b, input| {
                b.iter(|| {
                    runtime.block_on(async {
                        black_box(
                            orchestrator
                                .execute_workflow(workflow_id, input.clone(), 5)
                                .await
                                .unwrap(),
                        )
                    })
                })
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_individual_workflows,);
criterion_main!(benches);
