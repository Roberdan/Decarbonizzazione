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

