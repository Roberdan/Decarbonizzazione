//! Energy-related domain types

use serde::{Deserialize, Serialize};

/// Types of energy sources in the system
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EnergySource {
    Solar,
    Wind,
    Hydro,
    NaturalGas,
    Coal,
    Nuclear,
    Biomass,
    Geothermal,
    Storage,
}

/// Emission factor for an energy source (kg CO2 per kWh)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmissionFactor {
    pub source: EnergySource,
    pub kg_co2_per_kwh: f64,
}

/// Represents an energy system with multiple sources
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnergySystem {
    pub name: String,
    pub sources: Vec<EnergySource>,
    pub emission_factors: Vec<EmissionFactor>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_energy_source_creation() {
        let source = EnergySource::Solar;
        assert_eq!(source, EnergySource::Solar);
    }

    #[test]
    fn test_energy_source_serialization() {
        let source = EnergySource::Wind;
        let json = serde_json::to_string(&source).unwrap();
        let deserialized: EnergySource = serde_json::from_str(&json).unwrap();
        assert_eq!(source, deserialized);
    }

    #[test]
    fn test_emission_factor_creation() {
        let ef = EmissionFactor {
            source: EnergySource::Coal,
            kg_co2_per_kwh: 0.95,
        };
        assert_eq!(ef.source, EnergySource::Coal);
        assert_eq!(ef.kg_co2_per_kwh, 0.95);
    }

    #[test]
    fn test_emission_factor_serialization() {
        let ef = EmissionFactor {
            source: EnergySource::Solar,
            kg_co2_per_kwh: 0.05,
        };
        let json = serde_json::to_string(&ef).unwrap();
        let deserialized: EmissionFactor = serde_json::from_str(&json).unwrap();
        assert_eq!(ef, deserialized);
    }

    #[test]
    fn test_energy_system_creation() {
        let system = EnergySystem {
            name: "TestGrid".to_string(),
            sources: vec![EnergySource::Solar, EnergySource::Wind],
            emission_factors: vec![
                EmissionFactor {
                    source: EnergySource::Solar,
                    kg_co2_per_kwh: 0.05,
                },
                EmissionFactor {
                    source: EnergySource::Wind,
                    kg_co2_per_kwh: 0.01,
                },
            ],
        };
        assert_eq!(system.name, "TestGrid");
        assert_eq!(system.sources.len(), 2);
        assert_eq!(system.emission_factors.len(), 2);
    }

    #[test]
    fn test_energy_system_serialization() {
        let system = EnergySystem {
            name: "Grid1".to_string(),
            sources: vec![EnergySource::Hydro],
            emission_factors: vec![EmissionFactor {
                source: EnergySource::Hydro,
                kg_co2_per_kwh: 0.02,
            }],
        };
        let json = serde_json::to_string(&system).unwrap();
        let deserialized: EnergySystem = serde_json::from_str(&json).unwrap();
        assert_eq!(system, deserialized);
    }
}
