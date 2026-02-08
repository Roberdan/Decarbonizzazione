//! Progress indicator panel for simulation execution
//!
//! This panel displays real-time progress information for running simulations,
//! including progress bars, metrics updates, and status messages.

use decarb_core::SimulationResult;
use egui::Ui;
use std::time::Instant;

/// Real-time metrics for a running simulation
#[derive(Debug, Clone, PartialEq)]
pub struct SimulationMetrics {
    /// Current iteration number
    pub iteration: u64,
    /// Total iterations
    pub total_iterations: u64,
    /// Elapsed time since start
    pub elapsed_seconds: f64,
    /// Estimated time remaining in seconds
    pub estimated_remaining_seconds: f64,
    /// Current memory usage in MB
    pub memory_mb: f64,
    /// CPU utilization percentage (0-100)
    pub cpu_percent: f64,
}

impl Default for SimulationMetrics {
    fn default() -> Self {
        Self {
            iteration: 0,
            total_iterations: 100,
            elapsed_seconds: 0.0,
            estimated_remaining_seconds: 0.0,
            memory_mb: 0.0,
            cpu_percent: 0.0,
        }
    }
}

impl SimulationMetrics {
    /// Calculate progress as a percentage (0.0 to 1.0)
    pub fn progress(&self) -> f64 {
        if self.total_iterations == 0 {
            return 0.0;
        }
        (self.iteration as f64 / self.total_iterations as f64).clamp(0.0, 1.0)
    }

    /// Check if simulation is complete
    pub fn is_complete(&self) -> bool {
        self.iteration >= self.total_iterations
    }
}

/// Progress panel state
pub struct ProgressPanel {
    /// Scenario name being simulated
    scenario_name: String,
    /// Start time of simulation
    start_time: Option<Instant>,
    /// Current metrics
    metrics: SimulationMetrics,
    /// Whether simulation is running
    is_running: bool,
    /// Final result if completed
    result: Option<SimulationResult>,
    /// Error message if failed
    error: Option<String>,
}

impl Default for ProgressPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl ProgressPanel {
    /// Create a new progress panel
    pub fn new() -> Self {
        Self {
            scenario_name: String::new(),
            start_time: None,
            metrics: SimulationMetrics::default(),
            is_running: false,
            result: None,
            error: None,
        }
    }

    /// Start tracking a new simulation
    pub fn start(&mut self, scenario_name: String, total_iterations: u64) {
        self.scenario_name = scenario_name;
        self.start_time = Some(Instant::now());
        self.metrics = SimulationMetrics {
            iteration: 0,
            total_iterations,
            elapsed_seconds: 0.0,
            estimated_remaining_seconds: 0.0,
            memory_mb: 0.0,
            cpu_percent: 0.0,
        };
        self.is_running = true;
        self.result = None;
        self.error = None;
    }

    /// Update metrics during simulation
    pub fn update_metrics(&mut self, metrics: SimulationMetrics) {
        if let Some(start) = self.start_time {
            self.metrics = metrics;
            self.metrics.elapsed_seconds = start.elapsed().as_secs_f64();
        }
    }

    /// Complete the simulation with result
    pub fn complete(&mut self, result: SimulationResult) {
        self.is_running = false;
        self.result = Some(result);
    }

    /// Fail the simulation with error
    pub fn fail(&mut self, error: String) {
        self.is_running = false;
        self.error = Some(error);
    }

    /// Reset the panel
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Check if currently running
    pub fn is_running(&self) -> bool {
        self.is_running
    }

    /// Get the current metrics
    pub fn metrics(&self) -> &SimulationMetrics {
        &self.metrics
    }

    /// Get the result if completed
    pub fn result(&self) -> Option<&SimulationResult> {
        self.result.as_ref()
    }

