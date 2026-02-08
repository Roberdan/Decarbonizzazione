//! Bridge between Rust SimulationEngine trait and Python OemofEngine class

use decarb_core::{EngineResult, Scenario, SimulationConfig, SimulationEngine, SimulationResult, CostEstimate};
use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::future::Future;
use std::pin::Pin;

use crate::types::{PyScenario, PySimulationConfig};

/// Rust wrapper that calls Python OemofEngine
pub struct PythonEngineAdapter {
    py_engine: Py<PyAny>,
}

impl PythonEngineAdapter {
    /// Create a new adapter wrapping a Python engine instance
    pub fn new(py_engine: Py<PyAny>) -> Self {
        Self { py_engine }
    }
}

impl SimulationEngine for PythonEngineAdapter {
    fn run_scenario(
        &self,
        scenario: &Scenario,
        config: &SimulationConfig,
    ) -> Pin<Box<dyn Future<Output = EngineResult<SimulationResult>> + Send + '_>> {
        // Clone data before moving into async block to avoid lifetime issues
        let scenario = scenario.clone();
        let config = config.clone();
        
        Box::pin(async move {
            Python::with_gil(|py| {
                // Convert Rust types to Python
                let py_scenario = PyScenario::from_rust(scenario);
                let py_config = PySimulationConfig::from_rust(config);

                // Call Python method
                let result = self
                    .py_engine
                    .call_method1(py, "run_scenario", (py_scenario, py_config))
                    .map_err(|e| {
                        decarb_core::EngineError::ExecutionError(format!(
                            "Python engine error: {}",
                            e
                        ))
                    })?;

                // Extract result fields
                let total_emissions: f64 = result
                    .getattr(py, "total_emissions_kg_co2")
                    .and_then(|v| v.extract(py))
                    .map_err(|e| {
                        decarb_core::EngineError::ExecutionError(format!(
                            "Failed to extract emissions: {}",
                            e
                        ))
                    })?;

                let total_cost: f64 = result
                    .getattr(py, "total_cost_eur")
                    .and_then(|v| v.extract(py))
                    .map_err(|e| {
                        decarb_core::EngineError::ExecutionError(format!(
                            "Failed to extract cost: {}",
                            e
                        ))
                    })?;

                let feasible: bool = result
                    .getattr(py, "feasible")
                    .and_then(|v| v.extract(py))
                    .map_err(|e| {
                        decarb_core::EngineError::ExecutionError(format!(
                            "Failed to extract feasible: {}",
                            e
                        ))
                    })?;

                let metadata: std::collections::HashMap<String, String> = result
                    .getattr(py, "metadata")
                    .and_then(|v| v.extract(py))
                    .unwrap_or_default();

                Ok(SimulationResult {
                    total_emissions_kg_co2: total_emissions,
                    total_cost_eur: total_cost,
                    feasible,
                    metadata,
                })
            })
        })
    }

    fn validate_scenario(
        &self,
        scenario: &Scenario,
    ) -> Pin<Box<dyn Future<Output = EngineResult<()>> + Send + '_>> {
        // Clone data before moving into async block
        let scenario = scenario.clone();
        
        Box::pin(async move {
            Python::with_gil(|py| {
                let py_scenario = PyScenario::from_rust(scenario);

                let is_valid: bool = self
                    .py_engine
                    .call_method1(py, "validate_scenario", (py_scenario,))
                    .and_then(|v| v.extract(py))
                    .map_err(|e| {
                        decarb_core::EngineError::ValidationError(format!(
                            "Python validation error: {}",
                            e
                        ))
                    })?;

                if is_valid {
                    Ok(())
                } else {
                    Err(decarb_core::EngineError::ValidationError(
                        "Scenario validation failed".to_string(),
                    ))
                }
            })
        })
    }

    fn estimate_cost(
        &self,
        scenario: &Scenario,
        config: &SimulationConfig,
    ) -> Pin<Box<dyn Future<Output = EngineResult<CostEstimate>> + Send + '_>> {
        // Clone data before moving into async block
        let scenario = scenario.clone();
        let config = config.clone();
        
        Box::pin(async move {
            Python::with_gil(|py| {
                let py_scenario = PyScenario::from_rust(scenario);
                let py_config = PySimulationConfig::from_rust(config);

                let result = self
                    .py_engine
                    .call_method1(py, "estimate_cost", (py_scenario, py_config))
                    .map_err(|e| {
                        decarb_core::EngineError::CostEstimationError(format!(
                            "Python cost estimation error: {}",
                            e
                        ))
                    })?;

                // Extract dictionary values
                let dict = result.downcast_bound::<PyDict>(py).map_err(|e| {
                    decarb_core::EngineError::CostEstimationError(format!(
                        "Expected dict, got: {}",
                        e
                    ))
                })?;

                let cpu_seconds: f64 = dict
                    .get_item("cpu_seconds")
                    .map_err(|e| {
                        decarb_core::EngineError::CostEstimationError(format!(
                            "Missing cpu_seconds: {}",
                            e
                        ))
                    })?
                    .ok_or_else(|| {
                        decarb_core::EngineError::CostEstimationError(
                            "cpu_seconds is None".to_string(),
                        )
                    })?
                    .extract()
                    .map_err(|e| {
                        decarb_core::EngineError::CostEstimationError(format!(
                            "Failed to extract cpu_seconds: {}",
                            e
                        ))
                    })?;

                let memory_mb: f64 = dict
                    .get_item("memory_mb")
                    .map_err(|e| {
                        decarb_core::EngineError::CostEstimationError(format!(
                            "Missing memory_mb: {}",
                            e
                        ))
                    })?
                    .ok_or_else(|| {
                        decarb_core::EngineError::CostEstimationError(
                            "memory_mb is None".to_string(),
                        )
                    })?
                    .extract()
                    .map_err(|e| {
                        decarb_core::EngineError::CostEstimationError(format!(
                            "Failed to extract memory_mb: {}",
                            e
                        ))
                    })?;

                let wall_time_seconds: f64 = dict
                    .get_item("wall_time_seconds")
                    .map_err(|e| {
                        decarb_core::EngineError::CostEstimationError(format!(
                            "Missing wall_time_seconds: {}",
                            e
                        ))
                    })?
                    .ok_or_else(|| {
                        decarb_core::EngineError::CostEstimationError(
                            "wall_time_seconds is None".to_string(),
                        )
                    })?
                    .extract()
                    .map_err(|e| {
                        decarb_core::EngineError::CostEstimationError(format!(
                            "Failed to extract wall_time_seconds: {}",
                            e
                        ))
                    })?;

                Ok(CostEstimate {
                    cpu_seconds,
                    memory_mb,
                    wall_time_seconds,
                    metadata: serde_json::json!({}),
                })
            })
        })
    }
}

/// Rust simulation engine exposed to Python
#[pyclass(name = "RustSimulationEngine")]
pub struct RustSimulationEngine {
    // Placeholder - in real implementation would hold actual Rust engine
}

#[pymethods]
impl RustSimulationEngine {
    #[new]
    fn new() -> Self {
        Self {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rust_engine_creation() {
        let _engine = RustSimulationEngine::new();
        // Just verify it compiles and creates
    }
}
