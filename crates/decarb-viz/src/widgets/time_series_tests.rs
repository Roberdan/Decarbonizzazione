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
