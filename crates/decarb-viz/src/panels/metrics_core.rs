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
pub(super) struct MetricPoint {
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
    pub(super) current_metrics: OTelMetrics,
    /// Historical data for sparklines
    pub(super) sim_count_history: VecDeque<MetricPoint>,
    pub(super) duration_history: VecDeque<MetricPoint>,
    pub(super) memory_history: VecDeque<MetricPoint>,
    pub(super) cpu_history: VecDeque<MetricPoint>,
    /// Auto-refresh settings
    pub(super) auto_refresh: bool,
    refresh_interval_secs: f64,
    pub(super) last_refresh: Option<Instant>,
    /// Selected time range
    pub(super) time_range: TimeRange,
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
}

