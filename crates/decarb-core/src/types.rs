//! Common types for DecarbPlatform

use serde::{Deserialize, Serialize};

/// Represents a time horizon for simulation (start year, end year, time step in hours)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimeHorizon {
    pub start_year: u32,
    pub end_year: u32,
    pub time_step_hours: u32,
}

/// Configuration for running a simulation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimulationConfig {
    pub solver: String,
    pub optimize_emissions: bool,
    pub optimize_costs: bool,
}

/// Result of a simulation run
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimulationResult {
    pub total_emissions_kg_co2: f64,
    pub total_cost_eur: f64,
    pub feasible: bool,
    pub metadata: std::collections::HashMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_time_horizon_creation() {
        let th = TimeHorizon {
            start_year: 2024,
            end_year: 2030,
            time_step_hours: 1,
        };
        assert_eq!(th.start_year, 2024);
        assert_eq!(th.end_year, 2030);
        assert_eq!(th.time_step_hours, 1);
    }

    #[test]
    fn test_time_horizon_serialization() {
        let th = TimeHorizon {
            start_year: 2024,
            end_year: 2030,
            time_step_hours: 1,
        };
        let json = serde_json::to_string(&th).unwrap();
        let deserialized: TimeHorizon = serde_json::from_str(&json).unwrap();
        assert_eq!(th, deserialized);
    }

    #[test]
    fn test_simulation_config_creation() {
        let config = SimulationConfig {
            solver: "cbc".to_string(),
            optimize_emissions: true,
            optimize_costs: false,
        };
        assert_eq!(config.solver, "cbc");
        assert!(config.optimize_emissions);
        assert!(!config.optimize_costs);
    }

    #[test]
    fn test_simulation_config_serialization() {
        let config = SimulationConfig {
            solver: "glpk".to_string(),
            optimize_emissions: false,
            optimize_costs: true,
        };
        let json = serde_json::to_string(&config).unwrap();
        let deserialized: SimulationConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(config, deserialized);
    }

    #[test]
    fn test_simulation_result_creation() {
        let mut metadata = std::collections::HashMap::new();
        metadata.insert("solver_time_ms".to_string(), "123".to_string());

        let result = SimulationResult {
            total_emissions_kg_co2: 1000.0,
            total_cost_eur: 5000.0,
            feasible: true,
            metadata,
        };

        assert_eq!(result.total_emissions_kg_co2, 1000.0);
        assert_eq!(result.total_cost_eur, 5000.0);
        assert!(result.feasible);
        assert_eq!(
            result.metadata.get("solver_time_ms"),
            Some(&"123".to_string())
        );
    }

    #[test]
    fn test_simulation_result_serialization() {
        let result = SimulationResult {
            total_emissions_kg_co2: 2000.0,
            total_cost_eur: 10000.0,
            feasible: true,
            metadata: std::collections::HashMap::new(),
        };
        let json = serde_json::to_string(&result).unwrap();
        let deserialized: SimulationResult = serde_json::from_str(&json).unwrap();
        assert_eq!(result, deserialized);
    }
}
