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
