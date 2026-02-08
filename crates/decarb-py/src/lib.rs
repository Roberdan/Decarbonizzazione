//! DecarbPlatform PyO3 Bindings
//!
//! This crate provides Python bindings for DecarbPlatform Rust types
//! using PyO3, bridging Rust and Python simulation engines.

pub mod bridge;
pub mod types;

use pyo3::prelude::*;

/// Python module initialization
#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Register Rust types
    m.add_class::<types::PyScenario>()?;
    m.add_class::<types::PySimulationConfig>()?;
    m.add_class::<types::PySimulationResult>()?;
    m.add_class::<types::PyTimeHorizon>()?;
    m.add_class::<types::PyEnergySystem>()?;
    
    // Register bridge
    m.add_class::<bridge::RustSimulationEngine>()?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_module_compiles() {
        // Just verify it compiles
        assert!(true);
    }
}
