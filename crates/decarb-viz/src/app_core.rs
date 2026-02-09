//! Main application structure for DecarbPlatform visualization

use crate::panels::{
    ComparisonPanel, EnergyMixChart, LauncherPanel, MetricsDashboard, ScenarioData,
};
use crate::widgets::{TimeSeries, TimeSeriesChart};
use decarb_core::{EnergySource, EnergySystem, Scenario, SimulationConfig, TimeHorizon};
#[allow(unused_imports)]
use egui::{menu, CentralPanel, Context, TopBottomPanel};

/// Active view in the application
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AppView {
    Dashboard,
    ScenarioComparison,
    EnergyMix,
    Launcher,
    Metrics,
}

/// Main application state
pub struct DecarbApp {
    pub(super) status_message: String,
    pub(super) dark_theme: bool,
    pub(super) demo_chart: TimeSeriesChart,
    pub(super) comparison_panel: ComparisonPanel,
    pub(super) energy_mix_chart: EnergyMixChart,
    pub(super) launcher_panel: LauncherPanel,
    pub(super) metrics_dashboard: MetricsDashboard,
    pub(super) active_view: AppView,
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
            let value =
                1000.0 - (hour as f64 * 20.0) + (hour as f64 * 10.0 * (hour as f64 * 0.1).sin());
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
}
