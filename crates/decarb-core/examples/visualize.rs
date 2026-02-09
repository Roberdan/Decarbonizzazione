//! DecarbPlatform — HTML Visualization Report Generator
//!
//! Generates an interactive HTML dashboard from simulation results
//! and opens it in the default browser.

use decarb_core::*;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;

struct ItalianGridEngine;

impl ItalianGridEngine {
    fn ef(source: &EnergySource) -> f64 {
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
        let n = scenario.energy_system.sources.len() as f64;
        let total_kwh = 30.0 * 1e9 * years;
        let avg_ef: f64 = scenario
            .energy_system
            .sources
            .iter()
            .map(Self::ef)
            .sum::<f64>()
            / n;
        let emissions_kg = total_kwh * avg_ef;
        let cost = (emissions_kg / 1000.0) * 85.0;
        let mut meta = HashMap::new();
        meta.insert("avg_ef".to_string(), format!("{:.4}", avg_ef));
        meta.insert("twh".to_string(), format!("{:.0}", 30.0 * years));
        Box::pin(async move {
            Ok(SimulationResult {
                total_emissions_kg_co2: emissions_kg,
                total_cost_eur: cost,
                feasible: true,
                metadata: meta,
            })
        })
    }
    fn validate_scenario(
        &self,
        _s: &Scenario,
    ) -> Pin<Box<dyn Future<Output = EngineResult<()>> + Send + '_>> {
        Box::pin(async { Ok(()) })
    }
    fn estimate_cost(
        &self,
        _s: &Scenario,
        _c: &SimulationConfig,
    ) -> Pin<Box<dyn Future<Output = EngineResult<CostEstimate>> + Send + '_>> {
        Box::pin(async {
            Ok(CostEstimate {
                cpu_seconds: 1.0,
                memory_mb: 32.0,
                wall_time_seconds: 1.0,
                metadata: serde_json::json!({}),
            })
        })
    }
}

fn scenario(id: &str, name: &str, desc: &str, sources: Vec<EnergySource>) -> Scenario {
    let efs = sources
        .iter()
        .map(|s| EmissionFactor {
            source: *s,
            kg_co2_per_kwh: ItalianGridEngine::ef(s),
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
            emission_factors: efs,
        },
        config: SimulationConfig {
            solver: "cbc".into(),
            optimize_emissions: true,
            optimize_costs: true,
        },
    }
}

fn source_color(s: &EnergySource) -> &'static str {
    match s {
        EnergySource::Solar => "#f59e0b",
        EnergySource::Wind => "#3b82f6",
        EnergySource::Hydro => "#06b6d4",
        EnergySource::Nuclear => "#8b5cf6",
        EnergySource::NaturalGas => "#ef4444",
        EnergySource::Coal => "#374151",
        EnergySource::Biomass => "#84cc16",
        EnergySource::Geothermal => "#f97316",
        EnergySource::Storage => "#6366f1",
    }
}

