# 🌱 DecarbPlatform

> **⚠️ Disclaimer**: Questo è un progetto dimostrativo realizzato in mezza giornata per un amico.
> Non è production-ready — è un esempio di architettura Rust/Python per simulazioni energetiche.
> I dati di emissione sono semplificati e i risultati delle simulazioni usano un engine mock.

Piattaforma Rust + Python per simulare scenari di **decarbonizzazione del sistema energetico italiano** (2024→2050).

Confronta 4 scenari: Business As Usual, Green Transition (100% rinnovabili), Nuclear Renaissance (SMR + rinnovabili), Pragmatic Hybrid (gas bridge).

![Rust](https://img.shields.io/badge/Rust-2021-orange) ![Python](https://img.shields.io/badge/Python-3.13-blue) ![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-green) ![Tests](https://img.shields.io/badge/tests-72%20passing-brightgreen)

---

## 🚀 Quick Start

```bash
# Clone
git clone https://github.com/roberdan/Decarbonizzazione.git
cd Decarbonizzazione

# Esegui la demo (solo Rust, nessuna dipendenza esterna)
cargo run --example demo_workflow -p decarb-core

# Genera dashboard HTML interattiva (si apre nel browser)
cargo run --example visualize -p decarb-core

# Esegui tutti i test
cargo test --workspace --exclude decarb-py
```

### Con Python (opzionale)

```bash
python3.13 -m venv .venv
source .venv/bin/activate
pip install maturin
maturin develop --manifest-path crates/decarb-py/Cargo.toml

python -c "from decarb._native import TimeHorizon, SimulationConfig; print('✅ OK')"
```

---

## 📊 Cosa fa

Simula la transizione energetica italiana confrontando scenari con diversi mix di fonti:

| Scenario | Fonti | Emissioni (Mt CO₂) | Riduzione vs BAU |
|----------|-------|--------------------:|:----------------:|
| 🔴 Business As Usual | Gas, Solare, Eolico, Idro, Carbone | 230.3 | — |
| 🟢 Green Transition | Solare, Eolico, Idro, Geotermico, Storage | 25.6 | **-88.9%** |
| ⚛️ Nuclear Renaissance | Nucleare, Solare, Eolico, Idro | 17.2 | **-92.5%** |
| 🟡 Pragmatic Hybrid | Gas, Solare, Eolico, Idro, Storage, Geotermico | 85.0 | **-63.1%** |

I fattori di emissione sono basati su dati IPCC/EEA semplificati. Il costo è calcolato con prezzo EU ETS (~85 €/tCO₂).

---

## 🏗️ Architettura

Workspace Cargo con 10 crate:

```
crates/
├── decarb-core       # Domain types: Scenario, EnergySystem, SimulationEngine trait
├── decarb-engine     # EngineOrchestrator, parallel executor, job queue
├── decarb-compute    # Backend abstraction: CPU, CUDA, Metal
├── decarb-data       # DataSource trait per ingestion async
├── decarb-viz        # App desktop egui/wgpu (WIP - bug macOS)
├── decarb-telemetry  # OpenTelemetry + Prometheus metrics
├── decarb-py         # PyO3 bindings Rust↔Python
├── decarb-cli        # CLI binary (clap): run, validate, version
└── decarb-api        # REST API (stub)
```

### Tecnologie

- **Rust 2021** — core logic, simulazioni, parallelismo
- **Python 3.13** — bridge verso OEMOF via PyO3
- **Chart.js** — dashboard HTML interattiva
- **OpenTelemetry** — tracing distribuito
- **Prometheus** — metriche `/metrics`
- **rayon/tokio** — esecuzione parallela scenari
- **egui/wgpu** — GUI nativa (WIP)
- **clap** — CLI

---

## 📁 Struttura progetto

```
.
├── crates/                  # Workspace Rust (10 crate)
├── examples/                # Demo workflow + visualizzatore
├── tests/                   # Integration tests + fixtures
├── python/                  # Python package (OEMOF wrapper)
├── report/                  # Report LaTeX sulla decarbonizzazione
├── docs/adr/                # Architecture Decision Records
├── .github/workflows/       # CI/CD (GitHub Actions)
├── Justfile                 # Task runner (just check, just test, just ci)
└── CHANGELOG.md             # Changelog per wave
```

---

## 🧪 Test

```bash
cargo test --workspace --exclude decarb-py   # 72 test
just test                                     # shortcut
just ci                                       # check + test + lint + fmt
```

**Nota**: `decarb-py` richiede un venv Python 3.13 per i test (vedi Quick Start).

---

## 📝 Come è stato costruito

Questo progetto è stato generato in ~4 ore usando GitHub Copilot CLI come orchestratore:

1. **Piano**: 50 task organizzati in 6 wave (Foundation → Visualization → Parallelization → ...)
2. **Esecuzione**: TDD workflow automatizzato con agenti specializzati
3. **Validazione**: Thor quality gates (7/8 passed)
4. **Risultato**: 6400+ righe Rust, 72 test, dashboard interattiva

È un esempio di come si può prototipare rapidamente un'architettura complessa partendo da zero.

---

## ⚠️ Limitazioni note

- **Engine mock**: le simulazioni usano calcoli semplificati, non OEMOF reale
- **GUI egui**: crash su macOS recente (bug icrate/objc2 in egui 0.27)
- **Wave 4-6**: implementate come stub per espansione futura
- **Dati**: fattori di emissione semplificati, non modellano variabilità stagionale
- **decarb-py**: richiede Python ≤3.13 (PyO3 0.22 non supporta 3.14)

---

## 📄 License

MIT OR Apache-2.0
