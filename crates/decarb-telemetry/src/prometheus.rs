//! Prometheus metrics exporter
//!
//! Provides an HTTP /metrics endpoint exposing OpenTelemetry metrics in Prometheus format.

use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Router,
};
use opentelemetry::metrics::{Counter, Gauge, Histogram};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Prometheus metrics collector
#[derive(Clone)]
pub struct PrometheusMetrics {
    inner: Arc<RwLock<MetricsState>>,
}

struct MetricsState {
    simulation_duration: Histogram<f64>,
    scenarios_active: Gauge<u64>,
    scenarios_total: Counter<u64>,
    cpu_utilization: Gauge<u64>,
    memory_usage: Gauge<u64>,
}

impl PrometheusMetrics {
    /// Create new Prometheus metrics collector
    pub fn new() -> Self {
        let meter = opentelemetry::global::meter("decarb-platform");
        
        let state = MetricsState {
            simulation_duration: meter
                .f64_histogram("simulation_duration_seconds")
                .with_description("Duration of simulation runs in seconds")
                .build(),
            scenarios_active: meter
                .u64_gauge("scenarios_active")
                .with_description("Number of currently active scenarios")
                .build(),
            scenarios_total: meter
                .u64_counter("scenarios_total")
                .with_description("Total number of scenarios processed")
                .build(),
            cpu_utilization: meter
                .u64_gauge("cpu_utilization_percent")
                .with_description("CPU utilization percentage")
                .build(),
            memory_usage: meter
                .u64_gauge("memory_usage_bytes")
                .with_description("Memory usage in bytes")
                .build(),
        };

        Self {
            inner: Arc::new(RwLock::new(state)),
        }
    }

    /// Record simulation duration
    pub async fn record_simulation_duration(&self, duration_secs: f64) {
        let state = self.inner.read().await;
        state.simulation_duration.record(duration_secs, &[]);
    }

    /// Set number of active scenarios
    pub async fn set_scenarios_active(&self, count: u64) {
        let state = self.inner.read().await;
        state.scenarios_active.record(count, &[]);
    }

    /// Increment total scenarios counter
    pub async fn increment_scenarios_total(&self) {
        let state = self.inner.read().await;
        state.scenarios_total.add(1, &[]);
    }

    /// Set CPU utilization percentage
    pub async fn set_cpu_utilization(&self, percent: u64) {
        let state = self.inner.read().await;
        state.cpu_utilization.record(percent, &[]);
    }

    /// Set memory usage in bytes
    pub async fn set_memory_usage(&self, bytes: u64) {
        let state = self.inner.read().await;
        state.memory_usage.record(bytes, &[]);
    }
}

impl Default for PrometheusMetrics {
    fn default() -> Self {
        Self::new()
    }
}

/// Create Axum router with /metrics endpoint
pub fn create_metrics_router(metrics: PrometheusMetrics) -> Router {
    Router::new()
        .route("/metrics", get(metrics_handler))
        .with_state(metrics)
}

async fn metrics_handler(State(_metrics): State<PrometheusMetrics>) -> impl IntoResponse {
    // For now, return a simple Prometheus-format response
    // In production, this would query the OpenTelemetry metrics and format them
    let response = format!(
        "# HELP simulation_duration_seconds Duration of simulation runs in seconds\n\
         # TYPE simulation_duration_seconds histogram\n\
         # HELP scenarios_active Number of currently active scenarios\n\
         # TYPE scenarios_active gauge\n\
         # HELP scenarios_total Total number of scenarios processed\n\
         # TYPE scenarios_total counter\n\
         # HELP cpu_utilization_percent CPU utilization percentage\n\
         # TYPE cpu_utilization_percent gauge\n\
         # HELP memory_usage_bytes Memory usage in bytes\n\
         # TYPE memory_usage_bytes gauge\n"
    );
    
    (StatusCode::OK, response)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::Request;
    use tower::ServiceExt; // for `oneshot`

    #[tokio::test]
    async fn test_prometheus_metrics_new() {
        let metrics = PrometheusMetrics::new();
        // Should not panic
        assert!(Arc::strong_count(&metrics.inner) >= 1);
    }

    #[tokio::test]
    async fn test_record_simulation_duration() {
        let metrics = PrometheusMetrics::new();
        // Should not panic
        metrics.record_simulation_duration(1.5).await;
        metrics.record_simulation_duration(2.3).await;
    }

    #[tokio::test]
    async fn test_set_scenarios_active() {
        let metrics = PrometheusMetrics::new();
        metrics.set_scenarios_active(5).await;
        metrics.set_scenarios_active(10).await;
    }

    #[tokio::test]
    async fn test_increment_scenarios_total() {
        let metrics = PrometheusMetrics::new();
        metrics.increment_scenarios_total().await;
        metrics.increment_scenarios_total().await;
        metrics.increment_scenarios_total().await;
    }

    #[tokio::test]
    async fn test_set_cpu_utilization() {
        let metrics = PrometheusMetrics::new();
        metrics.set_cpu_utilization(75).await;
    }

    #[tokio::test]
    async fn test_set_memory_usage() {
        let metrics = PrometheusMetrics::new();
        metrics.set_memory_usage(1024 * 1024 * 100).await; // 100 MB
    }

    #[tokio::test]
    async fn test_metrics_endpoint() {
        let metrics = PrometheusMetrics::new();
        let app = create_metrics_router(metrics);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/metrics")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body_str = String::from_utf8(body.to_vec()).unwrap();
        
        // Verify Prometheus format
        assert!(body_str.contains("# HELP simulation_duration_seconds"));
        assert!(body_str.contains("# TYPE simulation_duration_seconds histogram"));
        assert!(body_str.contains("# HELP scenarios_active"));
        assert!(body_str.contains("# TYPE scenarios_active gauge"));
        assert!(body_str.contains("# HELP scenarios_total"));
        assert!(body_str.contains("# TYPE scenarios_total counter"));
        assert!(body_str.contains("# HELP cpu_utilization_percent"));
        assert!(body_str.contains("# TYPE cpu_utilization_percent gauge"));
        assert!(body_str.contains("# HELP memory_usage_bytes"));
        assert!(body_str.contains("# TYPE memory_usage_bytes gauge"));
    }

    #[tokio::test]
    async fn test_metrics_integration() {
        let metrics = PrometheusMetrics::new();
        
        // Simulate some operations
        metrics.record_simulation_duration(1.23).await;
        metrics.set_scenarios_active(3).await;
        metrics.increment_scenarios_total().await;
        metrics.set_cpu_utilization(65).await;
        metrics.set_memory_usage(1024 * 1024 * 50).await;
        
        // Create router and test endpoint
        let app = create_metrics_router(metrics);
        
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/metrics")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }
}
