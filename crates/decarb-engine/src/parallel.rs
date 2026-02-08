//! Parallel scenario executor using tokio tasks for concurrency
//!
//! This module provides parallel execution of multiple scenarios using tokio's
//! async task spawning. Each scenario maintains its own
//! OpenTelemetry context for distributed tracing.

use decarb_core::{EngineResult, Scenario, SimulationConfig, SimulationResult};
use opentelemetry::trace::Tracer;
use std::sync::Arc;

use crate::orchestrator::EngineOrchestrator;

/// Parallel scenario executor with tokio tasks
pub struct ParallelExecutor<T: Tracer> {
    orchestrator: Arc<EngineOrchestrator<T>>,
}

impl<T: Tracer + Send + Sync + Clone + 'static> ParallelExecutor<T>
where
    T::Span: Send,
{
    /// Create a new parallel executor
    ///
    /// # Arguments
    /// * `orchestrator` - The orchestrator to use for running individual scenarios
    pub fn new(orchestrator: EngineOrchestrator<T>) -> Self {
        Self {
            orchestrator: Arc::new(orchestrator),
        }
    }

    /// Run multiple scenarios in parallel using tokio tasks
    ///
    /// # Arguments
    /// * `scenarios` - Vector of scenarios to run
    /// * `config` - Simulation configuration (same for all scenarios)
    ///
    /// # Returns
    /// Vector of results in the same order as input scenarios
    ///
    /// # Implementation
    /// Uses tokio::spawn for concurrent execution with proper
    /// OTel context propagation per scenario
    pub async fn batch_run(
        &self,
        scenarios: Vec<Scenario>,
        config: &SimulationConfig,
    ) -> Vec<EngineResult<SimulationResult>> {
        // Clone config for parallel execution
        let config_clone = config.clone();
        let orchestrator = self.orchestrator.clone();

        // Use rayon's parallel iterator with work-stealing
        // We spawn each scenario as a tokio task that runs the async code
        let tasks: Vec<_> = scenarios
            .into_iter()
            .map(|scenario| {
                let orch = orchestrator.clone();
                let cfg = config_clone.clone();
                tokio::spawn(async move {
                    orch.run_scenario(&scenario, &cfg).await
                })
            })
            .collect();

        // Await all tasks in parallel
        let mut results = Vec::with_capacity(tasks.len());
        for task in tasks {
            results.push(task.await.unwrap_or_else(|e| {
                Err(decarb_core::EngineError::ExecutionError(format!(
                    "Task join error: {}",
                    e
                )))
            }));
        }
        results
    }

    /// Get the number of available parallelism
    pub fn thread_count(&self) -> usize {
        // Return available parallelism (number of CPUs)
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use decarb_core::{
        CostEstimate, EnergySource, EnergySystem, SimulationEngine, TimeHorizon,
    };
    use opentelemetry::trace::{Span, SpanContext, SpanId, TraceFlags, TraceId, TraceState};
    use opentelemetry::KeyValue;
    use std::collections::HashMap;
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::Mutex;

    // Mock tracer for testing
    #[derive(Clone)]
    struct MockTracer {
        spans: Arc<Mutex<Vec<String>>>,
    }

    impl MockTracer {
        fn new() -> (Self, Arc<Mutex<Vec<String>>>) {
            let spans = Arc::new(Mutex::new(Vec::new()));
            (
                Self {
                    spans: spans.clone(),
                },
                spans,
            )
        }
    }

    struct MockSpan {
        name: String,
        attributes: Arc<Mutex<Vec<KeyValue>>>,
        spans_log: Arc<Mutex<Vec<String>>>,
        context: SpanContext,
    }

    impl MockSpan {
        fn new(name: String, spans_log: Arc<Mutex<Vec<String>>>) -> Self {
            spans_log.lock().unwrap().push(format!("start:{}", name));
            Self {
                name,
                attributes: Arc::new(Mutex::new(Vec::new())),
                spans_log,
                context: SpanContext::new(
                    TraceId::from_bytes([0; 16]),
                    SpanId::from_bytes([0; 8]),
                    TraceFlags::default(),
                    false,
                    TraceState::default(),
                ),
            }
        }
    }

    impl Span for MockSpan {
        fn add_event_with_timestamp<T>(
            &mut self,
            _name: T,
            _timestamp: std::time::SystemTime,
            _attributes: Vec<KeyValue>,
        ) where
            T: Into<std::borrow::Cow<'static, str>>,
        {
        }

        fn span_context(&self) -> &SpanContext {
            &self.context
        }

        fn is_recording(&self) -> bool {
            true
        }

        fn set_attribute(&mut self, attribute: KeyValue) {
            self.attributes.lock().unwrap().push(attribute);
        }

        fn set_status(&mut self, _status: opentelemetry::trace::Status) {}

        fn update_name<T>(&mut self, _new_name: T)
        where
            T: Into<std::borrow::Cow<'static, str>>,
        {
        }

        fn end_with_timestamp(&mut self, _timestamp: std::time::SystemTime) {
            self.spans_log
                .lock()
                .unwrap()
                .push(format!("end:{}", self.name));
        }
    }

    impl Tracer for MockTracer {
        type Span = MockSpan;

        fn start<S>(&self, name: S) -> Self::Span
        where
            S: Into<std::borrow::Cow<'static, str>>,
        {
            MockSpan::new(name.into().to_string(), self.spans.clone())
        }

        fn span_builder<S>(&self, _name: S) -> opentelemetry::trace::SpanBuilder
        where
            S: Into<std::borrow::Cow<'static, str>>,
        {
            opentelemetry::trace::SpanBuilder::from_name("")
        }

        fn build_with_context(
            &self,
            _builder: opentelemetry::trace::SpanBuilder,
            _parent_cx: &opentelemetry::Context,
        ) -> Self::Span {
            MockSpan::new("test".to_string(), self.spans.clone())
        }
    }

    // Mock SimulationEngine for testing
    struct MockSimulationEngine {
        delay_ms: u64,
    }

    impl SimulationEngine for MockSimulationEngine {
        fn run_scenario(
            &self,
            scenario: &Scenario,
            _config: &SimulationConfig,
        ) -> Pin<Box<dyn Future<Output = EngineResult<SimulationResult>> + Send + '_>> {
            let delay = self.delay_ms;
            let scenario_id = scenario.id.clone();
            Box::pin(async move {
                // Simulate some work
                tokio::time::sleep(tokio::time::Duration::from_millis(delay)).await;
                Ok(SimulationResult {
                    total_emissions_kg_co2: 1000.0,
                    total_cost_eur: 5000.0,
                    feasible: true,
                    metadata: HashMap::from([("scenario_id".to_string(), scenario_id)]),
                })
            })
        }

        fn validate_scenario(
            &self,
            _scenario: &Scenario,
        ) -> Pin<Box<dyn Future<Output = EngineResult<()>> + Send + '_>> {
            Box::pin(async move { Ok(()) })
        }

        fn estimate_cost(
            &self,
            _scenario: &Scenario,
            _config: &SimulationConfig,
        ) -> Pin<Box<dyn Future<Output = EngineResult<CostEstimate>> + Send + '_>> {
            Box::pin(async move {
                Ok(CostEstimate {
                    cpu_seconds: 1.0,
                    memory_mb: 100.0,
                    wall_time_seconds: 2.0,
                    metadata: serde_json::json!({}),
                })
            })
        }
    }

    fn create_test_scenario(id: &str) -> Scenario {
        Scenario {
            id: id.to_string(),
            name: format!("Test Scenario {}", id),
            description: "A test scenario for parallel execution".to_string(),
            time_horizon: TimeHorizon {
                start_year: 2020,
                end_year: 2030,
                time_step_hours: 8760,
            },
            energy_system: EnergySystem {
                name: "TestGrid".to_string(),
                sources: vec![EnergySource::Solar],
                emission_factors: vec![],
            },
            config: SimulationConfig {
                solver: "mock".to_string(),
                optimize_emissions: true,
                optimize_costs: false,
            },
        }
    }

    fn create_test_config() -> SimulationConfig {
        SimulationConfig {
            solver: "mock".to_string(),
            optimize_emissions: true,
            optimize_costs: false,
        }
    }

    #[tokio::test]
    async fn test_parallel_executor_new() {
        let engine = Arc::new(MockSimulationEngine { delay_ms: 10 });
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let _executor = ParallelExecutor::new(orchestrator);
        // Just verify construction succeeds
    }

    #[tokio::test]
    async fn test_parallel_executor_thread_count() {
        let engine = Arc::new(MockSimulationEngine { delay_ms: 10 });
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let executor = ParallelExecutor::new(orchestrator);

        let thread_count = executor.thread_count();
        assert!(thread_count > 0, "Thread pool should have at least 1 thread");
        // Typically equals num_cpus::get() but we don't enforce exact value
    }

    #[tokio::test]
    async fn test_parallel_batch_run_single_scenario() {
        let engine = Arc::new(MockSimulationEngine { delay_ms: 10 });
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let executor = ParallelExecutor::new(orchestrator);

        let scenarios = vec![create_test_scenario("scenario-001")];
        let config = create_test_config();

        let results = executor.batch_run(scenarios, &config).await;

        assert_eq!(results.len(), 1, "Should return one result");
        assert!(results[0].is_ok(), "Result should be successful");
    }

    #[tokio::test]
    async fn test_parallel_batch_run_multiple_scenarios() {
        let engine = Arc::new(MockSimulationEngine { delay_ms: 50 });
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let executor = ParallelExecutor::new(orchestrator);

        let scenarios = vec![
            create_test_scenario("scenario-001"),
            create_test_scenario("scenario-002"),
            create_test_scenario("scenario-003"),
            create_test_scenario("scenario-004"),
        ];
        let config = create_test_config();

        let start = std::time::Instant::now();
        let results = executor.batch_run(scenarios.clone(), &config).await;
        let elapsed = start.elapsed();

        assert_eq!(
            results.len(),
            4,
            "Should return four results in same order"
        );
        for (i, result) in results.iter().enumerate() {
            assert!(result.is_ok(), "Result {} should be successful", i);
        }

        // Verify parallel execution: should take less than serial execution
        // Serial would be 4 * 50ms = 200ms, parallel should be ~50-100ms
        assert!(
            elapsed.as_millis() < 180,
            "Parallel execution should be faster than serial, took {}ms",
            elapsed.as_millis()
        );
    }

    #[tokio::test]
    async fn test_parallel_batch_run_preserves_order() {
        let engine = Arc::new(MockSimulationEngine { delay_ms: 10 });
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let executor = ParallelExecutor::new(orchestrator);

        let scenarios = vec![
            create_test_scenario("scenario-A"),
            create_test_scenario("scenario-B"),
            create_test_scenario("scenario-C"),
        ];
        let config = create_test_config();

        let results = executor.batch_run(scenarios.clone(), &config).await;

        assert_eq!(results.len(), 3);
        for (i, result) in results.iter().enumerate() {
            assert!(result.is_ok());
            let sim_result = result.as_ref().unwrap();
            let scenario_id = sim_result
                .metadata
                .get("scenario_id")
                .map(|s| s.as_str())
                .unwrap_or("");
            assert_eq!(scenario_id, scenarios[i].id, "Order should be preserved");
        }
    }

    #[tokio::test]
    async fn test_parallel_batch_run_empty_scenarios() {
        let engine = Arc::new(MockSimulationEngine { delay_ms: 10 });
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let executor = ParallelExecutor::new(orchestrator);

        let scenarios: Vec<Scenario> = vec![];
        let config = create_test_config();

        let results = executor.batch_run(scenarios, &config).await;

        assert_eq!(results.len(), 0, "Empty input should return empty results");
    }
}
