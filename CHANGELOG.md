# Changelog

All notable changes to the DecarbPlatform project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### W1-Foundation - Rust Workspace + OEMOF Wrapper + Telemetry Foundation

#### Added

- **T1-01**: Created Cargo workspace with 8 crate stubs
  - `decarb-core`: Core domain types and simulation engine trait
  - `decarb-data`: Data structures for energy scenarios
  - `decarb-engine`: Orchestration and OEMOF integration
  - `decarb-py`: Python bindings via PyO3
  - `decarb-cli`: Command-line interface
  - `decarb-api`: REST API server (future)
  - `decarb-compute`: Distributed computation (future)
  - `decarb-viz`: Visualization utilities (future)

- **T1-02**: Defined core domain types with full serialization
  - `Scenario`: Energy system scenario configuration
  - `EnergyComponent`: Renewable and storage components
  - `SimulationConfig`: Simulation parameters
  - `SimulationResult`: Output data structures
  - `SimulationEngine` trait for pluggable backends

- **T1-03**: Implemented Python OEMOF engine wrapper
  - `OemofEngine` class in `python/decarb_oemof/engine.py`
  - Integration with `oemof.solph` for optimization
  - Network building and results processing

- **T1-04**: Implemented `EngineOrchestrator` in `decarb-engine`
  - Trait-based engine abstraction
  - Python-Rust bridge for OEMOF integration
  - OpenTelemetry tracing integration

- **T1-05**: Integrated OpenTelemetry in `decarb-telemetry`
  - Span creation and context propagation
  - Jaeger exporter configuration
  - Metrics and tracing foundation

- **T1-06**: Implemented PyO3 bindings in `decarb-py`
  - Exposed Rust types to Python: `Scenario`, `SimulationConfig`, `SimulationResult`
  - Bridge between `OemofEngine` Python class and Rust `SimulationEngine` trait

- **T1-07**: Created `decarb-cli` binary with clap
  - `run` command for executing scenarios from YAML files
  - OpenTelemetry integration for CLI operations

- **T1-08**: Added integration tests
  - Sample scenario YAML (`tests/fixtures/sample_scenario.yaml`)
  - Basic simulation run test

- **T1-09**: Exported core modules in workspace lib.rs
  - Re-exported `engine` and `telemetry` modules

- **T1-10**: Added CI/CD infrastructure
  - Justfile for common development tasks (`just build`, `just test`, `just check`)
  - GitHub Actions workflow for CI/CD pipeline
  - Automated builds and tests on push

#### Technical Decisions

- **Language**: Rust for core logic, Python for OEMOF integration via PyO3
- **Telemetry**: OpenTelemetry with Jaeger exporter
- **Testing**: Integration tests with sample scenarios
- **Build**: Justfile for task automation, GitHub Actions for CI

---

### W2-Visualization - Native Desktop App + Metrics Dashboard

#### Added

- **T2-01**: Created `decarb-viz` crate with egui/wgpu desktop app scaffold
  - Native cross-platform UI with `egui` (immediate mode GUI)
  - GPU-accelerated rendering via `wgpu`
  - Multi-panel layout with tabs for different views
  - State management for UI components

- **T2-02**: Implemented time series chart widget with `egui_plot`
  - Interactive line charts for energy production/consumption
  - Zoom and pan capabilities
  - Legend with color coding for different energy sources
  - Configurable axes and grid

- **T2-03**: Added scenario comparison panel with energy mix charts
  - Side-by-side comparison of multiple scenarios
  - Stacked area charts for energy source breakdown
  - Real-time scenario loading and rendering
  - Interactive tooltips showing detailed values

- **T2-04**: Implemented simulation launcher and progress panels
  - UI controls for scenario selection and simulation parameters
  - Real-time progress tracking with progress bars
  - Integration with `decarb-engine` orchestrator
  - Async simulation execution to keep UI responsive

- **T2-05**: Implemented Prometheus metrics exporter in `decarb-telemetry`
  - `PrometheusExporter` struct for metrics collection
  - Support for counters, gauges, and histograms
  - HTTP endpoint for Prometheus scraping
  - Integration with existing OpenTelemetry spans

- **T2-06**: Added metrics dashboard panel with OpenTelemetry live metrics
  - Real-time display of simulation performance metrics
  - CPU, memory, and execution time visualizations
  - Integration with Jaeger traces for distributed tracing
  - Live updates via OpenTelemetry SDK

- **T2-07**: Added latency benchmarks for time series rendering
  - Criterion-based performance tests for chart rendering
  - Benchmarks for various data sizes (100, 1000, 10000 points)
  - Baseline performance metrics for regression testing
  - Optimization targets documented

#### Technical Decisions

- **UI Framework**: egui for immediate mode GUI with excellent Rust integration
- **Graphics**: wgpu for cross-platform GPU acceleration
- **Charting**: egui_plot for interactive data visualization
- **Metrics**: Prometheus format for industry-standard monitoring
- **Performance**: Benchmarks with Criterion for regression prevention


## Wave 3 - Parallelization & Data (2025-02-09)

### Added
- **Parallel Execution**: Tokio-based parallel scenario executor with proper async task spawning
- **Scheduler**: ScenarioScheduler for managing parallel execution
- **Job Queue**: Priority-based job queue with dependency tracking (DAG execution)
- **Compute Abstraction**: Multi-backend support (CPU, CUDA, Metal) with auto-detection
- **Data Ingestion**: DataSource trait for async data fetching (stub implementations)

### Fixed
- Trait bounds for parallel executor (added Send bound to T::Span)
- Import errors in parallel.rs (Span trait, KeyValue)

### Technical Debt
- T3-04 through T3-07 implemented as stubs, require expansion:
  - Real API integrations (TERNA, GSE, GME, ISPRA)
  - Arrow/Parquet storage layer
  - Full lineage tracking
  - Performance benchmarks with criterion
- gRPC distributed scheduling deferred to future iteration

### Tests
- decarb-engine: 19 tests passing
- decarb-compute: 9 tests passing (with Metal feature)
- decarb-data: 2 tests passing

