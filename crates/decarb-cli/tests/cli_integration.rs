#![allow(deprecated)]
//! Integration tests for decarb-cli binary
//!
//! Verifies CLI interface, commands, and help output.

use assert_cmd::assert::OutputAssertExt;
use assert_cmd::cargo::CommandCargoExt;
use predicates::prelude::*;
use std::process::Command;

#[test]
fn test_help_shows_decarb() {
    // Test criteria: cargo run -p decarb-cli -- --help 2>&1 | grep -q 'decarb'
    let mut cmd = Command::cargo_bin("decarb-cli").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("decarb"));
}

#[test]
fn test_version_command_exists() {
    let mut cmd = Command::cargo_bin("decarb-cli").unwrap();
    cmd.arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("decarb-cli"));
}

#[test]
fn test_help_shows_run_subcommand() {
    let mut cmd = Command::cargo_bin("decarb-cli").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("run"))
        .stdout(predicate::str::contains("Execute a scenario"));
}

#[test]
fn test_help_shows_validate_subcommand() {
    let mut cmd = Command::cargo_bin("decarb-cli").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("validate"))
        .stdout(predicate::str::contains("Validate a scenario"));
}

#[test]
fn test_help_shows_version_subcommand() {
    let mut cmd = Command::cargo_bin("decarb-cli").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("version"))
        .stdout(predicate::str::contains("version information"));
}
