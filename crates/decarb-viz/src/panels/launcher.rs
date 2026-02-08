//! Simulation launcher panel for DecarbPlatform
//!
//! This panel provides a UI for launching simulations with:
//! - Scenario selector
//! - Parameter override form (YAML inline edit)
//! - Run button that calls decarb-engine
//! - Progress bar with live OTel metrics

use decarb_core::{Scenario, SimulationConfig, SimulationResult};
use egui::Ui;
use std::collections::HashMap;

/// Progress state for simulation execution
#[derive(Debug, Clone, PartialEq)]
pub enum SimulationProgress {
    /// Not running
    Idle,
    /// Running with percentage complete (0.0 to 1.0)
    Running(f64),
    /// Completed successfully with result
    Completed(SimulationResult),
    /// Failed with error message
    Failed(String),
}

/// Simulation launcher panel state
pub struct LauncherPanel {
    /// Available scenarios (name -> scenario mapping)
    scenarios: HashMap<String, Scenario>,
    /// Currently selected scenario name
    selected_scenario: Option<String>,
    /// YAML representation of parameters for editing
    yaml_params: String,
    /// Current simulation progress
    progress: SimulationProgress,
    /// Status message
    status_message: String,
}

impl Default for LauncherPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl LauncherPanel {
    /// Create a new launcher panel
    pub fn new() -> Self {
        Self {
            scenarios: HashMap::new(),
            selected_scenario: None,
            yaml_params: String::new(),
            progress: SimulationProgress::Idle,
            status_message: "Ready".to_string(),
        }
    }

    /// Add a scenario to the available scenarios
    pub fn add_scenario(&mut self, scenario: Scenario) {
        let name = scenario.name.clone();
        self.scenarios.insert(name, scenario);
    }

    /// Get the number of available scenarios
    pub fn scenario_count(&self) -> usize {
        self.scenarios.len()
    }

    /// Get the currently selected scenario name
    pub fn selected_scenario(&self) -> Option<&str> {
        self.selected_scenario.as_deref()
    }

    /// Select a scenario by name
    pub fn select_scenario(&mut self, name: &str) -> Result<(), String> {
        if !self.scenarios.contains_key(name) {
            return Err(format!("Scenario '{}' not found", name));
        }
        self.selected_scenario = Some(name.to_string());
        
        // Update YAML params with selected scenario's config
        if let Some(scenario) = self.scenarios.get(name) {
            self.yaml_params = self.scenario_to_yaml(scenario);
        }
        
        Ok(())
    }

    /// Convert scenario config to YAML string
    fn scenario_to_yaml(&self, scenario: &Scenario) -> String {
        format!(
            "solver: {}\noptimize_emissions: {}\noptimize_costs: {}",
            scenario.config.solver,
            scenario.config.optimize_emissions,
            scenario.config.optimize_costs
        )
    }

    /// Parse YAML params back to SimulationConfig
    fn yaml_to_config(&self, yaml: &str) -> Result<SimulationConfig, String> {
        let mut solver = "cbc".to_string();
        let mut optimize_emissions = true;
        let mut optimize_costs = true;

        for line in yaml.lines() {
            let parts: Vec<&str> = line.split(':').map(|s| s.trim()).collect();
            if parts.len() != 2 {
                continue;
            }
            match parts[0] {
                "solver" => solver = parts[1].to_string(),
                "optimize_emissions" => {
                    optimize_emissions = parts[1].parse().map_err(|_| {
                        format!("Invalid boolean for optimize_emissions: {}", parts[1])
                    })?
                }
                "optimize_costs" => {
                    optimize_costs = parts[1].parse().map_err(|_| {
                        format!("Invalid boolean for optimize_costs: {}", parts[1])
                    })?
                }
                _ => {}
            }
        }

        Ok(SimulationConfig {
            solver,
            optimize_emissions,
            optimize_costs,
        })
    }

    /// Get the current YAML parameters
    pub fn yaml_params(&self) -> &str {
        &self.yaml_params
    }

    /// Set YAML parameters
    pub fn set_yaml_params(&mut self, yaml: String) {
        self.yaml_params = yaml;
    }

    /// Get the current simulation progress
    pub fn progress(&self) -> &SimulationProgress {
        &self.progress
    }

