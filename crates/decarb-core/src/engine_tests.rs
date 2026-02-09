#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EnergySource, EnergySystem, TimeHorizon};

    /// Mock engine for testing
    struct MockEngine {
        should_fail: bool,
    }

    impl SimulationEngine for MockEngine {
        fn run_scenario(
            &self,
            _scenario: &Scenario,
            _config: &SimulationConfig,
        ) -> Pin<Box<dyn Future<Output = EngineResult<SimulationResult>> + Send + '_>> {
            Box::pin(async move {
                if self.should_fail {
                    return Err(EngineError::ExecutionError("Mock failure".to_string()));
                }

                // Create a mock result
                Ok(SimulationResult {
                    total_emissions_kg_co2: 1000.0,
                    total_cost_eur: 5000.0,
                    feasible: true,
                    metadata: std::collections::HashMap::new(),
                })
            })
        }

        fn validate_scenario(
            &self,
            _scenario: &Scenario,
        ) -> Pin<Box<dyn Future<Output = EngineResult<()>> + Send + '_>> {
            Box::pin(async move {
                if self.should_fail {
                    return Err(EngineError::ValidationError("Mock validation failure".to_string()));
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
                if self.should_fail {
                    return Err(EngineError::CostEstimationError("Mock cost estimation failure".to_string()));
                }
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
            id: "test-scenario".to_string(),
            name: "Test Scenario".to_string(),
            description: "A test scenario".to_string(),
            time_horizon: TimeHorizon {
                start_year: 2020,
                end_year: 2050,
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
    async fn test_mock_engine_run_scenario_success() {
        let engine = MockEngine { should_fail: false };
        let scenario = create_test_scenario();
        let config = create_test_config();

        let result = engine.run_scenario(&scenario, &config).await;
        assert!(result.is_ok());
        
        let sim_result = result.unwrap();
        assert_eq!(sim_result.total_emissions_kg_co2, 1000.0);
        assert_eq!(sim_result.total_cost_eur, 5000.0);
        assert!(sim_result.feasible);
    }

    #[tokio::test]
    async fn test_mock_engine_run_scenario_failure() {
        let engine = MockEngine { should_fail: true };
        let scenario = create_test_scenario();
        let config = create_test_config();

        let result = engine.run_scenario(&scenario, &config).await;
        assert!(result.is_err());
        
        match result.unwrap_err() {
            EngineError::ExecutionError(msg) => assert_eq!(msg, "Mock failure"),
            _ => panic!("Expected ExecutionError"),
        }
    }

    #[tokio::test]
    async fn test_validate_scenario_success() {
        let engine = MockEngine { should_fail: false };
        let scenario = create_test_scenario();

        let result = engine.validate_scenario(&scenario).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_validate_scenario_failure() {
        let engine = MockEngine { should_fail: true };
        let scenario = create_test_scenario();

        let result = engine.validate_scenario(&scenario).await;
        assert!(result.is_err());
        
        match result.unwrap_err() {
            EngineError::ValidationError(msg) => assert_eq!(msg, "Mock validation failure"),
            _ => panic!("Expected ValidationError"),
        }
    }

    #[tokio::test]
    async fn test_estimate_cost_success() {
        let engine = MockEngine { should_fail: false };
        let scenario = create_test_scenario();
        let config = create_test_config();

        let result = engine.estimate_cost(&scenario, &config).await;
        assert!(result.is_ok());
        
        let estimate = result.unwrap();
        assert_eq!(estimate.cpu_seconds, 10.0);
        assert_eq!(estimate.memory_mb, 100.0);
        assert_eq!(estimate.wall_time_seconds, 15.0);
    }

    #[tokio::test]
    async fn test_estimate_cost_failure() {
        let engine = MockEngine { should_fail: true };
        let scenario = create_test_scenario();
        let config = create_test_config();

        let result = engine.estimate_cost(&scenario, &config).await;
        assert!(result.is_err());
        
        match result.unwrap_err() {
            EngineError::CostEstimationError(msg) => assert_eq!(msg, "Mock cost estimation failure"),
            _ => panic!("Expected CostEstimationError"),
        }
    }

    #[test]
    fn test_engine_error_display() {
        let err = EngineError::ValidationError("test error".to_string());
        assert_eq!(err.to_string(), "Validation error: test error");
        
        let err = EngineError::ExecutionError("exec error".to_string());
        assert_eq!(err.to_string(), "Execution error: exec error");
    }
}
