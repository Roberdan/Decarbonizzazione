//! Compute backend abstraction for heterogeneous hardware acceleration
//!
//! This module provides a unified interface for running computations on different
//! hardware backends (CPU, CUDA GPU, Metal GPU).

pub mod backend;
pub mod cpu;

#[cfg(feature = "cuda")]
pub mod cuda;

#[cfg(feature = "metal")]
pub mod metal;

// Re-export main types
pub use backend::{BackendCapabilities, BackendType, ComputeBackend, ComputeError};
pub use cpu::CpuBackend;

#[cfg(feature = "cuda")]
pub use cuda::CudaBackend;

#[cfg(feature = "metal")]
pub use metal::MetalBackend;

/// Auto-detect available compute backends at runtime
///
/// Returns the best available backend in order of preference:
/// 1. CUDA (if available and compiled with cuda feature)
/// 2. Metal (if available and compiled with metal feature)
/// 3. CPU (always available)
pub fn detect_backend() -> Box<dyn ComputeBackend> {
    #[cfg(feature = "cuda")]
    {
        if CudaBackend::is_available() {
            return Box::new(CudaBackend::new().expect("CUDA backend initialization failed"));
        }
    }

    #[cfg(feature = "metal")]
    {
        if MetalBackend::is_available() {
            return Box::new(MetalBackend::new().expect("Metal backend initialization failed"));
        }
    }

    // Fallback to CPU
    Box::new(CpuBackend::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_backend_always_returns_some() {
        let backend = detect_backend();
        let caps = backend.capabilities();
        assert!(!caps.name.is_empty());
    }

    #[test]
    fn test_cpu_backend_available() {
        let backend = CpuBackend::new();
        assert!(backend.is_available());
    }
}