    /// Start a simulation run
    /// This is a mock implementation - in real usage would call decarb-engine
    pub fn start_simulation(&mut self) -> Result<(), String> {
        let scenario_name = self
            .selected_scenario
            .as_ref()
            .ok_or("No scenario selected")?;

        let _scenario = self
            .scenarios
            .get(scenario_name)
            .ok_or("Selected scenario not found")?;

        // Validate YAML params can be parsed
        let _config = self.yaml_to_config(&self.yaml_params)?;

        self.progress = SimulationProgress::Running(0.0);
        self.status_message = format!("Running simulation: {}", scenario_name);

        Ok(())
    }

    /// Update simulation progress (mock implementation)
    pub fn update_progress(&mut self, percentage: f64) {
        if let SimulationProgress::Running(_) = self.progress {
            self.progress = SimulationProgress::Running(percentage.clamp(0.0, 1.0));
        }
    }

    /// Complete simulation with result (mock implementation)
    pub fn complete_simulation(&mut self, result: SimulationResult) {
        self.progress = SimulationProgress::Completed(result);
        self.status_message = "Simulation completed successfully".to_string();
    }

    /// Fail simulation with error message
    pub fn fail_simulation(&mut self, error: String) {
        self.progress = SimulationProgress::Failed(error.clone());
        self.status_message = format!("Simulation failed: {}", error);
    }

    /// Reset to idle state
    pub fn reset(&mut self) {
        self.progress = SimulationProgress::Idle;
        self.status_message = "Ready".to_string();
    }

    /// Get the status message
    pub fn status_message(&self) -> &str {
        &self.status_message
    }

