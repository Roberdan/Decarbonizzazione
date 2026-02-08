//! EngineOrchestrator - Coordinates simulation execution with OpenTelemetry tracing
//!
//! The orchestrator accepts a SimulationEngine implementation and runs scenarios
//! with comprehensive tracing using OpenTelemetry spans.

use decarb_core::{
    EngineResult, Scenario, SimulationConfig, SimulationEngine, SimulationResult,
};
use opentelemetry::trace::{Span, Tracer};
use opentelemetry::KeyValue;
use std::sync::Arc;

/// Orchestrator for managing simulation execution with observability
pub struct EngineOrchestrator<T: Tracer> {
    engine: Arc<dyn SimulationEngine>,
    tracer: T,
}

impl<T: Tracer> EngineOrchestrator<T> {
    /// Create a new EngineOrchestrator with the given engine and tracer
    ///
    /// # Arguments
    /// * `engine` - The simulation engine implementation to use
    /// * `tracer` - OpenTelemetry tracer for creating spans
    pub fn new(engine: Arc<dyn SimulationEngine>, tracer: T) -> Self {
        Self { engine, tracer }
    }

    /// Run a single scenario with full OpenTelemetry tracing
    ///
    /// # Arguments
    /// * `scenario` - The scenario to simulate
    /// * `config` - Simulation configuration parameters
    ///
    /// # Returns
    /// The simulation results or an error
    ///
    /// # Tracing
    /// Creates spans for validation, execution, and overall orchestration
    pub async fn run_scenario(
        &self,
        scenario: &Scenario,
        config: &SimulationConfig,
    ) -> EngineResult<SimulationResult> {
        // Create parent span for the entire orchestration
        let mut span = self.tracer.start("orchestrator.run_scenario");
        span.set_attribute(KeyValue::new("scenario.id", scenario.id.clone()));
        span.set_attribute(KeyValue::new("scenario.name", scenario.name.clone()));
        span.set_attribute(KeyValue::new("config.solver", config.solver.clone()));

        // Validate scenario with tracing
        let validate_result = {
            let mut validate_span = self.tracer.start("orchestrator.validate");
            validate_span.set_attribute(KeyValue::new("scenario.id", scenario.id.clone()));

            let result = self.engine.validate_scenario(scenario).await;

            if result.is_ok() {
                validate_span.set_attribute(KeyValue::new("validation.status", "success"));
            } else {
                validate_span.set_attribute(KeyValue::new("validation.status", "failure"));
            }
            validate_span.end();
            result
        };

        // Return early if validation fails
        validate_result?;

        // Execute simulation with tracing
        let simulation_result = {
            let mut exec_span = self.tracer.start("orchestrator.execute");
            exec_span.set_attribute(KeyValue::new("scenario.id", scenario.id.clone()));

            let result = self.engine.run_scenario(scenario, config).await;

            if let Ok(ref sim_result) = result {
                exec_span.set_attribute(KeyValue::new(
                    "result.emissions_kg_co2",
                    sim_result.total_emissions_kg_co2,
                ));
                exec_span.set_attribute(KeyValue::new(
                    "result.cost_eur",
                    sim_result.total_cost_eur,
                ));
                exec_span.set_attribute(KeyValue::new(
                    "result.feasible",
                    sim_result.feasible.to_string(),
                ));
                exec_span.set_attribute(KeyValue::new("execution.status", "success"));
            } else {
                exec_span.set_attribute(KeyValue::new("execution.status", "failure"));
            }
            exec_span.end();
            result
        };

        // Set parent span attributes based on final result
        if simulation_result.is_ok() {
            span.set_attribute(KeyValue::new("orchestration.status", "success"));
        } else {
            span.set_attribute(KeyValue::new("orchestration.status", "failure"));
        }
        span.end();

        simulation_result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use decarb_core::{
        CostEstimate, EnergySource, EnergySystem, EngineError, TimeHorizon,
    };
    use opentelemetry::trace::{SpanContext, SpanId, TraceFlags, TraceId, TraceState};
    use std::collections::HashMap;
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::Mutex;

    // Mock tracer for testing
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

        fn start<T>(&self, name: T) -> Self::Span
        where
            T: Into<std::borrow::Cow<'static, str>>,
        {
            MockSpan::new(name.into().to_string(), self.spans.clone())
        }

        fn span_builder<T>(&self, _name: T) -> opentelemetry::trace::SpanBuilder
        where
            T: Into<std::borrow::Cow<'static, str>>,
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
        should_fail_validation: bool,
        should_fail_execution: bool,
    }

    impl SimulationEngine for MockSimulationEngine {
        fn run_scenario(
            &self,
            _scenario: &Scenario,
            _config: &SimulationConfig,
        ) -> Pin<Box<dyn Future<Output = EngineResult<SimulationResult>> + Send + '_>> {
            let should_fail = self.should_fail_execution;
            Box::pin(async move {
                if should_fail {
                    return Err(EngineError::ExecutionError(
                        "Mock execution failure".to_string(),
                    ));
                }
                Ok(SimulationResult {
                    total_emissions_kg_co2: 1234.5,
                    total_cost_eur: 6789.0,
                    feasible: true,
                    metadata: HashMap::new(),
                })
            })
        }

