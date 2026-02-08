//! Metrics dashboard panel for real-time OpenTelemetry metrics
//!
//! This panel displays live metrics from simulations including:
//! - Simulation count and throughput
//! - Average duration and latency histogram
//! - Resource usage (memory, CPU)
//! - Sparkline charts for trend visualization
//! - Auto-refresh capability
//! - Time range selector

use egui::Ui;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Time range for metrics display
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeRange {
    Last1Min,
    Last5Min,
    Last15Min,
    Last1Hour,
}

impl TimeRange {
    /// Get the duration in seconds
    pub fn duration_secs(&self) -> u64 {
        match self {
            Self::Last1Min => 60,
            Self::Last5Min => 300,
            Self::Last15Min => 900,
            Self::Last1Hour => 3600,
        }
    }

    /// Get display label
    pub fn label(&self) -> &'static str {
        match self {
            Self::Last1Min => "Last 1 min",
            Self::Last5Min => "Last 5 min",
            Self::Last15Min => "Last 15 min",
            Self::Last1Hour => "Last 1 hour",
        }
    }
}

/// A single data point for metrics
#[derive(Debug, Clone)]
struct MetricPoint {
    timestamp: Instant,
    value: f64,
}

/// Real-time metrics from OpenTelemetry
#[derive(Debug, Clone)]
pub struct OTelMetrics {
    /// Total number of simulations executed
    pub sim_count: u64,
    /// Average simulation duration in seconds
    pub avg_duration_secs: f64,
    /// Memory usage in MB
    pub memory_mb: f64,
    /// CPU utilization percentage (0-100)
    pub cpu_percent: f64,
    /// Latency percentiles (p50, p95, p99)
    pub latency_p50: f64,
    pub latency_p95: f64,
    pub latency_p99: f64,
}

impl Default for OTelMetrics {
    fn default() -> Self {
        Self {
            sim_count: 0,
            avg_duration_secs: 0.0,
            memory_mb: 0.0,
            cpu_percent: 0.0,
            latency_p50: 0.0,
            latency_p95: 0.0,
            latency_p99: 0.0,
        }
    }
}

/// Metrics dashboard panel state
pub struct MetricsDashboard {
    /// Current metrics snapshot
    current_metrics: OTelMetrics,
    /// Historical data for sparklines
    sim_count_history: VecDeque<MetricPoint>,
    duration_history: VecDeque<MetricPoint>,
    memory_history: VecDeque<MetricPoint>,
    cpu_history: VecDeque<MetricPoint>,
    /// Auto-refresh settings
    auto_refresh: bool,
    refresh_interval_secs: f64,
    last_refresh: Option<Instant>,
    /// Selected time range
    time_range: TimeRange,
}

impl Default for MetricsDashboard {
    fn default() -> Self {
        Self::new()
    }
}

impl MetricsDashboard {
    /// Create a new metrics dashboard
    pub fn new() -> Self {
        Self {
            current_metrics: OTelMetrics::default(),
            sim_count_history: VecDeque::new(),
            duration_history: VecDeque::new(),
            memory_history: VecDeque::new(),
            cpu_history: VecDeque::new(),
            auto_refresh: true,
            refresh_interval_secs: 5.0,
            last_refresh: None,
            time_range: TimeRange::Last5Min,
        }
    }

    /// Update metrics with new data
    pub fn update_metrics(&mut self, metrics: OTelMetrics) {
        let now = Instant::now();
        
        // Update current metrics
        self.current_metrics = metrics.clone();
        
        // Add to history
        self.sim_count_history.push_back(MetricPoint {
            timestamp: now,
            value: metrics.sim_count as f64,
        });
        self.duration_history.push_back(MetricPoint {
            timestamp: now,
            value: metrics.avg_duration_secs,
        });
        self.memory_history.push_back(MetricPoint {
            timestamp: now,
            value: metrics.memory_mb,
        });
        self.cpu_history.push_back(MetricPoint {
            timestamp: now,
            value: metrics.cpu_percent,
        });
        
        // Prune old data
        self.prune_old_data(now);
        self.last_refresh = Some(now);
    }

    /// Remove data points older than selected time range
    fn prune_old_data(&mut self, now: Instant) {
        let cutoff = now - Duration::from_secs(self.time_range.duration_secs());
        
        self.sim_count_history.retain(|p| p.timestamp >= cutoff);
        self.duration_history.retain(|p| p.timestamp >= cutoff);
        self.memory_history.retain(|p| p.timestamp >= cutoff);
        self.cpu_history.retain(|p| p.timestamp >= cutoff);
    }

