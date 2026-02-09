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
