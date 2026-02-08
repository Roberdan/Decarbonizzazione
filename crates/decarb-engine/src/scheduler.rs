//! High-level scheduler for managing parallel scenario execution
//!
//! This module provides a scheduler that coordinates parallel execution
//! with resource management and work distribution.

use decarb_core::{EngineResult, Scenario, SimulationConfig, SimulationResult};
use opentelemetry::trace::Tracer;
use rayon::ThreadPoolBuilder;
use std::sync::Arc;

use crate::orchestrator::EngineOrchestrator;
use crate::parallel::ParallelExecutor;

/// Scheduler for managing parallel scenario execution
pub struct ScenarioScheduler<T: Tracer> {
    executor: Arc<ParallelExecutor<T>>,
    thread_pool_size: usize,
}

impl<T: Tracer + Send + Sync + Clone + 'static> ScenarioScheduler<T>
where
    T::Span: Send,
{
    /// Create a new scheduler with default thread pool (num CPUs)
    ///
    /// # Arguments
    /// * `orchestrator` - The orchestrator to use for running scenarios
    pub fn new(orchestrator: EngineOrchestrator<T>) -> Self {
        Self {
            executor: Arc::new(ParallelExecutor::new(orchestrator)),
            thread_pool_size: rayon::current_num_threads(),
        }
    }

    /// Create a new scheduler with custom thread pool size
    ///
    /// # Arguments
    /// * `orchestrator` - The orchestrator to use for running scenarios
    /// * `thread_count` - Number of threads in the pool
    pub fn with_thread_count(orchestrator: EngineOrchestrator<T>, thread_count: usize) -> Self {
        // Configure rayon global thread pool
        ThreadPoolBuilder::new()
            .num_threads(thread_count)
            .build_global()
            .ok(); // Ignore error if already initialized

        Self {
            executor: Arc::new(ParallelExecutor::new(orchestrator)),
            thread_pool_size: thread_count,
        }
    }

    /// Schedule and run multiple scenarios in parallel
    ///
    /// # Arguments
    /// * `scenarios` - Vector of scenarios to run
    /// * `config` - Configuration for all scenarios
    ///
    /// # Returns
    /// Vector of results in the same order as input scenarios
    pub async fn schedule_batch(
        &self,
        scenarios: Vec<Scenario>,
        config: &SimulationConfig,
    ) -> Vec<EngineResult<SimulationResult>> {
        self.executor.batch_run(scenarios, config).await
    }

    /// Get the configured thread pool size
    pub fn thread_pool_size(&self) -> usize {
        self.thread_pool_size
    }
}