    /// Render the launcher panel UI
    pub fn ui(&mut self, ui: &mut Ui) {
        ui.heading("Simulation Launcher");
        ui.add_space(10.0);

        // Scenario selector
        ui.horizontal(|ui| {
            ui.label("Select Scenario:");
            
            // Collect scenario names to avoid borrow checker issues
            let scenario_names: Vec<String> = self.scenarios.keys().cloned().collect();
            let selected_text = self.selected_scenario.as_deref().unwrap_or("-- Select --");
            
            egui::ComboBox::from_id_source("scenario_selector")
                .selected_text(selected_text)
                .show_ui(ui, |ui| {
                    for name in scenario_names {
                        let is_selected = self.selected_scenario.as_deref() == Some(name.as_str());
                        if ui.selectable_label(is_selected, &name).clicked() {
                            let _ = self.select_scenario(&name);
                        }
                    }
                });
        });

        ui.add_space(10.0);

        // YAML parameter editor
        ui.label("Parameters (YAML):");
        ui.add(
            egui::TextEdit::multiline(&mut self.yaml_params)
                .desired_rows(5)
                .desired_width(f32::INFINITY)
                .code_editor(),
        );

        ui.add_space(10.0);

        // Run button
        ui.horizontal(|ui| {
            let can_run = self.selected_scenario.is_some()
                && matches!(self.progress, SimulationProgress::Idle);

            if ui
                .add_enabled(can_run, egui::Button::new("▶ Run Simulation"))
                .clicked()
            {
                if let Err(e) = self.start_simulation() {
                    self.fail_simulation(e);
                }
            }

            if ui.button("Reset").clicked() {
                self.reset();
            }
        });

        ui.add_space(10.0);

        // Progress indicator
        match &self.progress {
            SimulationProgress::Idle => {
                ui.label("Status: Idle");
            }
            SimulationProgress::Running(progress) => {
                ui.label(format!("Status: Running ({:.0}%)", progress * 100.0));
                ui.add(egui::ProgressBar::new(*progress as f32).show_percentage());
            }
            SimulationProgress::Completed(result) => {
                ui.label("Status: Completed");
                ui.separator();
                ui.label(format!(
                    "Total Emissions: {:.2} kg CO2",
                    result.total_emissions_kg_co2
                ));
                ui.label(format!("Total Cost: {:.2} EUR", result.total_cost_eur));
                ui.label(format!("Feasible: {}", result.feasible));
            }
            SimulationProgress::Failed(error) => {
                ui.colored_label(egui::Color32::RED, format!("Status: Failed - {}", error));
            }
        }

        ui.add_space(10.0);
        ui.separator();
        ui.label(format!("Message: {}", self.status_message));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use decarb_core::{TimeHorizon, EnergySystem, EnergySource};

    fn create_test_scenario(name: &str) -> Scenario {
        Scenario {
            id: format!("test-{}", name),
            name: name.to_string(),
            description: "Test scenario".to_string(),
            time_horizon: TimeHorizon {
                start_year: 2020,
                end_year: 2050,
                time_step_hours: 8760,
            },
            energy_system: EnergySystem {
                name: "TestGrid".to_string(),
                sources: vec![EnergySource::Solar],
                emission_factors: vec![],
            },
            config: SimulationConfig {
                solver: "cbc".to_string(),
                optimize_emissions: true,
                optimize_costs: false,
            },
        }
    }

    #[test]
    fn test_launcher_creation() {
        let launcher = LauncherPanel::new();
        assert_eq!(launcher.scenario_count(), 0);
        assert_eq!(launcher.selected_scenario(), None);
        assert_eq!(launcher.status_message(), "Ready");
        assert!(matches!(launcher.progress(), SimulationProgress::Idle));
    }

    #[test]
    fn test_add_scenario() {
        let mut launcher = LauncherPanel::new();
        launcher.add_scenario(create_test_scenario("Scenario A"));
        assert_eq!(launcher.scenario_count(), 1);

        launcher.add_scenario(create_test_scenario("Scenario B"));
        assert_eq!(launcher.scenario_count(), 2);
    }

    #[test]
    fn test_select_scenario() {
        let mut launcher = LauncherPanel::new();
        launcher.add_scenario(create_test_scenario("Test"));

        let result = launcher.select_scenario("Test");
        assert!(result.is_ok());
        assert_eq!(launcher.selected_scenario(), Some("Test"));
    }

    #[test]
    fn test_select_nonexistent_scenario() {
        let mut launcher = LauncherPanel::new();
        let result = launcher.select_scenario("Nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_yaml_params_update_on_select() {
        let mut launcher = LauncherPanel::new();
        launcher.add_scenario(create_test_scenario("Test"));
        launcher.select_scenario("Test").unwrap();

        let yaml = launcher.yaml_params();
        assert!(yaml.contains("solver: cbc"));
        assert!(yaml.contains("optimize_emissions: true"));
        assert!(yaml.contains("optimize_costs: false"));
    }

    #[test]
    fn test_yaml_to_config_parsing() {
        let launcher = LauncherPanel::new();
        let yaml = "solver: glpk\noptimize_emissions: false\noptimize_costs: true";
        let config = launcher.yaml_to_config(yaml).unwrap();

        assert_eq!(config.solver, "glpk");
        assert!(!config.optimize_emissions);
        assert!(config.optimize_costs);
    }

    #[test]
    fn test_start_simulation_without_selection() {
        let mut launcher = LauncherPanel::new();
        let result = launcher.start_simulation();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("No scenario selected"));
    }

    #[test]
    fn test_start_simulation_success() {
        let mut launcher = LauncherPanel::new();
        launcher.add_scenario(create_test_scenario("Test"));
        launcher.select_scenario("Test").unwrap();

        let result = launcher.start_simulation();
        assert!(result.is_ok());
        assert!(matches!(
            launcher.progress(),
            SimulationProgress::Running(_)
        ));
    }

    #[test]
    fn test_progress_update() {
        let mut launcher = LauncherPanel::new();
        launcher.add_scenario(create_test_scenario("Test"));
        launcher.select_scenario("Test").unwrap();
        launcher.start_simulation().unwrap();

        launcher.update_progress(0.5);
        if let SimulationProgress::Running(p) = launcher.progress() {
            assert_eq!(*p, 0.5);
        } else {
            panic!("Expected Running state");
        }
    }

    #[test]
    fn test_complete_simulation() {
        let mut launcher = LauncherPanel::new();
        launcher.add_scenario(create_test_scenario("Test"));
        launcher.select_scenario("Test").unwrap();
        launcher.start_simulation().unwrap();

        let result = SimulationResult {
            total_emissions_kg_co2: 1000.0,
            total_cost_eur: 5000.0,
            feasible: true,
            metadata: HashMap::new(),
        };

        launcher.complete_simulation(result);
        assert!(matches!(
            launcher.progress(),
            SimulationProgress::Completed(_)
        ));
    }

    #[test]
    fn test_fail_simulation() {
        let mut launcher = LauncherPanel::new();
        launcher.add_scenario(create_test_scenario("Test"));
        launcher.select_scenario("Test").unwrap();
        launcher.start_simulation().unwrap();

        launcher.fail_simulation("Test error".to_string());
        assert!(matches!(
            launcher.progress(),
            SimulationProgress::Failed(_)
        ));
    }

    #[test]
    fn test_reset() {
        let mut launcher = LauncherPanel::new();
        launcher.add_scenario(create_test_scenario("Test"));
        launcher.select_scenario("Test").unwrap();
        launcher.start_simulation().unwrap();

        launcher.reset();
        assert!(matches!(launcher.progress(), SimulationProgress::Idle));
        assert_eq!(launcher.status_message(), "Ready");
    }
}
