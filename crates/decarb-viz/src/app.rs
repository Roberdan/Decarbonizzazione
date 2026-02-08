//! Main application structure for DecarbPlatform visualization

use egui::{Context, TopBottomPanel, CentralPanel, menu};
use crate::widgets::{TimeSeriesChart, TimeSeries};
use crate::panels::{ComparisonPanel, ScenarioData, EnergyMixChart, LauncherPanel, MetricsDashboard};
use decarb_core::{Scenario, SimulationConfig, TimeHorizon, EnergySystem, EnergySource};

/// Active view in the application
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppView {
    Dashboard,
    ScenarioComparison,
    EnergyMix,
    Launcher,
    Metrics,
}

/// Main application state
pub struct DecarbApp {
    status_message: String,
    dark_theme: bool,
    demo_chart: TimeSeriesChart,
    comparison_panel: ComparisonPanel,
    energy_mix_chart: EnergyMixChart,
    launcher_panel: LauncherPanel,
    metrics_dashboard: MetricsDashboard,
    active_view: AppView,
}

impl Default for DecarbApp {
    fn default() -> Self {
        // Create demo time series chart with sample emissions data
        let mut chart = TimeSeriesChart::new("CO2 Emissions Over Time")
            .x_label("Time (hours)")
            .y_label("Emissions (tCO2/h)");

        // Add sample emissions data
        let mut emissions = TimeSeries::new("Total Emissions");
        for hour in 0..24 {
            let value = 1000.0 - (hour as f64 * 20.0) + (hour as f64 * 10.0 * (hour as f64 * 0.1).sin());
            emissions.add_point(hour as f64, value);
        }
        chart.add_series(emissions);

        // Add renewable energy contribution (negative emissions)
        let mut renewables = TimeSeries::new("Renewables Offset");
        for hour in 0..24 {
            let value = -200.0 - (hour as f64 * 5.0);
            renewables.add_point(hour as f64, value);
        }
        chart.add_series(renewables);

        // Create demo comparison panel with sample scenarios
        let mut comparison_panel = ComparisonPanel::new();
        
        // Scenario A: Baseline
        let mut emissions_a = Vec::new();
        for year in 0..10 {
            emissions_a.push(1000.0 - (year as f64 * 50.0));
        }
        comparison_panel.add_scenario(ScenarioData::new("Baseline", emissions_a));
        
        // Scenario B: Aggressive Reduction
        let mut emissions_b = Vec::new();
        for year in 0..10 {
            emissions_b.push(1000.0 - (year as f64 * 80.0));
        }
        comparison_panel.add_scenario(ScenarioData::new("Aggressive", emissions_b));

        // Create demo energy mix chart
        let mut energy_mix = EnergyMixChart::new("2030 Energy Mix Projection");
        energy_mix.add_source("Solar", 350.0);
        energy_mix.add_source("Wind", 280.0);
        energy_mix.add_source("Hydro", 150.0);
        energy_mix.add_source("Nuclear", 120.0);
        energy_mix.add_source("Natural Gas", 80.0);
        energy_mix.add_source("Coal", 20.0);

        // Create launcher panel with demo scenarios
        let mut launcher_panel = LauncherPanel::new();
        
        // Add demo scenario 1: Baseline
        let scenario1 = Scenario {
            id: "baseline".to_string(),
            name: "Baseline 2050".to_string(),
            description: "Business as usual scenario".to_string(),
            time_horizon: TimeHorizon {
                start_year: 2024,
                end_year: 2050,
                time_step_hours: 8760,
            },
            energy_system: EnergySystem {
                name: "EU Grid".to_string(),
                sources: vec![EnergySource::Solar, EnergySource::Wind, EnergySource::Coal],
                emission_factors: vec![],
            },
            config: SimulationConfig {
                solver: "cbc".to_string(),
                optimize_emissions: true,
                optimize_costs: true,
            },
        };
        launcher_panel.add_scenario(scenario1);
        
        // Add demo scenario 2: Net Zero
        let scenario2 = Scenario {
            id: "netzero".to_string(),
            name: "Net Zero 2050".to_string(),
            description: "Aggressive decarbonization scenario".to_string(),
            time_horizon: TimeHorizon {
                start_year: 2024,
                end_year: 2050,
                time_step_hours: 8760,
            },
            energy_system: EnergySystem {
                name: "Renewable Grid".to_string(),
                sources: vec![EnergySource::Solar, EnergySource::Wind],
                emission_factors: vec![],
            },
            config: SimulationConfig {
                solver: "cbc".to_string(),
                optimize_emissions: true,
                optimize_costs: false,
            },
        };
        launcher_panel.add_scenario(scenario2);

        // Create metrics dashboard with demo data
        let metrics_dashboard = MetricsDashboard::new();

        Self {
            status_message: "Ready".to_string(),
            dark_theme: true,
            demo_chart: chart,
            comparison_panel,
            energy_mix_chart: energy_mix,
            launcher_panel,
            metrics_dashboard,
            active_view: AppView::Dashboard,
        }
    }
}

