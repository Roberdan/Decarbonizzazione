//! DecarbPlatform Telemetry - OpenTelemetry integration
//!
//! Provides observability through OpenTelemetry traces, metrics, and logs.
//! Automatically falls back to stdout when no collector is available.

pub mod metrics;
pub mod prometheus;
pub mod traces;

use std::error::Error;
use std::fmt;

/// Telemetry error type
#[derive(Debug)]
pub enum TelemetryError {
    /// Failed to initialize tracer provider
    TracerInitError(String),
    /// Failed to initialize meter provider
    MeterInitError(String),
    /// Failed to initialize logger provider
    LoggerInitError(String),
    /// Configuration error
    ConfigError(String),
}

impl fmt::Display for TelemetryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TelemetryError::TracerInitError(msg) => write!(f, "Tracer init error: {}", msg),
            TelemetryError::MeterInitError(msg) => write!(f, "Meter init error: {}", msg),
            TelemetryError::LoggerInitError(msg) => write!(f, "Logger init error: {}", msg),
            TelemetryError::ConfigError(msg) => write!(f, "Config error: {}", msg),
        }
    }
}

impl Error for TelemetryError {}

/// Result type for telemetry operations
pub type TelemetryResult<T> = Result<T, TelemetryError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_telemetry_error_display() {
        let err = TelemetryError::TracerInitError("test error".to_string());
        assert_eq!(err.to_string(), "Tracer init error: test error");
        
        let err = TelemetryError::MeterInitError("meter error".to_string());
        assert_eq!(err.to_string(), "Meter init error: meter error");
    }
}
