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

