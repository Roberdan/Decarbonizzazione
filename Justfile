# Justfile for DecarbPlatform
# CI/CD recipes for Rust workspace

# Default recipe (list available commands)
default:
    @just --list

# Check compilation without building
check:
    cargo check --workspace --all-targets

# Run all tests
test:
    cargo test --workspace

# Run linter (clippy)
lint:
    cargo clippy --workspace --all-targets -- -D warnings

# Build all workspace members
build:
    cargo build --workspace --release

# Format code
fmt:
    cargo fmt --all

# Format check (for CI)
fmt-check:
    cargo fmt --all -- --check

# Run all CI checks (check + test + lint + fmt-check)
ci: check test lint fmt-check

# Clean build artifacts
clean:
    cargo clean

# Update dependencies
update:
    cargo update

# Run dev build (debug mode)
dev:
    cargo build --workspace

# Watch mode for development (requires cargo-watch)
watch:
    cargo watch -x check -x test

# Generate documentation
doc:
    cargo doc --workspace --no-deps --open

# Security audit (requires cargo-audit)
audit:
    cargo audit
