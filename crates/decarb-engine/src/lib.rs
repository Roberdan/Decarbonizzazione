//! DecarbPlatform Engine - Orchestration and execution layer
//!
//! This crate provides the orchestration layer for running decarbonization
//! simulations with OpenTelemetry tracing support.

pub mod job_queue;
pub mod orchestrator;
pub mod parallel;
pub mod scheduler;

// Re-export main types
pub use job_queue::{Job, JobQueue, Priority, QueueStats, ResourceRequirements};
pub use orchestrator::EngineOrchestrator;
pub use parallel::ParallelExecutor;
pub use scheduler::ScenarioScheduler;