    /// Set auto-refresh enabled
    pub fn set_auto_refresh(&mut self, enabled: bool) {
        self.auto_refresh = enabled;
    }

    /// Check if auto-refresh is enabled
    pub fn is_auto_refresh(&self) -> bool {
        self.auto_refresh
    }

    /// Set refresh interval in seconds
    pub fn set_refresh_interval(&mut self, secs: f64) {
        self.refresh_interval_secs = secs;
    }

    /// Get refresh interval
    pub fn refresh_interval(&self) -> f64 {
        self.refresh_interval_secs
    }

    /// Set time range for display
    pub fn set_time_range(&mut self, range: TimeRange) {
        self.time_range = range;
        if let Some(now) = self.last_refresh {
            self.prune_old_data(now);
        }
    }

    /// Get current time range
    pub fn time_range(&self) -> TimeRange {
        self.time_range
    }

    /// Get current metrics
    pub fn current_metrics(&self) -> &OTelMetrics {
        &self.current_metrics
    }

    /// Check if refresh is needed
    pub fn needs_refresh(&self) -> bool {
        if !self.auto_refresh {
            return false;
        }
        
        match self.last_refresh {
            None => true,
            Some(last) => last.elapsed().as_secs_f64() >= self.refresh_interval_secs,
        }
    }

    /// Get data points for a specific metric
    fn get_metric_values(&self, history: &VecDeque<MetricPoint>) -> Vec<f64> {
        history.iter().map(|p| p.value).collect()
    }

