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
    pub(super) scenarios: HashMap<String, Scenario>,
    /// Currently selected scenario name
    pub(super) selected_scenario: Option<String>,
    /// YAML representation of parameters for editing
    pub(super) yaml_params: String,
    /// Current simulation progress
    pub(super) progress: SimulationProgress,
    /// Status message
    pub(super) status_message: String,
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
}

