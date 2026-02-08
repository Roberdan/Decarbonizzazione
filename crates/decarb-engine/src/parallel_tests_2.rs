            Box::pin(async move { Ok(()) })
        }

        fn estimate_cost(
            &self,
            _scenario: &Scenario,
            _config: &SimulationConfig,
        ) -> Pin<Box<dyn Future<Output = EngineResult<CostEstimate>> + Send + '_>> {
            Box::pin(async move {
                Ok(CostEstimate {
                    cpu_seconds: 1.0,
                    memory_mb: 100.0,
                    wall_time_seconds: 2.0,
                    metadata: serde_json::json!({}),
                })
            })
        }
    }

    fn create_test_scenario(id: &str) -> Scenario {
        Scenario {
            id: id.to_string(),
            name: format!("Test Scenario {}", id),
            description: "A test scenario for parallel execution".to_string(),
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
    async fn test_parallel_executor_new() {
        let engine = Arc::new(MockSimulationEngine { delay_ms: 10 });
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let _executor = ParallelExecutor::new(orchestrator);
        // Just verify construction succeeds
    }

    #[tokio::test]
    async fn test_parallel_executor_thread_count() {
        let engine = Arc::new(MockSimulationEngine { delay_ms: 10 });
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let executor = ParallelExecutor::new(orchestrator);

        let thread_count = executor.thread_count();
        assert!(thread_count > 0, "Thread pool should have at least 1 thread");
        // Typically equals num_cpus::get() but we don't enforce exact value
    }

    #[tokio::test]
    async fn test_parallel_batch_run_single_scenario() {
        let engine = Arc::new(MockSimulationEngine { delay_ms: 10 });
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let executor = ParallelExecutor::new(orchestrator);

        let scenarios = vec![create_test_scenario("scenario-001")];
        let config = create_test_config();

        let results = executor.batch_run(scenarios, &config).await;

        assert_eq!(results.len(), 1, "Should return one result");
        assert!(results[0].is_ok(), "Result should be successful");
    }

    #[tokio::test]
    async fn test_parallel_batch_run_multiple_scenarios() {
        let engine = Arc::new(MockSimulationEngine { delay_ms: 50 });
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let executor = ParallelExecutor::new(orchestrator);

        let scenarios = vec![
            create_test_scenario("scenario-001"),
            create_test_scenario("scenario-002"),
            create_test_scenario("scenario-003"),
            create_test_scenario("scenario-004"),
        ];
        let config = create_test_config();

        let start = std::time::Instant::now();
        let results = executor.batch_run(scenarios.clone(), &config).await;
        let elapsed = start.elapsed();

        assert_eq!(
            results.len(),
            4,
            "Should return four results in same order"
        );
        for (i, result) in results.iter().enumerate() {
            assert!(result.is_ok(), "Result {} should be successful", i);
        }

        // Verify parallel execution: should take less than serial execution
        // Serial would be 4 * 50ms = 200ms, parallel should be ~50-100ms
        assert!(
            elapsed.as_millis() < 180,
            "Parallel execution should be faster than serial, took {}ms",
            elapsed.as_millis()
        );
    }

    #[tokio::test]
    async fn test_parallel_batch_run_preserves_order() {
        let engine = Arc::new(MockSimulationEngine { delay_ms: 10 });
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let executor = ParallelExecutor::new(orchestrator);

        let scenarios = vec![
            create_test_scenario("scenario-A"),
            create_test_scenario("scenario-B"),
            create_test_scenario("scenario-C"),
        ];
        let config = create_test_config();

        let results = executor.batch_run(scenarios.clone(), &config).await;

        assert_eq!(results.len(), 3);
        for (i, result) in results.iter().enumerate() {
            assert!(result.is_ok());
            let sim_result = result.as_ref().unwrap();
            let scenario_id = sim_result
                .metadata
                .get("scenario_id")
                .map(|s| s.as_str())
                .unwrap_or("");
            assert_eq!(scenario_id, scenarios[i].id, "Order should be preserved");
        }
    }

    #[tokio::test]
    async fn test_parallel_batch_run_empty_scenarios() {
        let engine = Arc::new(MockSimulationEngine { delay_ms: 10 });
        let (tracer, _) = MockTracer::new();
        let orchestrator = EngineOrchestrator::new(engine, tracer);
        let executor = ParallelExecutor::new(orchestrator);

        let scenarios: Vec<Scenario> = vec![];
        let config = create_test_config();

        let results = executor.batch_run(scenarios, &config).await;

        assert_eq!(results.len(), 0, "Empty input should return empty results");
    }
}
