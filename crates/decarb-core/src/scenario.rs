//! Scenario definition for decarbonization simulations

use crate::energy::EnergySystem;
use crate::types::{SimulationConfig, TimeHorizon};
use serde::{Deserialize, Serialize};

/// A complete scenario for decarbonization simulation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scenario {
    pub id: String,
    pub name: String,
    pub description: String,
    pub time_horizon: TimeHorizon,
    pub energy_system: EnergySystem,
    pub config: SimulationConfig,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::energy::{EmissionFactor, EnergySource};

    #[test]
    fn test_scenario_creation() {
        let scenario = Scenario {
            id: "scenario-001".to_string(),
            name: "Base Case".to_string(),
            description: "Baseline scenario".to_string(),
            time_horizon: TimeHorizon {
                start_year: 2024,
                end_year: 2030,
                time_step_hours: 1,
            },
            energy_system: EnergySystem {
                name: "TestGrid".to_string(),
                sources: vec![EnergySource::Solar],
                emission_factors: vec![EmissionFactor {
                    source: EnergySource::Solar,
                    kg_co2_per_kwh: 0.05,
                }],
            },
            config: SimulationConfig {
                solver: "cbc".to_string(),
                optimize_emissions: true,
                optimize_costs: true,
            },
        };

        assert_eq!(scenario.id, "scenario-001");
        assert_eq!(scenario.name, "Base Case");
        assert_eq!(scenario.time_horizon.start_year, 2024);
    }

    #[test]
    fn test_scenario_serialization() {
        let scenario = Scenario {
            id: "s1".to_string(),
            name: "Test".to_string(),
            description: "Test scenario".to_string(),
            time_horizon: TimeHorizon {
                start_year: 2025,
                end_year: 2035,
                time_step_hours: 24,
            },
            energy_system: EnergySystem {
                name: "Grid".to_string(),
                sources: vec![],
                emission_factors: vec![],
            },
            config: SimulationConfig {
                solver: "glpk".to_string(),
                optimize_emissions: false,
                optimize_costs: true,
            },
        };

        let json = serde_json::to_string(&scenario).unwrap();
        let deserialized: Scenario = serde_json::from_str(&json).unwrap();
        assert_eq!(scenario, deserialized);
    }
}
