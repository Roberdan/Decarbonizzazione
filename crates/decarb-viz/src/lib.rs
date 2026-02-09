//! DecarbPlatform Visualization Application
//!
//! Provides an egui-based GUI for visualizing decarbonization scenarios,
//! energy flows, and optimization results.

pub mod app;
pub mod panels;
pub mod widgets;

pub use app::DecarbApp;
pub use panels::{ComparisonPanel, EnergyMixChart, MetricsDashboard, OTelMetrics, TimeRange};
pub use widgets::TimeSeriesChart;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_creation() {
        // Test that we can create a DecarbApp instance
        let app = DecarbApp::default();
        assert_eq!(app.status_message(), "Ready");
    }

    #[test]
    fn test_app_has_dark_theme() {
        // Verify dark theme is configured
        let app = DecarbApp::default();
        assert!(app.uses_dark_theme());
    }
}
