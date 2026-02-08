//! Job queue for scenario scheduling with priority and resource tracking

use decarb_core::{Scenario, SimulationConfig};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};
use std::sync::Arc;
use tokio::sync::Mutex;

/// Priority level for jobs
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Low = 0,
    Normal = 1,
    High = 2,
    Critical = 3,
}

/// Resource requirements for a job
#[derive(Debug, Clone)]
pub struct ResourceRequirements {
    pub cpu_cores: usize,
    pub memory_mb: u64,
    pub gpu_required: bool,
}

/// A job in the queue
#[derive(Debug, Clone)]
pub struct Job {
    pub id: String,
    pub scenario: Scenario,
    pub config: SimulationConfig,
    pub priority: Priority,
    pub dependencies: Vec<String>, // IDs of jobs that must complete first
    pub resources: ResourceRequirements,
}

impl Job {
    pub fn new(
        id: String,
        scenario: Scenario,
        config: SimulationConfig,
        priority: Priority,
    ) -> Self {
        Self {
            id,
            scenario,
            config,
            priority,
            dependencies: Vec::new(),
            resources: ResourceRequirements {
                cpu_cores: 1,
                memory_mb: 1024,
                gpu_required: false,
            },
        }
    }

    pub fn with_dependencies(mut self, deps: Vec<String>) -> Self {
        self.dependencies = deps;
        self
    }

    pub fn with_resources(mut self, resources: ResourceRequirements) -> Self {
        self.resources = resources;
        self
    }
}

/// Wrapper for priority queue ordering
struct PriorityJob(Job);

impl PartialEq for PriorityJob {
    fn eq(&self, other: &Self) -> bool {
        self.0.priority == other.0.priority
    }
}

impl Eq for PriorityJob {}

impl PartialOrd for PriorityJob {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PriorityJob {
    fn cmp(&self, other: &Self) -> Ordering {
        // Higher priority first
        self.0.priority.cmp(&other.0.priority)
    }
}

/// Job queue with priority and dependency tracking
pub struct JobQueue {
    queue: Arc<Mutex<BinaryHeap<PriorityJob>>>,
    completed: Arc<Mutex<HashSet<String>>>,
    in_progress: Arc<Mutex<HashSet<String>>>,
}

impl JobQueue {
    /// Create a new empty job queue
    pub fn new() -> Self {
        Self {
            queue: Arc::new(Mutex::new(BinaryHeap::new())),
            completed: Arc::new(Mutex::new(HashSet::new())),
            in_progress: Arc::new(Mutex::new(HashSet::new())),
        }
    }

    /// Submit a job to the queue
    pub async fn submit(&self, job: Job) {
        let mut queue = self.queue.lock().await;
        queue.push(PriorityJob(job));
    }

    /// Get the next available job (respecting dependencies)
    pub async fn next(&self) -> Option<Job> {
        let mut queue = self.queue.lock().await;
        let completed = self.completed.lock().await;
        let mut in_progress = self.in_progress.lock().await;

        // Find first job whose dependencies are satisfied
        let jobs: Vec<_> = queue.drain().collect();
        let mut found_job = None;

        for pjob in jobs.into_iter() {
            let job = pjob.0;
            
            // Check if all dependencies are completed
            let deps_satisfied = job
                .dependencies
                .iter()
                .all(|dep| completed.contains(dep));

            if deps_satisfied && found_job.is_none() {
                // This job is ready to run
                in_progress.insert(job.id.clone());
                found_job = Some(job);
            } else {
                // Put back in queue
                queue.push(PriorityJob(job));
            }
        }

        found_job
    }

    /// Mark a job as completed
    pub async fn complete(&self, job_id: &str) {
        let mut completed = self.completed.lock().await;
        let mut in_progress = self.in_progress.lock().await;
        
        in_progress.remove(job_id);
        completed.insert(job_id.to_string());
    }

    /// Get queue statistics
    pub async fn stats(&self) -> QueueStats {
        let queue = self.queue.lock().await;
        let completed = self.completed.lock().await;
        let in_progress = self.in_progress.lock().await;

        QueueStats {
            queued: queue.len(),
            in_progress: in_progress.len(),
            completed: completed.len(),
        }
    }
}

impl Default for JobQueue {
    fn default() -> Self {
        Self::new()
    }
}

/// Queue statistics
#[derive(Debug, Clone)]
pub struct QueueStats {
    pub queued: usize,
    pub in_progress: usize,
    pub completed: usize,
}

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
