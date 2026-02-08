//! Energy mix chart for stacked bar visualization
//!
//! Displays energy sources as stacked bars with percentages.

use egui::Color32;

/// Energy source with capacity
#[derive(Debug, Clone)]
pub struct EnergySource {
    name: String,
    capacity: f64,
}

/// Energy mix chart component
pub struct EnergyMixChart {
    title: String,
    sources: Vec<EnergySource>,
}

impl EnergyMixChart {
    /// Create new energy mix chart
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            sources: Vec::new(),
        }
    }

    /// Get chart title
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Get number of energy sources
    pub fn source_count(&self) -> usize {
        self.sources.len()
    }

    /// Add energy source
    pub fn add_source(&mut self, name: &str, capacity: f64) {
        self.sources.push(EnergySource {
            name: name.to_string(),
            capacity,
        });
    }

    /// Calculate total capacity
    pub fn total_capacity(&self) -> f64 {
        self.sources.iter().map(|s| s.capacity).sum()
    }

    /// Get percentages for each source
    pub fn get_percentages(&self) -> Vec<(String, f64)> {
        let total = self.total_capacity();
        if total == 0.0 {
            return Vec::new();
        }

        self.sources
            .iter()
            .map(|s| (s.name.clone(), (s.capacity / total) * 100.0))
            .collect()
    }

    /// Render the energy mix chart as stacked bars
    pub fn ui(&self, ui: &mut egui::Ui) {
        ui.heading(&self.title);

        let total = self.total_capacity();
        if total == 0.0 {
            ui.label("No energy sources");
            return;
        }

        // Draw stacked bar
        let available_width = ui.available_width();
        let bar_height = 40.0;
        
        ui.horizontal(|ui| {
            let (response, painter) = ui.allocate_painter(
                egui::Vec2::new(available_width * 0.7, bar_height),
                egui::Sense::hover(),
            );

            let rect = response.rect;
            let mut x_offset = rect.left();

            // Color palette for energy sources
            let colors = [
                Color32::from_rgb(255, 193, 7),  // Solar - Yellow
                Color32::from_rgb(33, 150, 243), // Wind - Blue
                Color32::from_rgb(76, 175, 80),  // Hydro - Green
                Color32::from_rgb(156, 39, 176), // Nuclear - Purple
                Color32::from_rgb(244, 67, 54),  // Gas - Red
                Color32::from_rgb(121, 85, 72),  // Coal - Brown
            ];

            for (i, source) in self.sources.iter().enumerate() {
                let percentage = (source.capacity / total) as f32;
                let segment_width = available_width * 0.7 * percentage;
                
                let segment_rect = egui::Rect::from_min_size(
                    egui::Pos2::new(x_offset, rect.top()),
                    egui::Vec2::new(segment_width, bar_height),
                );

                let color = colors[i % colors.len()];
                painter.rect_filled(segment_rect, 2.0, color);

                x_offset += segment_width;
            }
        });

        // Legend with percentages
        ui.add_space(10.0);
        egui::Grid::new("energy_mix_legend")
            .striped(true)
            .show(ui, |ui| {
                ui.label("Source");
                ui.label("Capacity (MW)");
                ui.label("Percentage");
                ui.end_row();

                for source in &self.sources {
                    let percentage = (source.capacity / total) * 100.0;
                    ui.label(&source.name);
                    ui.label(format!("{:.1}", source.capacity));
                    ui.label(format!("{:.1}%", percentage));
                    ui.end_row();
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_energy_source_creation() {
        let source = EnergySource {
            name: "Solar".to_string(),
            capacity: 100.0,
        };
        assert_eq!(source.name, "Solar");
        assert_eq!(source.capacity, 100.0);
    }

    #[test]
    fn test_empty_chart_total() {
        let chart = EnergyMixChart::new("Empty");
        assert_eq!(chart.total_capacity(), 0.0);
    }

    #[test]
    fn test_percentage_with_zero_total() {
        let chart = EnergyMixChart::new("Zero");
        let percentages = chart.get_percentages();
        assert_eq!(percentages.len(), 0);
    }
}
