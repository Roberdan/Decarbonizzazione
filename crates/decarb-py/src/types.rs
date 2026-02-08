//! Python type bindings for DecarbPlatform core types

use decarb_core::{
    EnergySystem, Scenario, SimulationConfig, SimulationResult, TimeHorizon,
};
use pyo3::prelude::*;
use std::collections::HashMap;

/// Python wrapper for TimeHorizon
#[pyclass(name = "TimeHorizon")]
#[derive(Clone)]
pub struct PyTimeHorizon {
    inner: TimeHorizon,
}

#[pymethods]
impl PyTimeHorizon {
    #[new]
    fn new(start_year: u32, end_year: u32, time_step_hours: u32) -> Self {
        Self {
            inner: TimeHorizon {
                start_year,
                end_year,
                time_step_hours,
            },
        }
    }

    #[getter]
    fn start_year(&self) -> u32 {
        self.inner.start_year
    }

    #[getter]
    fn end_year(&self) -> u32 {
        self.inner.end_year
    }

    #[getter]
    fn time_step_hours(&self) -> u32 {
        self.inner.time_step_hours
    }
}

impl PyTimeHorizon {
    pub fn inner(&self) -> &TimeHorizon {
        &self.inner
    }
}

/// Python wrapper for EnergySystem
#[pyclass(name = "EnergySystem")]
#[derive(Clone)]
pub struct PyEnergySystem {
    inner: EnergySystem,
}

#[pymethods]
impl PyEnergySystem {
    #[new]
    fn new(name: String) -> Self {
        Self {
            inner: EnergySystem {
                name,
                sources: vec![],
                emission_factors: vec![],
            },
        }
    }

    #[getter]
    fn name(&self) -> String {
        self.inner.name.clone()
    }
}

impl PyEnergySystem {
    pub fn inner(&self) -> &EnergySystem {
        &self.inner
    }
}

/// Python wrapper for SimulationConfig
#[pyclass(name = "SimulationConfig")]
#[derive(Clone)]
pub struct PySimulationConfig {
    inner: SimulationConfig,
}

#[pymethods]
impl PySimulationConfig {
    #[new]
    #[pyo3(signature = (solver="cbc".to_string(), optimize_emissions=true, optimize_costs=true))]
    fn new(solver: String, optimize_emissions: bool, optimize_costs: bool) -> Self {
        Self {
            inner: SimulationConfig {
                solver,
                optimize_emissions,
                optimize_costs,
            },
        }
    }

    #[getter]
    fn solver(&self) -> String {
        self.inner.solver.clone()
    }

    #[getter]
    fn optimize_emissions(&self) -> bool {
        self.inner.optimize_emissions
    }

    #[getter]
    fn optimize_costs(&self) -> bool {
        self.inner.optimize_costs
    }
}

impl PySimulationConfig {
    pub fn inner(&self) -> &SimulationConfig {
        &self.inner
    }

    pub fn from_rust(config: SimulationConfig) -> Self {
        Self { inner: config }
    }
}

/// Python wrapper for Scenario
#[pyclass(name = "Scenario")]
#[derive(Clone)]
pub struct PyScenario {
    inner: Scenario,
}

#[pymethods]
impl PyScenario {
    #[new]
    fn new(
        id: String,
        name: String,
        description: String,
        time_horizon: PyTimeHorizon,
        energy_system: PyEnergySystem,
        config: PySimulationConfig,
    ) -> Self {
        Self {
            inner: Scenario {
                id,
                name,
                description,
                time_horizon: time_horizon.inner.clone(),
                energy_system: energy_system.inner.clone(),
                config: config.inner.clone(),
            },
        }
    }

    #[getter]
    fn id(&self) -> String {
        self.inner.id.clone()
    }

    #[getter]
    fn name(&self) -> String {
        self.inner.name.clone()
    }

    #[getter]
    fn description(&self) -> String {
        self.inner.description.clone()
    }
}

impl PyScenario {
    pub fn inner(&self) -> &Scenario {
        &self.inner
    }

    pub fn from_rust(scenario: Scenario) -> Self {
        Self { inner: scenario }
    }
}

/// Python wrapper for SimulationResult
#[pyclass(name = "SimulationResult")]
#[derive(Clone)]
pub struct PySimulationResult {
    inner: SimulationResult,
}

#[pymethods]
impl PySimulationResult {
    #[new]
    fn new(
        total_emissions_kg_co2: f64,
        total_cost_eur: f64,
        feasible: bool,
    ) -> Self {
        Self {
            inner: SimulationResult {
                total_emissions_kg_co2,
                total_cost_eur,
                feasible,
                metadata: HashMap::new(),
            },
        }
    }

    #[getter]
    fn total_emissions_kg_co2(&self) -> f64 {
        self.inner.total_emissions_kg_co2
    }

    #[getter]
    fn total_cost_eur(&self) -> f64 {
        self.inner.total_cost_eur
    }

    #[getter]
    fn feasible(&self) -> bool {
        self.inner.feasible
    }

    #[getter]
    fn metadata(&self) -> HashMap<String, String> {
        self.inner.metadata.clone()
    }
}

impl PySimulationResult {
    pub fn from_rust(result: SimulationResult) -> Self {
        Self { inner: result }
    }

    pub fn inner(&self) -> &SimulationResult {
        &self.inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_py_time_horizon() {
        let th = PyTimeHorizon::new(2024, 2030, 8760);
        assert_eq!(th.start_year(), 2024);
        assert_eq!(th.end_year(), 2030);
        assert_eq!(th.time_step_hours(), 8760);
    }

    #[test]
    fn test_py_energy_system() {
        let es = PyEnergySystem::new("TestGrid".to_string());
        assert_eq!(es.name(), "TestGrid");
    }

    #[test]
    fn test_py_simulation_config() {
        let cfg = PySimulationConfig::new("glpk".to_string(), true, false);
        assert_eq!(cfg.solver(), "glpk");
        assert!(cfg.optimize_emissions());
        assert!(!cfg.optimize_costs());
    }

    #[test]
    fn test_py_simulation_result() {
        let result = PySimulationResult::new(1000.0, 5000.0, true);
        assert_eq!(result.total_emissions_kg_co2(), 1000.0);
        assert_eq!(result.total_cost_eur(), 5000.0);
        assert!(result.feasible());
    }
}
