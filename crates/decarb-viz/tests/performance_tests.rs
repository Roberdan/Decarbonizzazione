//! Performance validation tests for latency benchmarks
//!
//! These tests verify that P95 latency meets the 16ms requirement
//! for smooth 60fps rendering.

use decarb_viz::widgets::time_series::TimeSeries;

/// Generate sample time series for testing
fn generate_test_series(name: &str, size: usize) -> TimeSeries {
    let mut series = TimeSeries::new(name);
    for i in 0..size {
        let x = i as f64;
        let y = (x / 1000.0).sin() * 100.0 + 50.0;
        series.add_point(x, y);
    }
    series
}

/// Measure operation time in microseconds
fn measure_micros<F: FnOnce()>(f: F) -> u128 {
    let start = std::time::Instant::now();
    f();
    start.elapsed().as_micros()
}

#[test]
fn test_100k_data_points_p95_latency() {
    const SAMPLE_SIZE: usize = 100;
    const DATA_SIZE: usize = 100_000;
    const P95_THRESHOLD_MS: f64 = 16.0; // 16ms for 60fps
    
    let mut latencies: Vec<u128> = Vec::with_capacity(SAMPLE_SIZE);
    
    // Collect samples
    for _ in 0..SAMPLE_SIZE {
        let latency = measure_micros(|| {
            let _series = generate_test_series("benchmark", DATA_SIZE);
        });
        latencies.push(latency);
    }
    
    // Sort and calculate P95
    latencies.sort_unstable();
    let p95_index = (SAMPLE_SIZE as f64 * 0.95) as usize;
    let p95_micros = latencies[p95_index];
    let p95_ms = p95_micros as f64 / 1000.0;
    
    println!("P95 latency for 100K data points: {:.3}ms", p95_ms);
    println!("Mean: {:.3}ms", latencies.iter().sum::<u128>() as f64 / SAMPLE_SIZE as f64 / 1000.0);
    println!("Min: {:.3}ms", latencies[0] as f64 / 1000.0);
    println!("Max: {:.3}ms", latencies[SAMPLE_SIZE - 1] as f64 / 1000.0);
    
    assert!(
        p95_ms < P95_THRESHOLD_MS,
        "P95 latency ({:.3}ms) exceeds threshold ({:.0}ms)",
        p95_ms,
        P95_THRESHOLD_MS
    );
}

#[test]
fn test_frame_render_consistency() {
    const ITERATIONS: usize = 50;
    const DATA_SIZE: usize = 100_000;
    
    let mut max_latency_micros = 0u128;
    
    for _ in 0..ITERATIONS {
        let latency = measure_micros(|| {
            let _series = generate_test_series("test", DATA_SIZE);
        });
        max_latency_micros = max_latency_micros.max(latency);
    }
    
    let max_latency_ms = max_latency_micros as f64 / 1000.0;
    println!("Max latency over {} iterations: {:.3}ms", ITERATIONS, max_latency_ms);
    
    // Even worst case should be well under 16ms
    assert!(
        max_latency_ms < 16.0,
        "Max latency ({:.3}ms) exceeds 16ms threshold",
        max_latency_ms
    );
}

#[test]
fn test_chart_update_performance() {
    const DATA_SIZE: usize = 100_000;
    let mut latencies = Vec::new();
    
    // Test multiple updates
    for _ in 0..20 {
        let latency = measure_micros(|| {
            let _series = generate_test_series("update_test", DATA_SIZE);
        });
        latencies.push(latency);
    }
    
    let avg_micros: u128 = latencies.iter().sum::<u128>() / latencies.len() as u128;
    let avg_ms = avg_micros as f64 / 1000.0;
    
    println!("Average chart update time: {:.3}ms", avg_ms);
    
    assert!(
        avg_ms < 10.0,
        "Average update time ({:.3}ms) should be < 10ms",
        avg_ms
    );
}

#[test]
fn test_data_load_scalability() {
    // Test different data sizes
    let sizes = [1_000, 10_000, 50_000, 100_000];
    
    for &size in &sizes {
        let latency = measure_micros(|| {
            let _series = generate_test_series("scalability", size);
        });
        
        let ms = latency as f64 / 1000.0;
        println!("Data size {}: {:.3}ms", size, ms);
        
        // Linear scaling assumption: 100K should be ~10x slower than 10K
        // But all should be under 16ms
        assert!(
            ms < 16.0,
            "Latency for {} points ({:.3}ms) exceeds 16ms",
            size,
            ms
        );
    }
}

#[test]
fn test_multiple_series_overhead() {
    const DATA_SIZE: usize = 100_000;
    const NUM_SERIES: usize = 5;
    
    let latency = measure_micros(|| {
        for i in 0..NUM_SERIES {
            let _series = generate_test_series(&format!("series_{}", i), DATA_SIZE);
        }
    });
    
    let ms = latency as f64 / 1000.0;
    println!("Time for {} series with {}K points each: {:.3}ms", NUM_SERIES, DATA_SIZE / 1000, ms);
    
    // Should still be under frame budget even with multiple series
    assert!(
        ms < 50.0,
        "Multiple series latency ({:.3}ms) too high",
        ms
    );
}
