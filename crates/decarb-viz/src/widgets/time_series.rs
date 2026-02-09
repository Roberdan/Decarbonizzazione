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

