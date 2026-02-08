use super::*;
use egui::{Context, TopBottomPanel, CentralPanel, menu};
use super::core::AppView;

impl DecarbApp {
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
