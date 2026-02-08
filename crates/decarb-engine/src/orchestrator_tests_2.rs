        ) -> Pin<Box<dyn Future<Output = EngineResult<()>> + Send + '_>> {
            let should_fail = self.should_fail_validation;
            Box::pin(async move {
                if should_fail {
                    return Err(EngineError::ValidationError(
                        "Mock validation failure".to_string(),
                    ));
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
            id: "test-scenario-001".to_string(),
            name: "Test Scenario".to_string(),
            description: "A test scenario for orchestrator".to_string(),
            time_horizon: TimeHorizon {
                start_year: 2020,
                end_year: 2030,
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
    async fn test_orchestrator_successful_run() {
        let engine = Arc::new(MockSimulationEngine {
            should_fail_validation: false,
            should_fail_execution: false,
        });
        let (tracer, spans_log) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);

        let scenario = create_test_scenario();
        let config = create_test_config();

        let result = orchestrator.run_scenario(&scenario, &config).await;

        assert!(result.is_ok());
        let sim_result = result.unwrap();
        assert_eq!(sim_result.total_emissions_kg_co2, 1234.5);
        assert_eq!(sim_result.total_cost_eur, 6789.0);
        assert!(sim_result.feasible);

        // Verify spans were created and closed
        let spans = spans_log.lock().unwrap();
        assert!(spans.contains(&"start:orchestrator.run_scenario".to_string()));
        assert!(spans.contains(&"start:orchestrator.validate".to_string()));
        assert!(spans.contains(&"end:orchestrator.validate".to_string()));
        assert!(spans.contains(&"start:orchestrator.execute".to_string()));
        assert!(spans.contains(&"end:orchestrator.execute".to_string()));
        assert!(spans.contains(&"end:orchestrator.run_scenario".to_string()));
    }

    #[tokio::test]
    async fn test_orchestrator_validation_failure() {
        let engine = Arc::new(MockSimulationEngine {
            should_fail_validation: true,
            should_fail_execution: false,
        });
        let (tracer, spans_log) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);

        let scenario = create_test_scenario();
        let config = create_test_config();

        let result = orchestrator.run_scenario(&scenario, &config).await;

        assert!(result.is_err());
        match result.unwrap_err() {
            EngineError::ValidationError(msg) => {
                assert_eq!(msg, "Mock validation failure");
            }
            _ => panic!("Expected ValidationError"),
        }

        // Verify validation span was created but execution span was not
        let spans = spans_log.lock().unwrap();
        assert!(spans.contains(&"start:orchestrator.validate".to_string()));
        assert!(spans.contains(&"end:orchestrator.validate".to_string()));
        // Execution should not have been attempted
        assert!(!spans.contains(&"start:orchestrator.execute".to_string()));
    }

    #[tokio::test]
    async fn test_orchestrator_execution_failure() {
        let engine = Arc::new(MockSimulationEngine {
            should_fail_validation: false,
            should_fail_execution: true,
        });
        let (tracer, spans_log) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);

        let scenario = create_test_scenario();
        let config = create_test_config();

        let result = orchestrator.run_scenario(&scenario, &config).await;

        assert!(result.is_err());
        match result.unwrap_err() {
            EngineError::ExecutionError(msg) => {
                assert_eq!(msg, "Mock execution failure");
            }
            _ => panic!("Expected ExecutionError"),
        }

        // Verify both validation and execution spans were created
        let spans = spans_log.lock().unwrap();
        assert!(spans.contains(&"start:orchestrator.validate".to_string()));
        assert!(spans.contains(&"end:orchestrator.validate".to_string()));
        assert!(spans.contains(&"start:orchestrator.execute".to_string()));
        assert!(spans.contains(&"end:orchestrator.execute".to_string()));
    }

    #[tokio::test]
    async fn test_orchestrator_new() {
        let engine = Arc::new(MockSimulationEngine {
            should_fail_validation: false,
            should_fail_execution: false,
        });
        let (tracer, _) = MockTracer::new();
        let _orchestrator = EngineOrchestrator::new(engine, tracer);
        // Just verify construction succeeds
    }
}
