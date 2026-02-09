//! Scenario comparison panel for side-by-side and overlay visualization
//!
//! Provides functionality to compare multiple decarbonization scenarios
//! with diff highlighting and metric comparison tables.

use std::collections::HashMap;

/// View mode for comparison panel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    SideBySide,
    Overlay,
}

/// Data for a single scenario
#[derive(Debug, Clone)]
pub struct ScenarioData {
    name: String,
    emissions: Vec<f64>,
}

impl ScenarioData {
    /// Create new scenario data
    pub fn new(name: &str, emissions: Vec<f64>) -> Self {
        Self {
            name: name.to_string(),
            emissions,
        }
    }

    /// Get scenario name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get emissions data
    pub fn emissions(&self) -> &[f64] {
        &self.emissions
    }
}

/// Comparison panel for visualizing multiple scenarios
pub struct ComparisonPanel {
    scenarios: Vec<ScenarioData>,
    view_mode: ViewMode,
}

impl ComparisonPanel {
    /// Create new comparison panel
    pub fn new() -> Self {
        Self {
            scenarios: Vec::new(),
            view_mode: ViewMode::SideBySide,
        }
    }

    /// Add scenario to comparison
    pub fn add_scenario(&mut self, scenario: ScenarioData) {
        self.scenarios.push(scenario);
    }

    /// Get number of scenarios
    pub fn scenario_count(&self) -> usize {
        self.scenarios.len()
    }

    /// Get current view mode
    pub fn view_mode(&self) -> ViewMode {
        self.view_mode
    }

    /// Set view mode
    pub fn set_view_mode(&mut self, mode: ViewMode) {
        self.view_mode = mode;
    }

    /// Calculate differences between first two scenarios
    pub fn calculate_diffs(&self) -> Vec<f64> {
        if self.scenarios.len() < 2 {
            return Vec::new();
        }

        let scenario_a = &self.scenarios[0];
        let scenario_b = &self.scenarios[1];

        let min_len = scenario_a.emissions.len().min(scenario_b.emissions.len());
        let mut diffs = Vec::with_capacity(min_len);

        for i in 0..min_len {
            diffs.push(scenario_b.emissions[i] - scenario_a.emissions[i]);
        }

        diffs
    }

    /// Get comparison metrics for all scenarios
    pub fn get_comparison_metrics(&self) -> HashMap<String, f64> {
        let mut metrics = HashMap::new();

        if self.scenarios.is_empty() {
            return metrics;
        }

        // Calculate metrics across all scenarios
        let mut all_emissions = Vec::new();
        for scenario in &self.scenarios {
            all_emissions.extend(scenario.emissions.iter());
        }

        if !all_emissions.is_empty() {
            let max = all_emissions
                .iter()
                .cloned()
                .fold(f64::NEG_INFINITY, f64::max);
            let min = all_emissions.iter().cloned().fold(f64::INFINITY, f64::min);
            let sum: f64 = all_emissions.iter().sum();
            let avg = sum / all_emissions.len() as f64;

            metrics.insert("max_emissions".to_string(), max);
            metrics.insert("min_emissions".to_string(), min);
            metrics.insert("avg_emissions".to_string(), avg);
        }

        metrics
    }

    /// Render the comparison panel UI
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Scenario Comparison");

        // View mode selector
        ui.horizontal(|ui| {
            ui.label("View Mode:");
            ui.selectable_value(&mut self.view_mode, ViewMode::SideBySide, "Side-by-Side");
            ui.selectable_value(&mut self.view_mode, ViewMode::Overlay, "Overlay");
        });

        ui.separator();

        // Display scenarios based on view mode
        match self.view_mode {
            ViewMode::SideBySide => self.render_side_by_side(ui),
            ViewMode::Overlay => self.render_overlay(ui),
        }

        // Metrics comparison table
        ui.separator();
        self.render_metrics_table(ui);
    }

    fn render_side_by_side(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for scenario in &self.scenarios {
                ui.vertical(|ui| {
                    ui.label(&scenario.name);
                    ui.label(format!("Points: {}", scenario.emissions.len()));
                });
            }
        });
    }

    fn render_overlay(&self, ui: &mut egui::Ui) {
        ui.label(format!("Overlaying {} scenarios", self.scenarios.len()));
    }

    fn render_metrics_table(&self, ui: &mut egui::Ui) {
        ui.label("Comparison Metrics:");
        let metrics = self.get_comparison_metrics();

        egui::Grid::new("metrics_grid")
            .striped(true)
            .show(ui, |ui| {
                for (key, value) in &metrics {
                    ui.label(key);
                    ui.label(format!("{:.2}", value));
                    ui.end_row();
                }
            });
    }
}

impl Default for ComparisonPanel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scenario_data_creation() {
        let scenario = ScenarioData::new("Test", vec![1.0, 2.0, 3.0]);
        assert_eq!(scenario.name(), "Test");
        assert_eq!(scenario.emissions(), &[1.0, 2.0, 3.0]);
    }

    #[test]
    fn test_view_mode_equality() {
        assert_eq!(ViewMode::SideBySide, ViewMode::SideBySide);
        assert_eq!(ViewMode::Overlay, ViewMode::Overlay);
        assert_ne!(ViewMode::SideBySide, ViewMode::Overlay);
    }
}