    /// Get the error if failed
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Render the progress panel UI
    pub fn ui(&mut self, ui: &mut Ui) {
        ui.heading("Simulation Progress");
        ui.add_space(10.0);

        if !self.is_running && self.result.is_none() && self.error.is_none() {
            ui.label("No simulation running");
            return;
        }

        // Scenario name
        ui.label(format!("Scenario: {}", self.scenario_name));
        ui.add_space(5.0);

        if self.is_running {
            // Progress bar
            let progress = self.metrics.progress();
            ui.label(format!(
                "Progress: {}/{} iterations ({:.1}%)",
                self.metrics.iteration,
                self.metrics.total_iterations,
                progress * 100.0
            ));
            ui.add(egui::ProgressBar::new(progress as f32).show_percentage());
            ui.add_space(10.0);

            // Time information
            ui.horizontal(|ui| {
                ui.label(format!("Elapsed: {:.1}s", self.metrics.elapsed_seconds));
                ui.separator();
                ui.label(format!(
                    "Remaining: ~{:.1}s",
                    self.metrics.estimated_remaining_seconds
                ));
            });
            ui.add_space(5.0);

            // Resource usage
            ui.separator();
            ui.label("Resource Usage:");
            ui.horizontal(|ui| {
                ui.label(format!("Memory: {:.1} MB", self.metrics.memory_mb));
                ui.separator();
                ui.label(format!("CPU: {:.1}%", self.metrics.cpu_percent));
            });
        } else if let Some(result) = &self.result {
            // Completed successfully
            ui.colored_label(egui::Color32::GREEN, "✓ Simulation Completed");
            ui.add_space(10.0);
            ui.separator();
            ui.label("Results:");
            ui.label(format!(
                "Total Emissions: {:.2} kg CO2",
                result.total_emissions_kg_co2
            ));
            ui.label(format!("Total Cost: {:.2} EUR", result.total_cost_eur));
            ui.label(format!("Feasible: {}", result.feasible));
            
            if !result.metadata.is_empty() {
                ui.add_space(5.0);
                ui.label("Metadata:");
                for (key, value) in &result.metadata {
                    ui.label(format!("  {}: {}", key, value));
                }
            }
        } else if let Some(error) = &self.error {
            // Failed
            ui.colored_label(egui::Color32::RED, format!("✗ Simulation Failed: {}", error));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_progress_panel_creation() {
        let panel = ProgressPanel::new();
        assert!(!panel.is_running());
        assert!(panel.result().is_none());
        assert!(panel.error().is_none());
    }

    #[test]
    fn test_start_simulation() {
        let mut panel = ProgressPanel::new();
        panel.start("Test Scenario".to_string(), 100);
        
        assert!(panel.is_running());
        assert_eq!(panel.metrics().total_iterations, 100);
        assert_eq!(panel.metrics().iteration, 0);
    }

    #[test]
    fn test_update_metrics() {
        let mut panel = ProgressPanel::new();
        panel.start("Test".to_string(), 100);
        
        let metrics = SimulationMetrics {
            iteration: 50,
            total_iterations: 100,
            elapsed_seconds: 10.0,
            estimated_remaining_seconds: 10.0,
            memory_mb: 256.0,
            cpu_percent: 75.0,
        };
        
        panel.update_metrics(metrics);
        assert_eq!(panel.metrics().iteration, 50);
        assert_eq!(panel.metrics().memory_mb, 256.0);
        assert_eq!(panel.metrics().cpu_percent, 75.0);
    }

    #[test]
    fn test_complete_simulation() {
        let mut panel = ProgressPanel::new();
        panel.start("Test".to_string(), 100);
        
        let result = SimulationResult {
            total_emissions_kg_co2: 1000.0,
            total_cost_eur: 5000.0,
            feasible: true,
            metadata: HashMap::new(),
        };
        
        panel.complete(result);
        assert!(!panel.is_running());
        assert!(panel.result().is_some());
    }

    #[test]
    fn test_fail_simulation() {
        let mut panel = ProgressPanel::new();
        panel.start("Test".to_string(), 100);
        
        panel.fail("Test error".to_string());
        assert!(!panel.is_running());
        assert_eq!(panel.error(), Some("Test error"));
    }

    #[test]
    fn test_reset() {
        let mut panel = ProgressPanel::new();
        panel.start("Test".to_string(), 100);
        panel.fail("Error".to_string());
        
        panel.reset();
        assert!(!panel.is_running());
        assert!(panel.result().is_none());
        assert!(panel.error().is_none());
    }

    #[test]
    fn test_metrics_progress_calculation() {
        let metrics = SimulationMetrics {
            iteration: 25,
            total_iterations: 100,
            elapsed_seconds: 5.0,
            estimated_remaining_seconds: 15.0,
            memory_mb: 128.0,
            cpu_percent: 50.0,
        };
        
        assert_eq!(metrics.progress(), 0.25);
        assert!(!metrics.is_complete());
    }

    #[test]
    fn test_metrics_is_complete() {
        let metrics = SimulationMetrics {
            iteration: 100,
            total_iterations: 100,
            elapsed_seconds: 20.0,
            estimated_remaining_seconds: 0.0,
            memory_mb: 128.0,
            cpu_percent: 50.0,
        };
        
        assert_eq!(metrics.progress(), 1.0);
        assert!(metrics.is_complete());
    }

    #[test]
    fn test_metrics_progress_clamping() {
        let metrics = SimulationMetrics {
            iteration: 150,
            total_iterations: 100,
            elapsed_seconds: 30.0,
            estimated_remaining_seconds: 0.0,
            memory_mb: 128.0,
            cpu_percent: 50.0,
        };
        
        assert_eq!(metrics.progress(), 1.0); // Clamped to 1.0
    }

    #[test]
    fn test_metrics_zero_total_iterations() {
        let metrics = SimulationMetrics {
            iteration: 10,
            total_iterations: 0,
            elapsed_seconds: 5.0,
            estimated_remaining_seconds: 0.0,
            memory_mb: 128.0,
            cpu_percent: 50.0,
        };
        
        assert_eq!(metrics.progress(), 0.0);
    }
}
