#[cfg(test)]
mod tests {
    use super::*;
    use decarb_core::{EnergySource, EnergySystem, TimeHorizon};

    fn create_test_scenario(id: &str) -> Scenario {
        Scenario {
            id: id.to_string(),
            name: format!("Test {}", id),
            description: "Test scenario".to_string(),
            time_horizon: TimeHorizon {
                start_year: 2020,
                end_year: 2030,
                time_step_hours: 8760,
            },
            energy_system: EnergySystem {
                name: "Test".to_string(),
                sources: vec![EnergySource::Solar],
                emission_factors: vec![],
            },
            config: SimulationConfig {
                solver: "test".to_string(),
                optimize_emissions: true,
                optimize_costs: false,
            },
        }
    }

    #[tokio::test]
    async fn test_job_queue_new() {
        let queue = JobQueue::new();
        let stats = queue.stats().await;
        assert_eq!(stats.queued, 0);
        assert_eq!(stats.in_progress, 0);
        assert_eq!(stats.completed, 0);
    }

    #[tokio::test]
    async fn test_job_submit_and_next() {
        let queue = JobQueue::new();
        let job = Job::new(
            "job1".to_string(),
            create_test_scenario("s1"),
            SimulationConfig {
                solver: "test".to_string(),
                optimize_emissions: true,
                optimize_costs: false,
            },
            Priority::Normal,
        );

        queue.submit(job.clone()).await;

        let stats = queue.stats().await;
        assert_eq!(stats.queued, 1);

        let next_job = queue.next().await;
        assert!(next_job.is_some());
        assert_eq!(next_job.unwrap().id, "job1");
    }

    #[tokio::test]
    async fn test_job_priority_ordering() {
        let queue = JobQueue::new();

        // Submit jobs in reverse priority order
        for (id, priority) in [
            ("low", Priority::Low),
            ("high", Priority::High),
            ("normal", Priority::Normal),
        ] {
            let job = Job::new(
                id.to_string(),
                create_test_scenario(id),
                SimulationConfig {
                    solver: "test".to_string(),
                    optimize_emissions: true,
                    optimize_costs: false,
                },
                priority,
            );
            queue.submit(job).await;
        }

        // Should get highest priority first
        let job1 = queue.next().await.unwrap();
        assert_eq!(job1.id, "high");

        let job2 = queue.next().await.unwrap();
        assert_eq!(job2.id, "normal");

        let job3 = queue.next().await.unwrap();
        assert_eq!(job3.id, "low");
    }

    #[tokio::test]
    async fn test_job_dependencies() {
        let queue = JobQueue::new();

        // Job B depends on Job A
        let job_a = Job::new(
            "A".to_string(),
            create_test_scenario("A"),
            SimulationConfig {
                solver: "test".to_string(),
                optimize_emissions: true,
                optimize_costs: false,
            },
            Priority::Normal,
        );

        let job_b = Job::new(
            "B".to_string(),
            create_test_scenario("B"),
            SimulationConfig {
                solver: "test".to_string(),
                optimize_emissions: true,
                optimize_costs: false,
            },
            Priority::High, // Higher priority but depends on A
        )
        .with_dependencies(vec!["A".to_string()]);

        queue.submit(job_b).await;
        queue.submit(job_a).await;

        // Should get A first even though B has higher priority
        let first = queue.next().await.unwrap();
        assert_eq!(first.id, "A");

        // B should not be available yet
        let second = queue.next().await;
        assert!(second.is_none());

        // Complete A
        queue.complete("A").await;

        // Now B should be available
        let third = queue.next().await.unwrap();
        assert_eq!(third.id, "B");
    }

    #[tokio::test]
    async fn test_job_completion_tracking() {
        let queue = JobQueue::new();
        let job = Job::new(
            "job1".to_string(),
            create_test_scenario("s1"),
            SimulationConfig {
                solver: "test".to_string(),
                optimize_emissions: true,
                optimize_costs: false,
            },
            Priority::Normal,
        );

        queue.submit(job).await;
        let job = queue.next().await.unwrap();

        let stats = queue.stats().await;
        assert_eq!(stats.in_progress, 1);
        assert_eq!(stats.completed, 0);

        queue.complete(&job.id).await;

        let stats = queue.stats().await;
        assert_eq!(stats.in_progress, 0);
        assert_eq!(stats.completed, 1);
    }
}