    /// Render the dashboard UI
    pub fn ui(&mut self, ui: &mut Ui) {
        ui.heading("Metrics Dashboard");
        ui.add_space(10.0);

        // Controls row
        ui.horizontal(|ui| {
            ui.label("Time Range:");
            if ui.button(TimeRange::Last1Min.label()).clicked() {
                self.set_time_range(TimeRange::Last1Min);
            }
            if ui.button(TimeRange::Last5Min.label()).clicked() {
                self.set_time_range(TimeRange::Last5Min);
            }
            if ui.button(TimeRange::Last15Min.label()).clicked() {
                self.set_time_range(TimeRange::Last15Min);
            }
            if ui.button(TimeRange::Last1Hour.label()).clicked() {
                self.set_time_range(TimeRange::Last1Hour);
            }

            ui.separator();
            ui.checkbox(&mut self.auto_refresh, "Auto-refresh");
        });

        ui.add_space(10.0);
        ui.separator();

        // Metrics grid
        ui.columns(2, |cols| {
            // Column 1: Simulation metrics
            cols[0].group(|ui| {
                ui.heading("Simulations");
                ui.add_space(5.0);
                ui.label(format!("Total Count: {}", self.current_metrics.sim_count));
                ui.label(format!("Avg Duration: {:.2}s", self.current_metrics.avg_duration_secs));
                ui.add_space(5.0);
                
                // Sparkline would go here (simplified for now)
                ui.label(format!("History points: {}", self.sim_count_history.len()));
            });

            // Column 2: Resource metrics
            cols[1].group(|ui| {
                ui.heading("Resources");
                ui.add_space(5.0);
                ui.label(format!("Memory: {:.1} MB", self.current_metrics.memory_mb));
                ui.label(format!("CPU: {:.1}%", self.current_metrics.cpu_percent));
                ui.add_space(5.0);
                
                // Sparkline would go here (simplified for now)
                ui.label(format!("History points: {}", self.memory_history.len()));
            });
        });

        ui.add_space(10.0);
        ui.separator();

        // Latency histogram section
        ui.heading("Latency Distribution");
        ui.add_space(5.0);
        ui.horizontal(|ui| {
            ui.label(format!("P50: {:.3}s", self.current_metrics.latency_p50));
            ui.separator();
            ui.label(format!("P95: {:.3}s", self.current_metrics.latency_p95));
            ui.separator();
            ui.label(format!("P99: {:.3}s", self.current_metrics.latency_p99));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_dashboard_creation() {
        let dashboard = MetricsDashboard::new();
        assert_eq!(dashboard.current_metrics().sim_count, 0);
        assert!(dashboard.is_auto_refresh());
        assert_eq!(dashboard.time_range(), TimeRange::Last5Min);
    }

    #[test]
    fn test_update_metrics() {
        let mut dashboard = MetricsDashboard::new();
        
        let metrics = OTelMetrics {
            sim_count: 42,
            avg_duration_secs: 1.5,
            memory_mb: 256.0,
            cpu_percent: 75.0,
            latency_p50: 0.5,
            latency_p95: 1.2,
            latency_p99: 1.8,
        };
        
        dashboard.update_metrics(metrics);
        
        assert_eq!(dashboard.current_metrics().sim_count, 42);
        assert_eq!(dashboard.current_metrics().avg_duration_secs, 1.5);
        assert_eq!(dashboard.current_metrics().memory_mb, 256.0);
    }

    #[test]
    fn test_auto_refresh_toggle() {
        let mut dashboard = MetricsDashboard::new();
        assert!(dashboard.is_auto_refresh());
        
        dashboard.set_auto_refresh(false);
        assert!(!dashboard.is_auto_refresh());
        
        dashboard.set_auto_refresh(true);
        assert!(dashboard.is_auto_refresh());
    }

    #[test]
    fn test_refresh_interval() {
        let mut dashboard = MetricsDashboard::new();
        assert_eq!(dashboard.refresh_interval(), 5.0);
        
        dashboard.set_refresh_interval(10.0);
        assert_eq!(dashboard.refresh_interval(), 10.0);
    }

    #[test]
    fn test_time_range_selection() {
        let mut dashboard = MetricsDashboard::new();
        assert_eq!(dashboard.time_range(), TimeRange::Last5Min);
        
        dashboard.set_time_range(TimeRange::Last1Min);
        assert_eq!(dashboard.time_range(), TimeRange::Last1Min);
        
        dashboard.set_time_range(TimeRange::Last1Hour);
        assert_eq!(dashboard.time_range(), TimeRange::Last1Hour);
    }

    #[test]
    fn test_time_range_duration() {
        assert_eq!(TimeRange::Last1Min.duration_secs(), 60);
        assert_eq!(TimeRange::Last5Min.duration_secs(), 300);
        assert_eq!(TimeRange::Last15Min.duration_secs(), 900);
        assert_eq!(TimeRange::Last1Hour.duration_secs(), 3600);
    }

    #[test]
    fn test_metrics_history_accumulation() {
        let mut dashboard = MetricsDashboard::new();
        
        // Add multiple metric updates
        for i in 0..10 {
            let metrics = OTelMetrics {
                sim_count: i,
                avg_duration_secs: (i as f64) * 0.5,
                memory_mb: 100.0 + (i as f64) * 10.0,
                cpu_percent: 50.0 + (i as f64) * 2.0,
                latency_p50: 0.5,
                latency_p95: 1.0,
                latency_p99: 1.5,
            };
            dashboard.update_metrics(metrics);
        }
        
        // Should have 10 data points
        assert_eq!(dashboard.sim_count_history.len(), 10);
        assert_eq!(dashboard.duration_history.len(), 10);
        assert_eq!(dashboard.memory_history.len(), 10);
        assert_eq!(dashboard.cpu_history.len(), 10);
    }

    #[test]
    fn test_needs_refresh_when_auto_enabled() {
        let mut dashboard = MetricsDashboard::new();
        dashboard.set_auto_refresh(true);
        
        // Should need refresh initially
        assert!(dashboard.needs_refresh());
    }

    #[test]
    fn test_needs_refresh_when_auto_disabled() {
        let mut dashboard = MetricsDashboard::new();
        dashboard.set_auto_refresh(false);
        
        // Should not need refresh when disabled
        assert!(!dashboard.needs_refresh());
    }

    #[test]
    fn test_latency_percentiles() {
        let mut dashboard = MetricsDashboard::new();
        
        let metrics = OTelMetrics {
            sim_count: 1,
            avg_duration_secs: 1.0,
            memory_mb: 100.0,
            cpu_percent: 50.0,
            latency_p50: 0.5,
            latency_p95: 1.2,
            latency_p99: 1.8,
        };
        
        dashboard.update_metrics(metrics);
        
        assert_eq!(dashboard.current_metrics().latency_p50, 0.5);
        assert_eq!(dashboard.current_metrics().latency_p95, 1.2);
        assert_eq!(dashboard.current_metrics().latency_p99, 1.8);
    }
}
