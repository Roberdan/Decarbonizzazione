//! Tracing configuration and initialization

use crate::{TelemetryError, TelemetryResult};
use opentelemetry::trace::TracerProvider as _;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::trace::{RandomIdGenerator, Sampler, TracerProvider};
use opentelemetry_sdk::Resource;
use std::time::Duration;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// Configuration for the tracer
#[derive(Debug, Clone)]
pub struct TracerConfig {
    /// Service name for traces
    pub service_name: String,
    /// OTLP endpoint (e.g., "http://localhost:4317")
    pub otlp_endpoint: Option<String>,
    /// Sampling ratio (0.0 to 1.0)
    pub sample_ratio: f64,
    /// Timeout for exports
    pub timeout: Duration,
}

impl Default for TracerConfig {
    fn default() -> Self {
        Self {
            service_name: "decarb-platform".to_string(),
            otlp_endpoint: None,
            sample_ratio: 1.0,
            timeout: Duration::from_secs(10),
        }
    }
}

/// Initialize the global tracer provider
///
/// If `otlp_endpoint` is provided, exports to OTLP collector.
/// Otherwise, falls back to stdout.
pub fn init_tracer(config: TracerConfig) -> TelemetryResult<TracerProvider> {
    let resource = Resource::default().merge(&Resource::new(vec![opentelemetry::KeyValue::new(
        opentelemetry_semantic_conventions::resource::SERVICE_NAME,
        config.service_name.clone(),
    )]));

    let tracer_provider = if let Some(endpoint) = config.otlp_endpoint {
        // Try OTLP exporter first
        match opentelemetry_otlp::SpanExporter::builder()
            .with_tonic()
            .with_endpoint(&endpoint)
            .with_timeout(config.timeout)
            .build()
        {
            Ok(exporter) => {
                let provider = TracerProvider::builder()
                    .with_batch_exporter(exporter, opentelemetry_sdk::runtime::Tokio)
                    .with_sampler(Sampler::TraceIdRatioBased(config.sample_ratio))
                    .with_id_generator(RandomIdGenerator::default())
                    .with_resource(resource.clone())
                    .build();

                tracing::info!("Tracer initialized with OTLP endpoint: {}", endpoint);
                provider
            }
            Err(e) => {
                tracing::warn!(
                    "Failed to create OTLP exporter ({}), falling back to stdout",
                    e
                );
                create_stdout_tracer(resource, config.sample_ratio)
            }
        }
    } else {
        tracing::info!("No OTLP endpoint configured, using stdout tracer");
        create_stdout_tracer(resource, config.sample_ratio)
    };

    // Set as global tracer provider
    let tracer = tracer_provider.tracer("decarb-platform");

    // Initialize tracing subscriber
    let telemetry_layer = tracing_opentelemetry::layer().with_tracer(tracer);

    tracing_subscriber::registry()
        .with(telemetry_layer)
        .with(tracing_subscriber::fmt::layer())
        .try_init()
        .map_err(|e| TelemetryError::TracerInitError(e.to_string()))?;

    Ok(tracer_provider)
}

fn create_stdout_tracer(resource: Resource, sample_ratio: f64) -> TracerProvider {
    let exporter = opentelemetry_stdout::SpanExporter::default();

    TracerProvider::builder()
        .with_batch_exporter(exporter, opentelemetry_sdk::runtime::Tokio)
        .with_sampler(Sampler::TraceIdRatioBased(sample_ratio))
        .with_id_generator(RandomIdGenerator::default())
        .with_resource(resource)
        .build()
}

/// Shutdown the global tracer provider gracefully
pub fn shutdown_tracer(provider: TracerProvider) {
    if let Err(e) = provider.shutdown() {
        tracing::error!("Failed to shutdown tracer: {}", e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tracer_config_default() {
        let config = TracerConfig::default();
        assert_eq!(config.service_name, "decarb-platform");
        assert_eq!(config.sample_ratio, 1.0);
        assert!(config.otlp_endpoint.is_none());
    }

    #[test]
    fn test_tracer_config_custom() {
        let config = TracerConfig {
            service_name: "test-service".to_string(),
            otlp_endpoint: Some("http://localhost:4317".to_string()),
            sample_ratio: 0.5,
            timeout: Duration::from_secs(5),
        };

        assert_eq!(config.service_name, "test-service");
        assert_eq!(config.sample_ratio, 0.5);
        assert_eq!(
            config.otlp_endpoint,
            Some("http://localhost:4317".to_string())
        );
    }

    #[test]
    fn test_init_tracer_config() {
        let config = TracerConfig {
            service_name: "test".to_string(),
            otlp_endpoint: Some("http://localhost:4317".to_string()),
            sample_ratio: 0.5,
            timeout: Duration::from_secs(5),
        };

        // Just test that the config is created correctly
        assert_eq!(config.service_name, "test");
        assert_eq!(config.sample_ratio, 0.5);
    }
}