impl DecarbApp {
    /// Create a new DecarbApp with default settings
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }

    /// Get the current status message
    pub fn status_message(&self) -> &str {
        &self.status_message
    }

    /// Check if dark theme is enabled
    pub fn uses_dark_theme(&self) -> bool {
        self.dark_theme
    }

    /// Set status message
    pub fn set_status(&mut self, message: String) {
        self.status_message = message;
    }

    /// Render the menu bar
    fn render_menu_bar(&mut self, ctx: &Context) {
        TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New Scenario").clicked() {
                        self.set_status("New scenario".to_string());
                    }
                    if ui.button("Open...").clicked() {
                        self.set_status("Open file".to_string());
                    }
                    ui.separator();
                    if ui.button("Exit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                ui.menu_button("View", |ui| {
                    if ui.button("Dashboard").clicked() {
                        self.active_view = AppView::Dashboard;
                        self.set_status("Dashboard view".to_string());
                    }
                    if ui.button("Scenario Comparison").clicked() {
                        self.active_view = AppView::ScenarioComparison;
                        self.set_status("Scenario comparison view".to_string());
                    }
                    if ui.button("Energy Mix").clicked() {
                        self.active_view = AppView::EnergyMix;
                        self.set_status("Energy mix view".to_string());
                    }
                    if ui.button("Simulation Launcher").clicked() {
                        self.active_view = AppView::Launcher;
                        self.set_status("Simulation launcher view".to_string());
                    }
                    if ui.button("Metrics Dashboard").clicked() {
                        self.active_view = AppView::Metrics;
                        self.set_status("Metrics dashboard view".to_string());
                    }
                    ui.separator();
                    if ui.button("Reset View").clicked() {
                        self.set_status("View reset".to_string());
                    }
                    if ui.button("Toggle Theme").clicked() {
                        self.dark_theme = !self.dark_theme;
                        self.set_status(format!(
                            "Theme: {}",
                            if self.dark_theme { "Dark" } else { "Light" }
                        ));
                    }
                });

                ui.menu_button("Help", |ui| {
                    if ui.button("About").clicked() {
                        self.set_status("DecarbPlatform v0.1.0".to_string());
                    }
                });
            });
        });
    }

    /// Render the status bar
    fn render_status_bar(&self, ctx: &Context) {
        TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.status_message);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("FPS: {:.0}", ctx.input(|i| 1.0 / i.stable_dt)));
                });
            });
        });
    }

    /// Render the main canvas area
    fn render_canvas(&mut self, ctx: &Context) {
        CentralPanel::default().show(ctx, |ui| {
            match self.active_view {
                AppView::Dashboard => {
                    ui.vertical_centered(|ui| {
                        ui.heading("DecarbPlatform Visualization");
                        ui.add_space(20.0);
                    });
                    
                    ui.separator();
                    ui.add_space(10.0);
                    
                    // Render the time series chart widget
                    self.demo_chart.ui(ui);
                },
                AppView::ScenarioComparison => {
                    // Render comparison panel
                    self.comparison_panel.ui(ui);
                },
                AppView::EnergyMix => {
                    // Render energy mix chart
                    self.energy_mix_chart.ui(ui);
                },
                AppView::Launcher => {
                    // Render launcher panel
                    self.launcher_panel.ui(ui);
                },
                AppView::Metrics => {
                    // Render metrics dashboard
                    self.metrics_dashboard.ui(ui);
                },
            }
        });
    }
}

impl eframe::App for DecarbApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        // Apply dark theme if enabled
        if self.dark_theme {
            ctx.set_visuals(egui::Visuals::dark());
        } else {
            ctx.set_visuals(egui::Visuals::light());
        }

        // Target 60fps
        ctx.request_repaint_after(std::time::Duration::from_millis(16));

        // Render UI components
        self.render_menu_bar(ctx);
        self.render_status_bar(ctx);
        self.render_canvas(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_state() {
        let app = DecarbApp::default();
        assert_eq!(app.status_message(), "Ready");
        assert!(app.uses_dark_theme());
    }

    #[test]
    fn test_status_update() {
        let mut app = DecarbApp::default();
        app.set_status("Testing".to_string());
        assert_eq!(app.status_message(), "Testing");
    }

    #[test]
    fn test_theme_toggle() {
        let mut app = DecarbApp::default();
        assert!(app.dark_theme);
        app.dark_theme = false;
        assert!(!app.uses_dark_theme());
    }
}