fn generate_html(scenarios: &[(Scenario, SimulationResult)], baseline_emissions: f64) -> String {
    let scenario_names: Vec<String> = scenarios
        .iter()
        .map(|(s, _)| format!("\"{}\"", s.name))
        .collect();
    let emissions: Vec<String> = scenarios
        .iter()
        .map(|(_, r)| format!("{:.1}", r.total_emissions_kg_co2 / 1e9))
        .collect();
    let costs: Vec<String> = scenarios
        .iter()
        .map(|(_, r)| format!("{:.1}", r.total_cost_eur / 1e9))
        .collect();
    let reductions: Vec<String> = scenarios
        .iter()
        .map(|(_, r)| {
            format!(
                "{:.1}",
                (1.0 - r.total_emissions_kg_co2 / baseline_emissions) * 100.0
            )
        })
        .collect();

    // Build energy mix data per scenario
    let mut mix_datasets = String::new();
    let all_sources = [
        EnergySource::Solar,
        EnergySource::Wind,
        EnergySource::Hydro,
        EnergySource::Nuclear,
        EnergySource::NaturalGas,
        EnergySource::Coal,
        EnergySource::Biomass,
        EnergySource::Geothermal,
        EnergySource::Storage,
    ];
    for src in &all_sources {
        let data: Vec<String> = scenarios
            .iter()
            .map(|(s, _)| {
                if s.energy_system.sources.contains(src) {
                    let share = 100.0 / s.energy_system.sources.len() as f64;
                    format!("{:.1}", share)
                } else {
                    "0".to_string()
                }
            })
            .collect();
        mix_datasets.push_str(&format!(
            "{{ label: '{:?}', data: [{}], backgroundColor: '{}' }},\n",
            src,
            data.join(","),
            source_color(src)
        ));
    }

    // Emission factors for radar chart
    let ef_labels: Vec<String> = all_sources.iter().map(|s| format!("\"{:?}\"", s)).collect();
    let ef_values: Vec<String> = all_sources
        .iter()
        .map(|s| format!("{:.3}", ItalianGridEngine::ef(s)))
        .collect();

    // Yearly projection data (linear interpolation)
    let mut yearly_datasets = String::new();
    let colors = ["#ef4444", "#10b981", "#8b5cf6", "#f59e0b"];
    for (i, (s, r)) in scenarios.iter().enumerate() {
        let annual = r.total_emissions_kg_co2 / 1e9 / 26.0; // Mt per year avg
        let start_annual = if i == 0 {
            annual
        } else {
            scenarios[0].1.total_emissions_kg_co2 / 1e9 / 26.0
        };
        let points: Vec<String> = (0..=26)
            .map(|y| {
                let t = y as f64 / 26.0;
                let val = start_annual * (1.0 - t) + annual * t;
                format!("{:.2}", val)
            })
            .collect();
        yearly_datasets.push_str(&format!(
            "{{ label: '{}', data: [{}], borderColor: '{}', fill: false, tension: 0.3 }},\n",
            s.name,
            points.join(","),
            colors[i % 4]
        ));
    }
    let year_labels: Vec<String> = (2024..=2050).map(|y| format!("\"{}\"", y)).collect();

    // Cards data
    let best_idx = scenarios
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            a.1.total_emissions_kg_co2
                .partial_cmp(&b.1.total_emissions_kg_co2)
                .unwrap()
        })
        .map(|(i, _)| i)
        .unwrap_or(0);
    let worst_idx = scenarios
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| {
            a.1.total_emissions_kg_co2
                .partial_cmp(&b.1.total_emissions_kg_co2)
                .unwrap()
        })
        .map(|(i, _)| i)
        .unwrap_or(0);
    let total_saved_mt = (scenarios[worst_idx].1.total_emissions_kg_co2
        - scenarios[best_idx].1.total_emissions_kg_co2)
        / 1e9;
    let cost_saved_b =
        (scenarios[worst_idx].1.total_cost_eur - scenarios[best_idx].1.total_cost_eur) / 1e9;

    format!(r#"<!DOCTYPE html>
<html lang="it">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>DecarbPlatform — Italy 2024-2050</title>
<script src="https://cdn.jsdelivr.net/npm/chart.js@4"></script>
<style>
  * {{ margin:0; padding:0; box-sizing:border-box; }}
  body {{ font-family: 'Inter', -apple-system, system-ui, sans-serif; background:#0f172a; color:#e2e8f0; }}
  .header {{ background: linear-gradient(135deg, #1e3a5f 0%, #0f172a 100%); padding:2rem; text-align:center; border-bottom:2px solid #22d3ee; }}
  .header h1 {{ font-size:2rem; color:#22d3ee; margin-bottom:0.3rem; }}
  .header p {{ color:#94a3b8; font-size:0.95rem; }}
  .cards {{ display:grid; grid-template-columns: repeat(4, 1fr); gap:1rem; padding:1.5rem 2rem; }}
  .card {{ background:#1e293b; border-radius:12px; padding:1.2rem; border:1px solid #334155; }}
  .card .label {{ font-size:0.75rem; color:#94a3b8; text-transform:uppercase; letter-spacing:0.05em; }}
  .card .value {{ font-size:1.8rem; font-weight:700; margin:0.3rem 0; }}
  .card .sub {{ font-size:0.8rem; color:#64748b; }}
  .green {{ color:#22c55e; }} .red {{ color:#ef4444; }} .blue {{ color:#3b82f6; }} .yellow {{ color:#f59e0b; }}
  .grid {{ display:grid; grid-template-columns: 1fr 1fr; gap:1.5rem; padding:0 2rem 2rem; }}
  .panel {{ background:#1e293b; border-radius:12px; padding:1.5rem; border:1px solid #334155; }}
  .panel h3 {{ color:#22d3ee; margin-bottom:1rem; font-size:1rem; }}
  .full {{ grid-column: 1 / -1; }}
  table {{ width:100%; border-collapse:collapse; }}
  th {{ text-align:left; padding:0.6rem; color:#94a3b8; font-size:0.75rem; text-transform:uppercase; border-bottom:1px solid #334155; }}
  td {{ padding:0.6rem; border-bottom:1px solid #1e293b; font-size:0.9rem; }}
  tr:hover {{ background:#334155; }}
  .badge {{ display:inline-block; padding:0.15rem 0.5rem; border-radius:9999px; font-size:0.7rem; font-weight:600; }}
  .badge-green {{ background:#064e3b; color:#34d399; }}
  .badge-red {{ background:#7f1d1d; color:#fca5a5; }}
  .badge-yellow {{ background:#78350f; color:#fbbf24; }}
  .footer {{ text-align:center; padding:1.5rem; color:#475569; font-size:0.8rem; }}
  canvas {{ max-height:300px; }}
</style>
</head>
<body>
<div class="header">
  <h1>🌱 DecarbPlatform — Transizione Energetica Italia</h1>
  <p>Simulazione comparativa scenari di decarbonizzazione 2024 → 2050 | 780 TWh generazione totale</p>
</div>

<div class="cards">
  <div class="card">
    <div class="label">Miglior scenario</div>
    <div class="value green">{best_name}</div>
    <div class="sub">{best_mt:.1} Mt CO₂ totali</div>
  </div>
  <div class="card">
    <div class="label">Riduzione massima</div>
    <div class="value green">-{best_reduction:.1}%</div>
    <div class="sub">vs Business As Usual</div>
  </div>
  <div class="card">
    <div class="label">CO₂ evitata</div>
    <div class="value blue">{total_saved_mt:.0} Mt</div>
    <div class="sub">best vs worst scenario</div>
  </div>
  <div class="card">
    <div class="label">Risparmio costi ETS</div>
    <div class="value yellow">{cost_saved_b:.1} B€</div>
    <div class="sub">@ 85 €/tCO₂ (EU ETS)</div>
  </div>
</div>

<div class="grid">
  <div class="panel">
    <h3>📊 Emissioni totali per scenario (Mt CO₂)</h3>
    <canvas id="emissionsChart"></canvas>
  </div>
  <div class="panel">
    <h3>💰 Costo emissioni EU ETS (B€)</h3>
    <canvas id="costChart"></canvas>
  </div>
  <div class="panel">
    <h3>📈 Proiezione emissioni annuali (Mt CO₂/anno)</h3>
    <canvas id="yearlyChart"></canvas>
  </div>
  <div class="panel">
    <h3>⚡ Mix energetico per scenario (%)</h3>
    <canvas id="mixChart"></canvas>
  </div>
  <div class="panel full">
    <h3>📋 Tabella comparativa dettagliata</h3>
    <table>
      <thead>
        <tr><th>Scenario</th><th>Fonti</th><th>Emissioni (Mt)</th><th>Costo (B€)</th><th>Riduzione</th><th>EF medio</th><th>Status</th></tr>
      </thead>
      <tbody>
        {table_rows}
      </tbody>
    </table>
  </div>
  <div class="panel">
    <h3>🔬 Fattori di emissione per fonte (kg CO₂/kWh)</h3>
    <canvas id="efChart"></canvas>
  </div>
  <div class="panel">
    <h3>🎯 Riduzione vs BAU (%)</h3>
    <canvas id="reductionChart"></canvas>
  </div>
</div>

<div class="footer">
  DecarbPlatform v0.1.0 — Generato il {date} — Engine: ItalianGridEngine (mock) — Dati: IPCC/EEA emission factors
</div>

<script>
const names = [{scenario_names}];
const emissions = [{emissions}];
const costs = [{costs}];
const reductions = [{reductions}];
const barColors = ['#ef4444','#10b981','#8b5cf6','#f59e0b'];
Chart.defaults.color = '#94a3b8';
Chart.defaults.borderColor = '#334155';

new Chart(document.getElementById('emissionsChart'), {{
  type:'bar', data:{{ labels:names, datasets:[{{ data:emissions, backgroundColor:barColors, borderRadius:6 }}] }},
  options:{{ plugins:{{legend:{{display:false}}}}, scales:{{y:{{title:{{display:true,text:'Mt CO₂'}}}}}} }}
}});

new Chart(document.getElementById('costChart'), {{
  type:'bar', data:{{ labels:names, datasets:[{{ data:costs, backgroundColor:barColors.map(c=>c+'99'), borderColor:barColors, borderWidth:2, borderRadius:6 }}] }},
  options:{{ plugins:{{legend:{{display:false}}}}, scales:{{y:{{title:{{display:true,text:'Miliardi €'}}}}}} }}
}});

new Chart(document.getElementById('yearlyChart'), {{
  type:'line', data:{{ labels:[{year_labels}], datasets:[{yearly_datasets}] }},
  options:{{ plugins:{{legend:{{position:'bottom'}}}}, scales:{{y:{{title:{{display:true,text:'Mt CO₂/anno'}}}}}} }}
}});

new Chart(document.getElementById('mixChart'), {{
  type:'bar', data:{{ labels:names, datasets:[{mix_datasets}] }},
  options:{{ plugins:{{legend:{{position:'bottom',labels:{{boxWidth:12}}}}}}, scales:{{x:{{stacked:true}},y:{{stacked:true,title:{{display:true,text:'%'}}}}}} }}
}});

new Chart(document.getElementById('efChart'), {{
  type:'bar', data:{{ labels:[{ef_labels}], datasets:[{{ data:[{ef_values}],
    backgroundColor:[{ef_colors}], borderRadius:4 }}] }},
  options:{{ indexAxis:'y', plugins:{{legend:{{display:false}}}}, scales:{{x:{{title:{{display:true,text:'kg CO₂/kWh'}}}}}} }}
}});

new Chart(document.getElementById('reductionChart'), {{
  type:'doughnut', data:{{ labels:names.slice(1), datasets:[{{ data:reductions.slice(1),
    backgroundColor:barColors.slice(1), borderWidth:0 }}] }},
  options:{{ plugins:{{legend:{{position:'bottom'}}}} }}
}});
</script>
</body>
</html>"#,
        best_name = scenarios[best_idx].0.name,
        best_mt = scenarios[best_idx].1.total_emissions_kg_co2 / 1e9,
        best_reduction = (1.0 - scenarios[best_idx].1.total_emissions_kg_co2 / baseline_emissions) * 100.0,
        total_saved_mt = total_saved_mt,
        cost_saved_b = cost_saved_b,
        scenario_names = scenario_names.join(","),
        emissions = emissions.join(","),
        costs = costs.join(","),
        reductions = reductions.join(","),
        year_labels = year_labels.join(","),
        yearly_datasets = yearly_datasets,
        mix_datasets = mix_datasets,
        ef_labels = ef_labels.join(","),
        ef_values = ef_values.join(","),
        ef_colors = all_sources.iter().map(|s| format!("'{}'", source_color(s))).collect::<Vec<_>>().join(","),
        table_rows = scenarios.iter().enumerate().map(|(i, (s, r))| {
            let mt = r.total_emissions_kg_co2 / 1e9;
            let b = r.total_cost_eur / 1e9;
            let red = (1.0 - r.total_emissions_kg_co2 / baseline_emissions) * 100.0;
            let ef = r.metadata.get("avg_ef").unwrap();
            let sources_str: Vec<&str> = s.energy_system.sources.iter().map(|src| match src {
                EnergySource::Solar => "☀️", EnergySource::Wind => "💨",
                EnergySource::Hydro => "💧", EnergySource::Nuclear => "⚛️",
                EnergySource::NaturalGas => "🔥", EnergySource::Coal => "⬛",
                EnergySource::Biomass => "🌿", EnergySource::Geothermal => "🌋",
                EnergySource::Storage => "🔋",
            }).collect();
            let badge = if red > 80.0 { "badge-green" } else if red > 50.0 { "badge-yellow" } else { "badge-red" };
            let label = if i == best_idx { "Ottimo" } else if red > 50.0 { "Buono" } else { "Alto impatto" };
            format!("<tr><td><strong>{}</strong></td><td>{}</td><td>{:.1}</td><td>{:.1}</td><td>-{:.1}%</td><td>{}</td><td><span class=\"badge {}\">{}</span></td></tr>",
                s.name, sources_str.join(" "), mt, b, red, ef, badge, label)
        }).collect::<Vec<_>>().join("\n        "),
        date = "2026-02-09",
    )
}

#[tokio::main]
async fn main() {
    let scenarios_def = vec![
        scenario(
            "BAU",
            "Business As Usual",
            "Mix attuale proiettato al 2050",
            vec![
                EnergySource::NaturalGas,
                EnergySource::Solar,
                EnergySource::Wind,
                EnergySource::Hydro,
                EnergySource::Coal,
            ],
        ),
        scenario(
            "GREEN",
            "Green Transition",
            "100% rinnovabili entro 2050",
            vec![
                EnergySource::Solar,
                EnergySource::Wind,
                EnergySource::Hydro,
                EnergySource::Geothermal,
                EnergySource::Storage,
            ],
        ),
        scenario(
            "NUCLEAR",
            "Nuclear Renaissance",
            "SMR nucleare + rinnovabili",
            vec![
                EnergySource::Nuclear,
                EnergySource::Solar,
                EnergySource::Wind,
                EnergySource::Hydro,
            ],
        ),
        scenario(
            "HYBRID",
            "Pragmatic Hybrid",
            "Gas come ponte + scale-up rinnovabili",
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

    println!("🔧 Running 4 scenarios...");
    let mut results: Vec<(Scenario, SimulationResult)> = Vec::new();
    for s in scenarios_def {
        let r = engine.run_scenario(&s, &config).await.unwrap();
        println!(
            "  ✓ {} — {:.1} Mt CO₂",
            s.name,
            r.total_emissions_kg_co2 / 1e9
        );
        results.push((s, r));
    }

    let baseline = results[0].1.total_emissions_kg_co2;
    let html = generate_html(&results, baseline);

    let path = std::env::current_dir()
        .unwrap()
        .join("report_dashboard.html");
    std::fs::write(&path, &html).unwrap();
    println!("\n📊 Dashboard generata: {}", path.display());
    println!("🌐 Apertura nel browser...");

    std::process::Command::new("open").arg(&path).spawn().ok();
}
