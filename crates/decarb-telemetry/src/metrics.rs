//! Metrics configuration and initialization

use crate::{TelemetryError, TelemetryResult};
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::metrics::{PeriodicReader, SdkMeterProvider};
use opentelemetry_sdk::Resource;
use std::time::Duration;

/// Configuration for the meter provider
#[derive(Debug, Clone)]
pub struct MeterConfig {
    /// Service name for metrics
    pub service_name: String,
    /// OTLP endpoint (e.g., "http://localhost:4317")
    pub otlp_endpoint: Option<String>,
    /// Export interval
    pub export_interval: Duration,
    /// Timeout for exports
    pub timeout: Duration,
}

impl Default for MeterConfig {
    fn default() -> Self {
        Self {
            service_name: "decarb-platform".to_string(),
            otlp_endpoint: None,
            export_interval: Duration::from_secs(30),
            timeout: Duration::from_secs(10),
        }
    }
}

/// Initialize the global meter provider
///
/// If `otlp_endpoint` is provided, exports to OTLP collector.
/// Otherwise, falls back to stdout.
pub fn init_meter(config: MeterConfig) -> TelemetryResult<SdkMeterProvider> {
    let resource = Resource::default().merge(&Resource::new(vec![opentelemetry::KeyValue::new(
        opentelemetry_semantic_conventions::resource::SERVICE_NAME,
        config.service_name.clone(),
    )]));

    let meter_provider = if let Some(endpoint) = config.otlp_endpoint {
        // Try OTLP exporter first
        match opentelemetry_otlp::MetricExporter::builder()
            .with_tonic()
            .with_endpoint(&endpoint)
            .with_timeout(config.timeout)
            .build()
        {
            Ok(exporter) => {
                let reader = PeriodicReader::builder(exporter, opentelemetry_sdk::runtime::Tokio)
                    .with_interval(config.export_interval)
                    .build();

                let provider = SdkMeterProvider::builder()
                    .with_reader(reader)
                    .with_resource(resource.clone())
                    .build();

                tracing::info!(
                    "Meter provider initialized with OTLP endpoint: {}",
                    endpoint
                );
                provider
            }
            Err(e) => {
                tracing::warn!(
                    "Failed to create OTLP metric exporter ({}), falling back to stdout",
                    e
                );
                create_stdout_meter(resource, config.export_interval)
            }
        }
    } else {
        tracing::info!("No OTLP endpoint configured for metrics, using stdout");
        create_stdout_meter(resource, config.export_interval)
    };

    // Set as global meter provider
    opentelemetry::global::set_meter_provider(meter_provider.clone());

    Ok(meter_provider)
}

fn create_stdout_meter(resource: Resource, interval: Duration) -> SdkMeterProvider {
    let exporter = opentelemetry_stdout::MetricExporter::default();
    let reader = PeriodicReader::builder(exporter, opentelemetry_sdk::runtime::Tokio)
        .with_interval(interval)
        .build();

    SdkMeterProvider::builder()
        .with_reader(reader)
        .with_resource(resource)
        .build()
}

/// Shutdown the meter provider gracefully
pub fn shutdown_meter(provider: SdkMeterProvider) -> TelemetryResult<()> {
    provider
        .shutdown()
        .map_err(|e| TelemetryError::MeterInitError(e.to_string()))
}

/// Helper to create a counter metric
pub fn create_counter(
    name: impl Into<String>,
    description: impl Into<String>,
) -> opentelemetry::metrics::Counter<u64> {
    let meter = opentelemetry::global::meter("decarb-platform");
    meter
        .u64_counter(name.into())
        .with_description(description.into())
        .build()
}

/// Helper to create a histogram metric
pub fn create_histogram(
    name: impl Into<String>,
    description: impl Into<String>,
) -> opentelemetry::metrics::Histogram<f64> {
    let meter = opentelemetry::global::meter("decarb-platform");
    meter
        .f64_histogram(name.into())
        .with_description(description.into())
        .build()
}

/// Helper to create a gauge metric
pub fn create_gauge(
    name: impl Into<String>,
    description: impl Into<String>,
) -> opentelemetry::metrics::Gauge<u64> {
    let meter = opentelemetry::global::meter("decarb-platform");
    meter
        .u64_gauge(name.into())
        .with_description(description.into())
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meter_config_default() {
        let config = MeterConfig::default();
        assert_eq!(config.service_name, "decarb-platform");
        assert_eq!(config.export_interval, Duration::from_secs(30));
        assert!(config.otlp_endpoint.is_none());
    }

    #[test]
    fn test_meter_config_custom() {
        let config = MeterConfig {
            service_name: "test-service".to_string(),
            otlp_endpoint: Some("http://localhost:4317".to_string()),
            export_interval: Duration::from_secs(60),
            timeout: Duration::from_secs(5),
        };

        assert_eq!(config.service_name, "test-service");
        assert_eq!(config.export_interval, Duration::from_secs(60));
        assert_eq!(
            config.otlp_endpoint,
            Some("http://localhost:4317".to_string())
        );
    }

    #[test]
    fn test_metric_creation_config() {
        // Test that we can create metric configs without actually initializing
        let config = MeterConfig {
            service_name: "test".to_string(),
            otlp_endpoint: None,
            export_interval: Duration::from_secs(10),
            timeout: Duration::from_secs(5),
        };

        assert_eq!(config.service_name, "test");
        assert_eq!(config.export_interval, Duration::from_secs(10));
    }
}
