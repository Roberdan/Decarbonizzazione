//! DecarbPlatform Engine - Orchestration and execution layer
//!
//! This crate provides the orchestration layer for running decarbonization
//! simulations with OpenTelemetry tracing support.

pub mod orchestrator;

// Re-export main types
pub use orchestrator::EngineOrchestrator;
