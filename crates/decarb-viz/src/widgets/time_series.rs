//! Time series chart widget using egui_plot
//!
//! Provides a line chart with zoom/pan capabilities for visualizing
//! emissions and energy data over time.

use egui::{Ui, Vec2};
use egui_plot::{Legend, Line, Plot, PlotPoints};

/// Time series data point
#[derive(Debug, Clone)]
pub struct TimePoint {
    /// Timestamp (e.g., hours, days, or Unix timestamp)
    pub time: f64,
    /// Value (e.g., MW, GWh, tCO2)
    pub value: f64,
}

/// Time series dataset
#[derive(Debug, Clone)]
pub struct TimeSeries {
    /// Name of the series for the legend
    pub name: String,
    /// Data points
    pub points: Vec<TimePoint>,
}

impl TimeSeries {
    /// Create a new time series with given name
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            points: Vec::new(),
        }
    }

    /// Add a data point to the series
    pub fn add_point(&mut self, time: f64, value: f64) {
        self.points.push(TimePoint { time, value });
    }

    /// Get the number of points in the series
    pub fn len(&self) -> usize {
        self.points.len()
    }

    /// Check if the series is empty
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }
}

/// Time series chart widget
pub struct TimeSeriesChart {
    /// Multiple series to display
    series: Vec<TimeSeries>,
    /// X-axis label
    x_label: String,
    /// Y-axis label
    y_label: String,
    /// Chart title
    title: String,
    /// Enable legend
    show_legend: bool,
}

impl TimeSeriesChart {
    /// Create a new time series chart
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            series: Vec::new(),
            x_label: "Time".to_string(),
            y_label: "Value".to_string(),
            title: title.into(),
            show_legend: true,
        }
    }

    /// Set the x-axis label
    pub fn x_label(mut self, label: impl Into<String>) -> Self {
        self.x_label = label.into();
        self
    }

    /// Set the y-axis label
    pub fn y_label(mut self, label: impl Into<String>) -> Self {
        self.y_label = label.into();
        self
    }

    /// Add a time series to the chart
    pub fn add_series(&mut self, series: TimeSeries) {
        self.series.push(series);
    }

    /// Get the number of series in the chart
    pub fn series_count(&self) -> usize {
        self.series.len()
    }

    /// Enable or disable the legend
    pub fn show_legend(mut self, show: bool) -> Self {
        self.show_legend = show;
        self
    }

    /// Render the chart in the given UI
    pub fn ui(&self, ui: &mut Ui) {
        let plot = Plot::new(&self.title)
            .legend(Legend::default())
            .allow_zoom(true)
            .allow_drag(true)
            .allow_scroll(true)
            .x_axis_label(&self.x_label)
            .y_axis_label(&self.y_label)
            .min_size(Vec2::new(400.0, 300.0));

        plot.show(ui, |plot_ui| {
            for series in &self.series {
                let points: PlotPoints = series
                    .points
                    .iter()
                    .map(|p| [p.time, p.value])
                    .collect();

                let line = Line::new(points).name(&series.name);
                plot_ui.line(line);
            }
        });
    }
}

impl Default for TimeSeriesChart {
    fn default() -> Self {
        Self::new("Time Series Chart")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_time_series_creation() {
        let series = TimeSeries::new("Emissions");
        assert_eq!(series.name, "Emissions");
        assert_eq!(series.len(), 0);
        assert!(series.is_empty());
    }

    #[test]
    fn test_time_series_add_point() {
        let mut series = TimeSeries::new("Power");
        series.add_point(0.0, 100.0);
        series.add_point(1.0, 150.0);
        series.add_point(2.0, 120.0);

        assert_eq!(series.len(), 3);
        assert!(!series.is_empty());
        assert_eq!(series.points[0].time, 0.0);
        assert_eq!(series.points[0].value, 100.0);
        assert_eq!(series.points[2].value, 120.0);
    }

    #[test]
    fn test_chart_creation() {
        let chart = TimeSeriesChart::new("Emissions Over Time");
        assert_eq!(chart.title, "Emissions Over Time");
        assert_eq!(chart.series_count(), 0);
        assert_eq!(chart.x_label, "Time");
        assert_eq!(chart.y_label, "Value");
        assert!(chart.show_legend);
    }

    #[test]
    fn test_chart_add_series() {
        let mut chart = TimeSeriesChart::new("Test Chart");
        
        let mut series1 = TimeSeries::new("Series 1");
        series1.add_point(0.0, 10.0);
        series1.add_point(1.0, 20.0);
        
        let mut series2 = TimeSeries::new("Series 2");
        series2.add_point(0.0, 15.0);
        series2.add_point(1.0, 25.0);

        chart.add_series(series1);
        chart.add_series(series2);

        assert_eq!(chart.series_count(), 2);
    }

    #[test]
    fn test_chart_axis_labels() {
        let chart = TimeSeriesChart::new("Power Chart")
            .x_label("Time (hours)")
            .y_label("Power (MW)");

        assert_eq!(chart.x_label, "Time (hours)");
        assert_eq!(chart.y_label, "Power (MW)");
    }

    #[test]
    fn test_chart_legend_toggle() {
        let chart = TimeSeriesChart::new("Test")
            .show_legend(false);

        assert!(!chart.show_legend);
    }

    #[test]
    fn test_emissions_over_time_scenario() {
        // Realistic scenario: emissions reduction over 24 hours
        let mut emissions = TimeSeries::new("CO2 Emissions");
        
        for hour in 0..24 {
            let value = 1000.0 - (hour as f64 * 10.0);
            emissions.add_point(hour as f64, value);
        }

        let mut chart = TimeSeriesChart::new("Daily Emissions Profile")
            .x_label("Time (hours)")
            .y_label("Emissions (tCO2/h)");

        chart.add_series(emissions);

        assert_eq!(chart.series_count(), 1);
        assert_eq!(chart.series[0].len(), 24);
        assert_eq!(chart.series[0].points[0].value, 1000.0);
        assert_eq!(chart.series[0].points[23].value, 770.0);
    }

    #[test]
    fn test_multiple_series_overlay() {
        // Test multiple series on the same chart
        let mut chart = TimeSeriesChart::new("Power Generation Mix")
            .x_label("Time (hours)")
            .y_label("Power (MW)");

        let mut solar = TimeSeries::new("Solar");
        let mut wind = TimeSeries::new("Wind");
        let mut gas = TimeSeries::new("Gas");

        for hour in 0..24 {
            solar.add_point(hour as f64, (hour as f64 * 50.0).min(600.0));
            wind.add_point(hour as f64, 300.0 + (hour as f64 * 5.0));
            gas.add_point(hour as f64, 500.0 - (hour as f64 * 10.0));
        }

        chart.add_series(solar);
        chart.add_series(wind);
        chart.add_series(gas);

        assert_eq!(chart.series_count(), 3);
        assert_eq!(chart.series[0].name, "Solar");
        assert_eq!(chart.series[1].name, "Wind");
        assert_eq!(chart.series[2].name, "Gas");
    }
}
