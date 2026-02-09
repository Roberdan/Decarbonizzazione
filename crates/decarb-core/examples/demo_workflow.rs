//! DecarbPlatform — Full Workflow Demo
//!
//! Demonstrates the complete simulation pipeline:
//! 1. Create Italian energy scenarios (2024→2050)
//! 2. Run simulations via MockEngine
//! 3. Compare results across scenarios
//! 4. Export to JSON

use decarb_core::*;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;

/// A mock engine that calculates emissions based on energy mix
struct ItalianGridEngine;

impl ItalianGridEngine {
    fn emission_for_source(source: &EnergySource) -> f64 {
        match source {
            EnergySource::Solar => 0.041,
            EnergySource::Wind => 0.011,
            EnergySource::Hydro => 0.024,
            EnergySource::Nuclear => 0.012,
            EnergySource::NaturalGas => 0.490,
            EnergySource::Coal => 0.910,
            EnergySource::Biomass => 0.230,
            EnergySource::Geothermal => 0.038,
            EnergySource::Storage => 0.050,
        }
    }
}

impl SimulationEngine for ItalianGridEngine {
    fn run_scenario(
        &self,
        scenario: &Scenario,
        _config: &SimulationConfig,
    ) -> Pin<Box<dyn Future<Output = EngineResult<SimulationResult>> + Send + '_>> {
        let years = (scenario.time_horizon.end_year - scenario.time_horizon.start_year) as f64;
        let n_sources = scenario.energy_system.sources.len() as f64;
        let base_twh = 30.0;
        let total_kwh = base_twh * 1e9 * years;

        let avg_emission: f64 = scenario
            .energy_system
            .sources
            .iter()
            .map(Self::emission_for_source)
            .sum::<f64>()
            / n_sources;

        let total_emissions_kg = total_kwh * avg_emission;
        let total_cost = (total_emissions_kg / 1000.0) * 85.0;

        let mut metadata = HashMap::new();
        metadata.insert("engine".to_string(), "ItalianGridEngine".to_string());
        metadata.insert("years".to_string(), format!("{}", years));
        metadata.insert(
            "avg_ef_kg_per_kwh".to_string(),
            format!("{:.4}", avg_emission),
        );
        metadata.insert(
            "generation_twh".to_string(),
            format!("{:.0}", base_twh * years),
        );

        let result = SimulationResult {
            total_emissions_kg_co2: total_emissions_kg,
            total_cost_eur: total_cost,
            feasible: true,
            metadata,
        };

        Box::pin(async move { Ok(result) })
    }

    fn validate_scenario(
        &self,
        scenario: &Scenario,
    ) -> Pin<Box<dyn Future<Output = EngineResult<()>> + Send + '_>> {
        let valid = !scenario.energy_system.sources.is_empty()
            && scenario.time_horizon.end_year > scenario.time_horizon.start_year;
        Box::pin(async move {
            if valid {
                Ok(())
            } else {
                Err(EngineError::ValidationError("Invalid scenario".into()))
            }
        })
    }

    fn estimate_cost(
        &self,
        _scenario: &Scenario,
        _config: &SimulationConfig,
    ) -> Pin<Box<dyn Future<Output = EngineResult<CostEstimate>> + Send + '_>> {
        Box::pin(async {
            Ok(CostEstimate {
                cpu_seconds: 2.0,
                memory_mb: 64.0,
                wall_time_seconds: 3.0,
                metadata: serde_json::json!({"backend": "mock"}),
            })
        })
    }
}

fn make_scenario(id: &str, name: &str, desc: &str, sources: Vec<EnergySource>) -> Scenario {
    let emission_factors = sources
        .iter()
        .map(|s| EmissionFactor {
            source: *s,
            kg_co2_per_kwh: ItalianGridEngine::emission_for_source(s),
        })
        .collect();

    Scenario {
        id: id.into(),
        name: name.into(),
        description: desc.into(),
        time_horizon: TimeHorizon {
            start_year: 2024,
            end_year: 2050,
            time_step_hours: 8760,
        },
        energy_system: EnergySystem {
            name: format!("{}-grid", id),
            sources,
            emission_factors,
        },
        config: SimulationConfig {
            solver: "cbc".into(),
            optimize_emissions: true,
            optimize_costs: true,
        },
    }
}

