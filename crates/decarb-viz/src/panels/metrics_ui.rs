use super::*;
use egui::*;

impl MetricsDashboard {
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
            ui.checkbox(&mut self.auto_refresh, "Auto Refresh");
        });

        ui.add_space(10.0);
        ui.separator();

        // Metrics display
        ui.columns(2, |cols| {
            cols[0].group(|ui| {
                ui.heading("Simulations");
                ui.label(format!("Count: {}", self.current_metrics.sim_count));
                ui.label(format!(
                    "Avg Duration: {:.2}s",
                    self.current_metrics.avg_duration_secs
                ));
                ui.label(format!("History points: {}", self.sim_count_history.len()));
            });

            cols[1].group(|ui| {
                ui.heading("Resources");
                ui.separator();
                ui.label(format!("Memory: {:.1} MB", self.current_metrics.memory_mb));
                ui.label(format!("CPU: {:.1}%", self.current_metrics.cpu_percent));
                ui.separator();
                ui.label(format!("History points: {}", self.memory_history.len()));
            });
        });

        ui.add_space(10.0);
        ui.separator();

        // Latency percentiles
        ui.heading("Latency Percentiles");
        ui.horizontal(|ui| {
            ui.label(format!("P50: {:.3}s", self.current_metrics.latency_p50));
            ui.separator();
            ui.label(format!("P95: {:.3}s", self.current_metrics.latency_p95));
            ui.separator();
            ui.label(format!("P99: {:.3}s", self.current_metrics.latency_p99));
        });
    }
}
