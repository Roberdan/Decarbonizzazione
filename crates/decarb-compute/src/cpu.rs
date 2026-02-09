//! CPU backend implementation

use crate::backend::{BackendCapabilities, BackendType, ComputeBackend, ComputeError};

/// CPU-based compute backend
///
/// This backend runs all computations on the CPU using standard threading.
/// It's always available and serves as the fallback option.
pub struct CpuBackend {
    initialized: bool,
    num_threads: usize,
}

impl CpuBackend {
    /// Create a new CPU backend
    pub fn new() -> Self {
        let num_threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);

        Self {
            initialized: false,
            num_threads,
        }
    }

    /// Create a CPU backend with a specific number of threads
    pub fn with_threads(num_threads: usize) -> Self {
        Self {
            initialized: false,
            num_threads,
        }
    }
}

impl Default for CpuBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl ComputeBackend for CpuBackend {
    fn capabilities(&self) -> BackendCapabilities {
        // Get system memory info
        let total_memory = if cfg!(target_os = "macos") {
            // On macOS, use sysctl to get physical memory
            // Simplified: assume 16GB for now (could use sysctl crate)
            16 * 1024 * 1024 * 1024
        } else {
            // On Linux, could read /proc/meminfo
            // Simplified: assume 16GB
            16 * 1024 * 1024 * 1024
        };

        BackendCapabilities {
            name: format!("CPU ({} threads)", self.num_threads),
            backend_type: BackendType::Cpu,
            compute_units: self.num_threads,
            total_memory_bytes: total_memory,
            supports_f64: true,
            supports_async: true,
        }
    }

    fn is_available(&self) -> bool {
        // CPU is always available
        true
    }

    fn initialize(&mut self) -> Result<(), ComputeError> {
        if self.initialized {
            return Ok(());
        }
        self.initialized = true;
        Ok(())
    }

    fn shutdown(&mut self) -> Result<(), ComputeError> {
        self.initialized = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cpu_backend_new() {
        let backend = CpuBackend::new();
        assert!(!backend.initialized);
        assert!(backend.num_threads > 0);
    }

    #[test]
    fn test_cpu_backend_always_available() {
        let backend = CpuBackend::new();
        assert!(backend.is_available());
    }

    #[test]
    fn test_cpu_backend_capabilities() {
        let backend = CpuBackend::new();
        let caps = backend.capabilities();

        assert_eq!(caps.backend_type, BackendType::Cpu);
        assert!(caps.compute_units > 0);
        assert!(caps.total_memory_bytes > 0);
        assert!(caps.supports_f64);
        assert!(caps.supports_async);
    }

    #[test]
    fn test_cpu_backend_initialize() {
        let mut backend = CpuBackend::new();
        assert!(!backend.initialized);

        backend.initialize().expect("Initialize should succeed");
        assert!(backend.initialized);

        // Calling again should be idempotent
        backend
            .initialize()
            .expect("Second initialize should succeed");
        assert!(backend.initialized);
    }

    #[test]
    fn test_cpu_backend_shutdown() {
        let mut backend = CpuBackend::new();
        backend.initialize().unwrap();
        assert!(backend.initialized);

        backend.shutdown().expect("Shutdown should succeed");
        assert!(!backend.initialized);
    }

    #[test]
    fn test_cpu_backend_with_threads() {
        let backend = CpuBackend::with_threads(4);
        assert_eq!(backend.num_threads, 4);

        let caps = backend.capabilities();
        assert_eq!(caps.compute_units, 4);
        assert!(caps.name.contains("4 threads"));
    }
}
