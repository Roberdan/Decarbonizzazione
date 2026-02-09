//! DecarbPlatform Core - Domain types and simulation traits

pub mod energy;
pub mod engine;
pub mod scenario;
pub mod types;

// Re-export commonly used types
pub use energy::{EmissionFactor, EnergySource, EnergySystem};
pub use engine::{CostEstimate, EngineError, EngineResult, SimulationEngine};
pub use scenario::Scenario;
pub use types::{SimulationConfig, SimulationResult, TimeHorizon};
