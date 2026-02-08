# Plan 137 - DecarbPlatform: Architecture Decision Records

## Wave 1 (W1-Foundation) - Rust Workspace + OEMOF Wrapper + Telemetry Foundation

**Status**: ✅ Completed  
**Date**: February 2025  
**Framework**: TDD + Conventional Commits

---

## ADR-001: Rust + Python Hybrid Architecture

**Context**: Need to build a high-performance energy simulation platform while leveraging existing OEMOF Python ecosystem.

**Decision**: 
- Core logic in Rust for performance and type safety
- Python bindings via PyO3 for OEMOF integration
- Clear separation: Rust handles orchestration/data, Python handles OEMOF-specific optimization

**Rationale**:
- OEMOF is Python-only (oemof.solph)
- Rust provides memory safety and concurrency for large-scale simulations
- PyO3 enables zero-copy data sharing between Rust and Python

**Consequences**:
- ✅ Best of both worlds: Rust performance + OEMOF ecosystem
- ⚠️ Requires PyO3 expertise and careful memory management
- ⚠️ Build complexity (Rust + Python + maturin)

**Implementation**: `decarb-py` crate with PyO3 bindings, `OemofEngine` Python class

---

## ADR-002: Cargo Workspace Structure

**Context**: Need modular architecture for scalability and maintainability.

**Decision**: 8-crate Cargo workspace with clear domain separation:
1. `decarb-core`: Domain types and simulation engine trait
2. `decarb-data`: Data structures for scenarios
3. `decarb-engine`: Orchestration and engine implementations
4. `decarb-py`: Python bindings
5. `decarb-cli`: Command-line interface
6. `decarb-api`: REST API (future W2)
7. `decarb-compute`: Distributed compute (future W3)
8. `decarb-viz`: Visualization (future)

**Rationale**:
- Clear separation of concerns
- Independent crate versioning
- Parallel development of modules
- Easier testing and maintenance

**Consequences**:
- ✅ Clean architecture, easy to navigate
- ✅ Allows incremental implementation
- ⚠️ Workspace configuration overhead

**Implementation**: Root `Cargo.toml` with `[workspace]` and shared dependencies

---

## ADR-003: OpenTelemetry for Observability

**Context**: Need production-grade telemetry for debugging and monitoring simulations.

**Decision**: 
- OpenTelemetry SDK for tracing and metrics
- Jaeger as default exporter
- Instrumented at orchestrator and CLI levels

**Rationale**:
- Industry standard (CNCF project)
- Vendor-neutral (can switch from Jaeger to Datadog/Prometheus)
- Rich ecosystem and tooling
- Distributed tracing support for future multi-node scenarios

**Consequences**:
- ✅ Production-ready observability
- ✅ Standard compliance
- ⚠️ Initial setup complexity
- ⚠️ Runtime overhead (mitigated by sampling)

**Implementation**: `decarb-telemetry` crate with `opentelemetry` and `opentelemetry-jaeger`

---

## ADR-004: Trait-Based Engine Abstraction

**Context**: Need to support multiple simulation engines (OEMOF, custom Rust, future backends).

**Decision**: 
- Define `SimulationEngine` trait in `decarb-core`
- Implement `OemofEngine` via PyO3 bridge
- `EngineOrchestrator` dispatches to trait implementations

**Rationale**:
- Decouples orchestration from engine implementation
- Enables future engine swaps (e.g., pure Rust solver)
- Testable via mock implementations
- Follows Rust best practices (composition via traits)

**Consequences**:
- ✅ Highly extensible architecture
- ✅ Clean testing story
- ⚠️ Slight indirection overhead (negligible)

**Implementation**: `SimulationEngine` trait, `EngineOrchestrator` struct

---

## ADR-005: YAML for Scenario Configuration

**Context**: Need human-readable scenario definitions for energy systems.

**Decision**: 
- YAML format for scenario files
- Serde for deserialization to `Scenario` structs
- Schema validation via Rust types

**Rationale**:
- Industry standard for configuration (Kubernetes, Ansible)
- More readable than JSON for complex nested structures
- Strong typing via Rust serde prevents invalid configs
- Easy to version control and diff

**Consequences**:
- ✅ User-friendly configuration
- ✅ Type-safe parsing
- ⚠️ Requires YAML parser dependency (serde_yaml)

**Implementation**: `tests/fixtures/sample_scenario.yaml`, serde derives on domain types

---

## ADR-006: Justfile for Development Tasks

**Context**: Need consistent developer workflow for builds, tests, checks.

**Decision**: 
- Use `just` (command runner) instead of Make
- Define common tasks: `build`, `test`, `check`, `fmt`, `clippy`

**Rationale**:
- Modern alternative to Make with cleaner syntax
- Cross-platform support (macOS, Linux, Windows)
- Better error messages
- Project-local configuration

**Consequences**:
- ✅ Standardized developer experience
- ✅ Easy onboarding (just run `just`)
- ⚠️ Requires `just` installation (minimal barrier)

**Implementation**: Root `Justfile` with Rust workflow recipes

---

## ADR-007: GitHub Actions for CI/CD

**Context**: Need automated testing and validation on every commit.

**Decision**: 
- GitHub Actions for CI pipeline
- Jobs: `fmt`, `clippy`, `test`, `build`
- Run on push and PR

**Rationale**:
- Native GitHub integration
- Free for public repos
- Rich ecosystem of actions
- Matrix builds for multiple Rust versions (if needed)

**Consequences**:
- ✅ Automated quality gates
- ✅ No external CI service needed
- ⚠️ GitHub-locked (acceptable trade-off)

**Implementation**: `.github/workflows/ci.yml`

---

## Implementation Notes - W1

### Key Files Created
- `Cargo.toml` (workspace root)
- `crates/*/Cargo.toml` (8 crate manifests)
- `crates/decarb-core/src/types.rs` (domain models)
- `crates/decarb-engine/src/orchestrator.rs` (engine orchestration)
- `crates/decarb-py/src/lib.rs` (PyO3 bindings)
- `python/decarb_oemof/engine.py` (OEMOF wrapper)
- `crates/decarb-cli/src/main.rs` (CLI entry point)
- `tests/integration/run_test.rs` (integration test)
- `Justfile` (build automation)
- `.github/workflows/ci.yml` (CI pipeline)

### Testing Strategy
- **Unit Tests**: In each crate's `src/` directory
- **Integration Tests**: `tests/integration/` with real scenarios
- **TDD**: Tests written before implementation
- **CI**: All tests run on GitHub Actions

### Technical Debt
- [ ] T1-06 still in progress (PyO3 bindings partial)
- [ ] Need Python test suite for `decarb_oemof`
- [ ] Missing documentation in individual crates
- [ ] No benchmarks yet (defer to W2)

### Lessons Learned
1. **PyO3 Complexity**: Python-Rust bridge requires careful lifetime management
2. **OpenTelemetry Overhead**: Initial setup verbose, but pays off for debugging
3. **Workspace Benefits**: Clean separation accelerated parallel development
4. **TDD Discipline**: Writing tests first caught several design issues early

---

## Next Wave (W2-API)

**Prerequisites**:
- W1 foundation complete ✅
- `decarb-api` crate stub ready
- REST API design decisions pending

**Blocked By**: None (W1 complete)

