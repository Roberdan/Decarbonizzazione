use super::*;
use egui::*;

impl LauncherPanel {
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
