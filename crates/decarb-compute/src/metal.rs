//! Metal GPU backend implementation (feature-gated, macOS only)

use crate::backend::{BackendCapabilities, BackendType, ComputeBackend, ComputeError};

/// Metal GPU compute backend
///
/// This backend uses Apple's Metal API for GPU-accelerated computation.
/// Only available when compiled with the `metal` feature on macOS.
pub struct MetalBackend {
    initialized: bool,
    #[cfg(feature = "metal")]
    device: Option<metal::Device>,
}

impl MetalBackend {
    /// Create a new Metal backend with the default system GPU
    pub fn new() -> Result<Self, ComputeError> {
        #[cfg(feature = "metal")]
        {
            let device = metal::Device::system_default()
                .ok_or_else(|| ComputeError::NotAvailable("No Metal device found".to_string()))?;

            Ok(Self {
                initialized: false,
                device: Some(device),
            })
        }

        #[cfg(not(feature = "metal"))]
        {
            Err(ComputeError::NotAvailable(
                "Metal feature not enabled".to_string(),
            ))
        }
    }

    /// Check if Metal is available on this system
    pub fn is_available() -> bool {
        #[cfg(all(feature = "metal", target_os = "macos"))]
        {
            metal::Device::system_default().is_some()
        }

        #[cfg(not(all(feature = "metal", target_os = "macos")))]
        {
            false
        }
    }
}

impl Default for MetalBackend {
    fn default() -> Self {
        Self::new().expect("Metal backend creation failed")
    }
}

impl ComputeBackend for MetalBackend {
    fn capabilities(&self) -> BackendCapabilities {
        #[cfg(feature = "metal")]
        {
            if let Some(ref device) = self.device {
                let name = device.name().to_string();
                let recommended_max_working_set_size =
                    device.recommended_max_working_set_size();

                BackendCapabilities {
                    name,
                    backend_type: BackendType::Metal,
                    compute_units: 0, // Metal doesn't expose this directly
                    total_memory_bytes: recommended_max_working_set_size,
                    supports_f64: false, // Most Metal GPUs don't support f64
                    supports_async: true,
                }
            } else {
                BackendCapabilities {
                    name: "Metal (not initialized)".to_string(),
                    backend_type: BackendType::Metal,
                    compute_units: 0,
                    total_memory_bytes: 0,
                    supports_f64: false,
                    supports_async: true,
                }
            }
        }

        #[cfg(not(feature = "metal"))]
        {
            BackendCapabilities {
                name: "Metal (feature disabled)".to_string(),
                backend_type: BackendType::Metal,
                compute_units: 0,
                total_memory_bytes: 0,
                supports_f64: false,
                supports_async: false,
            }
        }
    }

    fn is_available(&self) -> bool {
        Self::is_available()
    }

    fn initialize(&mut self) -> Result<(), ComputeError> {
        if self.initialized {
            return Ok(());
        }

        #[cfg(feature = "metal")]
        {
            if self.device.is_none() {
                return Err(ComputeError::InitializationFailed(
                    "No Metal device available".to_string(),
                ));
            }
        }

        self.initialized = true;
        Ok(())
    }

    fn shutdown(&mut self) -> Result<(), ComputeError> {
        #[cfg(feature = "metal")]
        {
            // Metal cleanup happens automatically via Drop
            self.device = None;
        }

        self.initialized = false;
        Ok(())
    }

    fn memory_usage(&self) -> Result<(u64, u64), ComputeError> {
        #[cfg(feature = "metal")]
        {
            if let Some(ref device) = self.device {
                let total = device.recommended_max_working_set_size();
                let used = device.current_allocated_size();
                return Ok((used, total));
            }
        }

        Ok((0, 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(all(feature = "metal", target_os = "macos"))]
    fn test_metal_backend_on_macos() {
        if MetalBackend::is_available() {
            let backend = MetalBackend::new();
            assert!(backend.is_ok());

            let mut backend = backend.unwrap();
            let caps = backend.capabilities();
            assert_eq!(caps.backend_type, BackendType::Metal);
            assert!(!caps.name.is_empty());

            backend.initialize().expect("Initialize should succeed");
            assert!(backend.initialized);
        }
    }

    #[test]
    #[cfg(not(feature = "metal"))]
    fn test_metal_backend_without_feature() {
        let result = MetalBackend::new();
        assert!(result.is_err());
        assert!(!MetalBackend::is_available());
    }
}