        fn validate_scenario(
            &self,
            _scenario: &Scenario,
        ) -> Pin<Box<dyn Future<Output = EngineResult<()>> + Send + '_>> {
            let should_fail = self.should_fail_validation;
            Box::pin(async move {
                if should_fail {
                    return Err(EngineError::ValidationError(
                        "Mock validation failure".to_string(),
                    ));
                }
                Ok(())
            })
        }

        fn estimate_cost(
            &self,
            _scenario: &Scenario,
            _config: &SimulationConfig,
        ) -> Pin<Box<dyn Future<Output = EngineResult<CostEstimate>> + Send + '_>> {
            Box::pin(async move {
                Ok(CostEstimate {
                    cpu_seconds: 10.0,
                    memory_mb: 100.0,
                    wall_time_seconds: 15.0,
                    metadata: serde_json::json!({}),
                })
            })
        }
    }

    fn create_test_scenario() -> Scenario {
        Scenario {
            id: "test-scenario-001".to_string(),
            name: "Test Scenario".to_string(),
            description: "A test scenario for orchestrator".to_string(),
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
    async fn test_orchestrator_successful_run() {
        let engine = Arc::new(MockSimulationEngine {
            should_fail_validation: false,
            should_fail_execution: false,
        });
        let (tracer, spans_log) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);

        let scenario = create_test_scenario();
        let config = create_test_config();

        let result = orchestrator.run_scenario(&scenario, &config).await;

        assert!(result.is_ok());
        let sim_result = result.unwrap();
        assert_eq!(sim_result.total_emissions_kg_co2, 1234.5);
        assert_eq!(sim_result.total_cost_eur, 6789.0);
        assert!(sim_result.feasible);

        // Verify spans were created and closed
        let spans = spans_log.lock().unwrap();
        assert!(spans.contains(&"start:orchestrator.run_scenario".to_string()));
        assert!(spans.contains(&"start:orchestrator.validate".to_string()));
        assert!(spans.contains(&"end:orchestrator.validate".to_string()));
        assert!(spans.contains(&"start:orchestrator.execute".to_string()));
        assert!(spans.contains(&"end:orchestrator.execute".to_string()));
        assert!(spans.contains(&"end:orchestrator.run_scenario".to_string()));
    }

    #[tokio::test]
    async fn test_orchestrator_validation_failure() {
        let engine = Arc::new(MockSimulationEngine {
            should_fail_validation: true,
            should_fail_execution: false,
        });
        let (tracer, spans_log) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);

        let scenario = create_test_scenario();
        let config = create_test_config();

        let result = orchestrator.run_scenario(&scenario, &config).await;

        assert!(result.is_err());
        match result.unwrap_err() {
            EngineError::ValidationError(msg) => {
                assert_eq!(msg, "Mock validation failure");
            }
            _ => panic!("Expected ValidationError"),
        }

        // Verify validation span was created but execution span was not
        let spans = spans_log.lock().unwrap();
        assert!(spans.contains(&"start:orchestrator.validate".to_string()));
        assert!(spans.contains(&"end:orchestrator.validate".to_string()));
        // Execution should not have been attempted
        assert!(!spans.contains(&"start:orchestrator.execute".to_string()));
    }

    #[tokio::test]
    async fn test_orchestrator_execution_failure() {
        let engine = Arc::new(MockSimulationEngine {
            should_fail_validation: false,
            should_fail_execution: true,
        });
        let (tracer, spans_log) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);

        let scenario = create_test_scenario();
        let config = create_test_config();

        let result = orchestrator.run_scenario(&scenario, &config).await;

        assert!(result.is_err());
        match result.unwrap_err() {
            EngineError::ExecutionError(msg) => {
                assert_eq!(msg, "Mock execution failure");
            }
            _ => panic!("Expected ExecutionError"),
        }

        // Verify both validation and execution spans were created
        let spans = spans_log.lock().unwrap();
        assert!(spans.contains(&"start:orchestrator.validate".to_string()));
        assert!(spans.contains(&"end:orchestrator.validate".to_string()));
        assert!(spans.contains(&"start:orchestrator.execute".to_string()));
        assert!(spans.contains(&"end:orchestrator.execute".to_string()));
    }

    #[tokio::test]
    async fn test_orchestrator_new() {
        let engine = Arc::new(MockSimulationEngine {
            should_fail_validation: false,
            should_fail_execution: false,
        });
        let (tracer, _) = MockTracer::new();
        let _orchestrator = EngineOrchestrator::new(engine, tracer);
        // Just verify construction succeeds
    }
}
