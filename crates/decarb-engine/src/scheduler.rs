//! High-level scheduler for managing parallel scenario execution
//!
//! This module provides a scheduler that coordinates parallel execution
//! with resource management and work distribution.

use decarb_core::{EngineResult, Scenario, SimulationConfig, SimulationResult};
use opentelemetry::trace::Tracer;
use rayon::ThreadPoolBuilder;
use std::sync::Arc;

use crate::orchestrator::EngineOrchestrator;
use crate::parallel::ParallelExecutor;

/// Scheduler for managing parallel scenario execution
pub struct ScenarioScheduler<T: Tracer> {
    executor: Arc<ParallelExecutor<T>>,
    thread_pool_size: usize,
}

impl<T: Tracer + Send + Sync + Clone + 'static> ScenarioScheduler<T>
where
    T::Span: Send,
{
    /// Create a new scheduler with default thread pool (num CPUs)
    ///
    /// # Arguments
    /// * `orchestrator` - The orchestrator to use for running scenarios
    pub fn new(orchestrator: EngineOrchestrator<T>) -> Self {
        Self {
            executor: Arc::new(ParallelExecutor::new(orchestrator)),
            thread_pool_size: rayon::current_num_threads(),
        }
    }

    /// Create a new scheduler with custom thread pool size
    ///
    /// # Arguments
    /// * `orchestrator` - The orchestrator to use for running scenarios
    /// * `thread_count` - Number of threads in the pool
    pub fn with_thread_count(orchestrator: EngineOrchestrator<T>, thread_count: usize) -> Self {
        // Configure rayon global thread pool
        ThreadPoolBuilder::new()
            .num_threads(thread_count)
            .build_global()
            .ok(); // Ignore error if already initialized

        Self {
            executor: Arc::new(ParallelExecutor::new(orchestrator)),
            thread_pool_size: thread_count,
        }
    }

    /// Schedule and run multiple scenarios in parallel
    ///
    /// # Arguments
    /// * `scenarios` - Vector of scenarios to run
    /// * `config` - Configuration for all scenarios
    ///
    /// # Returns
    /// Vector of results in the same order as input scenarios
    pub async fn schedule_batch(
        &self,
        scenarios: Vec<Scenario>,
        config: &SimulationConfig,
    ) -> Vec<EngineResult<SimulationResult>> {
        self.executor.batch_run(scenarios, config).await
    }

    /// Get the configured thread pool size
    pub fn thread_pool_size(&self) -> usize {
        self.thread_pool_size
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
    struct MockSimulationEngine;

    impl SimulationEngine for MockSimulationEngine {
        fn run_scenario(
            &self,
            _scenario: &Scenario,
            _config: &SimulationConfig,
        ) -> Pin<Box<dyn Future<Output = EngineResult<SimulationResult>> + Send + '_>> {
            Box::pin(async move {
                Ok(SimulationResult {
                    total_emissions_kg_co2: 1000.0,
                    total_cost_eur: 5000.0,
                    feasible: true,
                    metadata: HashMap::new(),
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
            description: "A test scenario".to_string(),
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
    async fn test_scheduler_new() {
        let engine = Arc::new(MockSimulationEngine);
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let _scheduler = ScenarioScheduler::new(orchestrator);
    }

    #[tokio::test]
    async fn test_scheduler_thread_pool_size() {
        let engine = Arc::new(MockSimulationEngine);
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let scheduler = ScenarioScheduler::new(orchestrator);

        let size = scheduler.thread_pool_size();
        assert!(size > 0, "Thread pool should have at least 1 thread");
    }

    #[tokio::test]
    async fn test_scheduler_with_custom_thread_count() {
        let engine = Arc::new(MockSimulationEngine);
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let scheduler = ScenarioScheduler::with_thread_count(orchestrator, 4);

        assert_eq!(scheduler.thread_pool_size(), 4);
    }

    #[tokio::test]
    async fn test_scheduler_schedule_batch() {
        let engine = Arc::new(MockSimulationEngine);
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let scheduler = ScenarioScheduler::new(orchestrator);

        let scenarios = vec![
            create_test_scenario("s1"),
            create_test_scenario("s2"),
        ];
        let config = create_test_config();

        let results = scheduler.schedule_batch(scenarios, &config).await;

        assert_eq!(results.len(), 2);
        for result in results {
            assert!(result.is_ok());
        }
    }
}
