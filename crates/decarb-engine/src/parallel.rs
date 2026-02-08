//! Parallel scenario executor using tokio tasks for concurrency
//!
//! This module provides parallel execution of multiple scenarios using tokio's
//! async task spawning. Each scenario maintains its own
//! OpenTelemetry context for distributed tracing.

use decarb_core::{EngineResult, Scenario, SimulationConfig, SimulationResult};
use opentelemetry::trace::Tracer;
use std::sync::Arc;

use crate::orchestrator::EngineOrchestrator;

/// Parallel scenario executor with tokio tasks
pub struct ParallelExecutor<T: Tracer> {
    orchestrator: Arc<EngineOrchestrator<T>>,
}

impl<T: Tracer + Send + Sync + Clone + 'static> ParallelExecutor<T>
where
    T::Span: Send,
{
    /// Create a new parallel executor
    ///
    /// # Arguments
    /// * `orchestrator` - The orchestrator to use for running individual scenarios
    pub fn new(orchestrator: EngineOrchestrator<T>) -> Self {
        Self {
            orchestrator: Arc::new(orchestrator),
        }
    }

    /// Run multiple scenarios in parallel using tokio tasks
    ///
    /// # Arguments
    /// * `scenarios` - Vector of scenarios to run
    /// * `config` - Simulation configuration (same for all scenarios)
    ///
    /// # Returns
    /// Vector of results in the same order as input scenarios
    ///
    /// # Implementation
    /// Uses tokio::spawn for concurrent execution with proper
    /// OTel context propagation per scenario
    pub async fn batch_run(
        &self,
        scenarios: Vec<Scenario>,
        config: &SimulationConfig,
    ) -> Vec<EngineResult<SimulationResult>> {
        // Clone config for parallel execution
        let config_clone = config.clone();
        let orchestrator = self.orchestrator.clone();

        // Use rayon's parallel iterator with work-stealing
        // We spawn each scenario as a tokio task that runs the async code
        let tasks: Vec<_> = scenarios
            .into_iter()
            .map(|scenario| {
                let orch = orchestrator.clone();
                let cfg = config_clone.clone();
                tokio::spawn(async move {
                    orch.run_scenario(&scenario, &cfg).await
                })
            })
            .collect();

        // Await all tasks in parallel
        let mut results = Vec::with_capacity(tasks.len());
        for task in tasks {
            results.push(task.await.unwrap_or_else(|e| {
                Err(decarb_core::EngineError::ExecutionError(format!(
                    "Task join error: {}",
                    e
                )))
            }));
        }
        results
    }

    /// Get the number of available parallelism
    pub fn thread_count(&self) -> usize {
        // Return available parallelism (number of CPUs)
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    }
}