#[tokio::main]
async fn main() {
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║       DecarbPlatform — Italian Energy Transition Demo       ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!();

    // ── 1. Define scenarios ──
    let scenarios = vec![
        make_scenario(
            "BAU-2050",
            "Business As Usual",
            "Current Italian energy mix projected to 2050",
            vec![
                EnergySource::NaturalGas,
                EnergySource::Solar,
                EnergySource::Wind,
                EnergySource::Hydro,
                EnergySource::Coal,
            ],
        ),
        make_scenario(
            "GREEN-2050",
            "Green Transition",
            "Aggressive renewables: no fossil fuels by 2050",
            vec![
                EnergySource::Solar,
                EnergySource::Wind,
                EnergySource::Hydro,
                EnergySource::Geothermal,
                EnergySource::Storage,
            ],
        ),
        make_scenario(
            "NUCLEAR-2050",
            "Nuclear Renaissance",
            "SMR nuclear + renewables mix",
            vec![
                EnergySource::Nuclear,
                EnergySource::Solar,
                EnergySource::Wind,
                EnergySource::Hydro,
            ],
        ),
        make_scenario(
            "HYBRID-2050",
            "Pragmatic Hybrid",
            "Gas bridge + rapid renewable scale-up",
            vec![
                EnergySource::NaturalGas,
                EnergySource::Solar,
                EnergySource::Wind,
                EnergySource::Hydro,
                EnergySource::Storage,
                EnergySource::Geothermal,
            ],
        ),
    ];

    let engine = ItalianGridEngine;
    let config = SimulationConfig {
        solver: "cbc".into(),
        optimize_emissions: true,
        optimize_costs: true,
    };

    // ── 2. Validate ──
    println!("▸ Validating {} scenarios...", scenarios.len());
    for s in &scenarios {
        match engine.validate_scenario(s).await {
            Ok(()) => println!("  ✓ {}", s.name),
            Err(e) => println!("  ✗ {} — {}", s.name, e),
        }
    }
    println!();

    // ── 3. Run simulations ──
    println!("▸ Running simulations (2024 → 2050)...");

    let mut results: Vec<(&Scenario, SimulationResult)> = Vec::new();
    for scenario in &scenarios {
        print!("  ⏳ {:<20} ", scenario.name);
        let result = engine.run_scenario(scenario, &config).await.unwrap();
        let gen = result.metadata.get("generation_twh").unwrap();
        println!("✓  {} TWh total generation", gen);
        results.push((scenario, result));
    }
    println!();

    // ── 4. Results table ──
    let w = 80;
    println!("┌{:─<1$}┐", "", w - 2);
    println!("│{:^1$}│", "SCENARIO COMPARISON — Italy 2024-2050", w - 2);
    println!(
        "├{:─<22}┬{:─<15}┬{:─<15}┬{:─<12}┬{:─<11}┤",
        "", "", "", "", ""
    );
    println!(
        "│ {:<20} │ {:>13} │ {:>13} │ {:>10} │ {:>9} │",
        "Scenario", "Emissions", "Cost", "€/tCO₂", "Sources"
    );
    println!(
        "├{:─<22}┼{:─<15}┼{:─<15}┼{:─<12}┼{:─<11}┤",
        "", "", "", "", ""
    );

    let baseline = results[0].1.total_emissions_kg_co2;

    for (scenario, result) in &results {
        let mt = result.total_emissions_kg_co2 / 1e9;
        let b_eur = result.total_cost_eur / 1e9;
        let eur_t = if mt > 0.0 {
            result.total_cost_eur / (mt * 1e6)
        } else {
            0.0
        };
        println!(
            "│ {:<20} │ {:>9.1} Mt │ {:>9.1} B€ │ {:>7.0} €/t │ {:>6}    │",
            scenario.name,
            mt,
            b_eur,
            eur_t,
            scenario.energy_system.sources.len()
        );
    }
    println!(
        "└{:─<22}┴{:─<15}┴{:─<15}┴{:─<12}┴{:─<11}┘",
        "", "", "", "", ""
    );
    println!();

    // ── 5. Reduction chart ──
    println!("▸ CO₂ reduction vs Business As Usual:");
    println!();
    for (scenario, result) in &results[1..] {
        let pct = (1.0 - result.total_emissions_kg_co2 / baseline) * 100.0;
        let bar_len = (pct / 1.5).min(40.0) as usize;
        let bar: String = "█".repeat(bar_len);
        let light: String = "░".repeat(40 - bar_len);
        println!("  {:<20} │{}{} {:>5.1}%", scenario.name, bar, light, pct);
    }
    println!();

    // ── 6. Per-source breakdown ──
    println!("▸ Emission factors by source (kg CO₂/kWh):");
    println!();
    let all_sources = [
        EnergySource::Coal,
        EnergySource::NaturalGas,
        EnergySource::Biomass,
        EnergySource::Storage,
        EnergySource::Solar,
        EnergySource::Geothermal,
        EnergySource::Hydro,
        EnergySource::Nuclear,
        EnergySource::Wind,
    ];
    for source in &all_sources {
        let ef = ItalianGridEngine::emission_for_source(source);
        let bar_len = (ef * 44.0) as usize;
        let bar: String = if ef > 0.2 {
            "🟥".repeat(bar_len.min(40))
        } else if ef > 0.04 {
            "🟨".repeat(bar_len.min(40))
        } else {
            "🟩".repeat(bar_len.min(40))
        };
        println!("  {:>12?}  {:.3}  {}", source, ef, bar);
    }
    println!();

    // ── 7. Export JSON ──
    let export: Vec<serde_json::Value> = results
        .iter()
        .map(|(s, r)| {
            serde_json::json!({
                "scenario_id": s.id,
                "scenario_name": s.name,
                "description": s.description,
                "horizon": format!("{}-{}", s.time_horizon.start_year, s.time_horizon.end_year),
                "sources": s.energy_system.sources.iter()
                    .map(|src| format!("{:?}", src))
                    .collect::<Vec<_>>(),
                "results": {
                    "total_emissions_mt_co2": r.total_emissions_kg_co2 / 1e9,
                    "total_cost_billion_eur": r.total_cost_eur / 1e9,
                    "avg_emission_factor": r.metadata.get("avg_ef_kg_per_kwh"),
                    "feasible": r.feasible,
                },
                "reduction_vs_bau_pct": (1.0 - r.total_emissions_kg_co2 / baseline) * 100.0,
            })
        })
        .collect();

    let json_out = serde_json::to_string_pretty(&export).unwrap();
    std::fs::write("examples/demo_output.json", &json_out).unwrap();
    println!("▸ Full results exported to: examples/demo_output.json");
    println!();
    println!("🌱 Done! Use `cargo run -p decarb-viz` to visualize these results.");
}
