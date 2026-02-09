//! Core compute backend trait and types

use thiserror::Error;

/// Errors that can occur in compute operations
#[derive(Error, Debug)]
pub enum ComputeError {
    #[error("Backend not available: {0}")]
    NotAvailable(String),

    #[error("Initialization failed: {0}")]
    InitializationFailed(String),

    #[error("Execution failed: {0}")]
    ExecutionFailed(String),

    #[error("Unsupported operation: {0}")]
    UnsupportedOperation(String),
}

/// Type of compute backend
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendType {
    /// CPU-only computation
    Cpu,
    /// NVIDIA CUDA GPU
    Cuda,
    /// Apple Metal GPU
    Metal,
}

/// Capabilities and properties of a compute backend
#[derive(Debug, Clone)]
pub struct BackendCapabilities {
    /// Human-readable name of the backend
    pub name: String,
    /// Backend type
    pub backend_type: BackendType,
    /// Number of compute units (CPU cores, GPU SMs, etc.)
    pub compute_units: usize,
    /// Total memory in bytes
    pub total_memory_bytes: u64,
    /// Whether the backend supports double precision
    pub supports_f64: bool,
    /// Whether the backend supports async execution
    pub supports_async: bool,
}

/// Core trait for compute backends
///
/// This trait abstracts over different hardware acceleration platforms,
/// allowing the same code to run on CPU, CUDA, or Metal with minimal changes.
pub trait ComputeBackend: Send + Sync {
    /// Get backend capabilities
    fn capabilities(&self) -> BackendCapabilities;

    /// Check if this backend is available on the current system
    fn is_available(&self) -> bool;

    /// Initialize the backend
    ///
    /// This may involve GPU context creation, driver loading, etc.
    fn initialize(&mut self) -> Result<(), ComputeError>;

    /// Shutdown and cleanup resources
    fn shutdown(&mut self) -> Result<(), ComputeError>;

    /// Get the backend type
    fn backend_type(&self) -> BackendType {
        self.capabilities().backend_type
    }

    /// Get memory usage statistics
    fn memory_usage(&self) -> Result<(u64, u64), ComputeError> {
        // Returns (used_bytes, total_bytes)
        Ok((0, self.capabilities().total_memory_bytes))
    }
}
