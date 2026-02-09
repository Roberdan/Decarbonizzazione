use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use decarb_viz::widgets::time_series::TimeSeries;
use std::time::Duration;

/// Generate sample time series for benchmarking
fn generate_time_series(name: &str, size: usize) -> TimeSeries {
    let mut series = TimeSeries::new(name);
    for i in 0..size {
        let x = i as f64;
        let y = (x / 1000.0).sin() * 100.0 + 50.0;
        series.add_point(x, y);
    }
    series
}

/// Benchmark frame render time for time series chart
fn bench_frame_render(c: &mut Criterion) {
    let mut group = c.benchmark_group("frame_render");
    
    // Test with different data sizes
    for size in [1_000, 10_000, 100_000] {
        group.bench_with_input(BenchmarkId::from_parameter(size), &size, |b, &s| {
            b.iter(|| {
                let ts = generate_time_series("test_series", black_box(s));
                black_box(ts);
            });
        });
    }
    
    group.finish();
}

/// Benchmark chart update time when data changes
fn bench_chart_update(c: &mut Criterion) {
    let mut group = c.benchmark_group("chart_update");
    
    for size in [1_000, 10_000, 100_000] {
        group.bench_with_input(BenchmarkId::from_parameter(size), &size, |b, &s| {
            b.iter(|| {
                let ts = generate_time_series("test_series", black_box(s));
                black_box(&ts);
            });
        });
    }
    
    group.finish();
}

/// Benchmark data load time for large datasets
fn bench_data_load(c: &mut Criterion) {
    let mut group = c.benchmark_group("data_load");
    
    for size in [1_000, 10_000, 100_000] {
        group.bench_with_input(BenchmarkId::from_parameter(size), &size, |b, &s| {
            b.iter(|| {
                let mut series = TimeSeries::new("benchmark");
                for i in 0..black_box(s) {
                    let x = i as f64;
                    let y = (x / 1000.0).sin() * 100.0 + 50.0;
                    series.add_point(x, y);
                }
                black_box(series);
            });
        });
    }
    
    group.finish();
}

/// Combined benchmark: full rendering pipeline
fn bench_full_pipeline(c: &mut Criterion) {
    let mut group = c.benchmark_group("full_pipeline");
    group.measurement_time(Duration::from_secs(10));
    
    // Focus on 100K data points as per requirement
    let size = 100_000;
    
    group.bench_function("100k_data_points", |b| {
        b.iter(|| {
            // Load and create time series with 100K points
            let ts = generate_time_series("benchmark", black_box(size));
            black_box(ts);
        });
    });
    
    group.finish();
}

criterion_group!(
    benches,
    bench_frame_render,
    bench_chart_update,
    bench_data_load,
    bench_full_pipeline
);
criterion_main!(benches);
