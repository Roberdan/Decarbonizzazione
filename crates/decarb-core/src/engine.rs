//! SimulationEngine trait and related types for DecarbPlatform

use crate::{Scenario, SimulationConfig, SimulationResult};
use std::future::Future;
use std::pin::Pin;

/// Error type for simulation engine operations
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum EngineError {
    /// Scenario validation failed
    ValidationError(String),
    /// Simulation execution failed
    ExecutionError(String),
    /// Cost estimation failed
    CostEstimationError(String),
    /// Invalid configuration
    InvalidConfig(String),
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EngineError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            EngineError::ExecutionError(msg) => write!(f, "Execution error: {}", msg),
            EngineError::CostEstimationError(msg) => write!(f, "Cost estimation error: {}", msg),
            EngineError::InvalidConfig(msg) => write!(f, "Invalid config: {}", msg),
        }
    }
}

impl std::error::Error for EngineError {}

/// Result type for simulation engine operations
pub type EngineResult<T> = Result<T, EngineError>;

/// Cost estimate for a simulation scenario
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CostEstimate {
    /// Estimated computational cost in CPU seconds
    pub cpu_seconds: f64,
    /// Estimated memory usage in MB
    pub memory_mb: f64,
    /// Estimated wall-clock time in seconds
    pub wall_time_seconds: f64,
    /// Additional metadata
    pub metadata: serde_json::Value,
}

/// Trait for simulation engines that can execute decarbonization scenarios
/// 
/// All methods are async to support both local and distributed execution.
/// Implementations can be Python-based (OEMOF), Rust-native, or cloud-based.
pub trait SimulationEngine: Send + Sync {
    /// Run a simulation scenario and return results
    /// 
    /// # Arguments
    /// * `scenario` - The scenario to simulate
    /// * `config` - Simulation configuration parameters
    /// 
    /// # Returns
    /// A future that resolves to the simulation results or an error
    fn run_scenario(
        &self,
        scenario: &Scenario,
        config: &SimulationConfig,
    ) -> Pin<Box<dyn Future<Output = EngineResult<SimulationResult>> + Send + '_>>;

    /// Validate a scenario without running the full simulation
    /// 
    /// # Arguments
    /// * `scenario` - The scenario to validate
    /// 
    /// # Returns
    /// A future that resolves to Ok(()) if valid, or an error describing validation issues
    fn validate_scenario(
        &self,
        scenario: &Scenario,
    ) -> Pin<Box<dyn Future<Output = EngineResult<()>> + Send + '_>>;

    /// Estimate the computational cost of running a scenario
    /// 
    /// # Arguments
    /// * `scenario` - The scenario to estimate
    /// * `config` - Simulation configuration parameters
    /// 
    /// # Returns
    /// A future that resolves to cost estimates or an error
    fn estimate_cost(
        &self,
        scenario: &Scenario,
        config: &SimulationConfig,
    ) -> Pin<Box<dyn Future<Output = EngineResult<CostEstimate>> + Send + '_>>;
}

