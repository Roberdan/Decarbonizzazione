//! Panel components for scenario comparison and visualization
//!
//! This module provides panels for comparing multiple scenarios,
//! displaying energy mix charts, and emissions trajectories.

pub mod comparison;
pub mod energy_mix;
pub mod launcher;
pub mod progress;
pub mod metrics_dashboard;

pub use comparison::ComparisonPanel;
pub use energy_mix::EnergyMixChart;
pub use launcher::{LauncherPanel, SimulationProgress};
pub use progress::{ProgressPanel, SimulationMetrics};
pub use metrics_dashboard::{MetricsDashboard, OTelMetrics, TimeRange};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_comparison_panel_creation() {
        let panel = ComparisonPanel::new();
        assert_eq!(panel.scenario_count(), 0);
        assert_eq!(panel.view_mode(), ViewMode::SideBySide);
    }

    #[test]
    fn test_comparison_panel_add_scenario() {
        let mut panel = ComparisonPanel::new();
        let scenario = ScenarioData::new("Scenario A", vec![100.0, 90.0, 80.0]);
        panel.add_scenario(scenario);
        assert_eq!(panel.scenario_count(), 1);
    }

    #[test]
    fn test_comparison_panel_multiple_scenarios() {
        let mut panel = ComparisonPanel::new();
        panel.add_scenario(ScenarioData::new("A", vec![100.0, 90.0]));
        panel.add_scenario(ScenarioData::new("B", vec![110.0, 95.0]));
        assert_eq!(panel.scenario_count(), 2);
    }

    #[test]
    fn test_comparison_panel_view_mode_toggle() {
        let mut panel = ComparisonPanel::new();
        assert_eq!(panel.view_mode(), ViewMode::SideBySide);
        panel.set_view_mode(ViewMode::Overlay);
        assert_eq!(panel.view_mode(), ViewMode::Overlay);
    }

    #[test]
    fn test_comparison_panel_diff_highlighting() {
        let mut panel = ComparisonPanel::new();
        panel.add_scenario(ScenarioData::new("A", vec![100.0, 90.0]));
        panel.add_scenario(ScenarioData::new("B", vec![110.0, 95.0]));
        
        let diffs = panel.calculate_diffs();
        assert_eq!(diffs.len(), 2); // One diff per time point
        assert!((diffs[0] - 10.0).abs() < 0.01); // 110-100 = 10
        assert!((diffs[1] - 5.0).abs() < 0.01);  // 95-90 = 5
    }

    #[test]
    fn test_energy_mix_chart_creation() {
        let chart = EnergyMixChart::new("Energy Mix 2030");
        assert_eq!(chart.title(), "Energy Mix 2030");
        assert_eq!(chart.source_count(), 0);
    }

    #[test]
    fn test_energy_mix_chart_add_sources() {
        let mut chart = EnergyMixChart::new("Mix");
        chart.add_source("Solar", 45.0);
        chart.add_source("Wind", 35.0);
        chart.add_source("Hydro", 20.0);
        assert_eq!(chart.source_count(), 3);
        assert!((chart.total_capacity() - 100.0).abs() < 0.01);
    }

    #[test]
    fn test_energy_mix_chart_percentage_calculation() {
        let mut chart = EnergyMixChart::new("Mix");
        chart.add_source("Solar", 50.0);
        chart.add_source("Wind", 50.0);
        
        let percentages = chart.get_percentages();
        assert_eq!(percentages.len(), 2);
        assert!((percentages[0].1 - 50.0).abs() < 0.01);
        assert!((percentages[1].1 - 50.0).abs() < 0.01);
    }

    #[test]
    fn test_metric_comparison_table() {
        let mut panel = ComparisonPanel::new();
        panel.add_scenario(ScenarioData::new("A", vec![100.0]));
        panel.add_scenario(ScenarioData::new("B", vec![90.0]));
        
        let metrics = panel.get_comparison_metrics();
        assert!(metrics.contains_key("max_emissions"));
        assert!(metrics.contains_key("min_emissions"));
        assert!(metrics.contains_key("avg_emissions"));
    }
}

// Re-export types needed by tests
pub use comparison::{ScenarioData, ViewMode};
