# Research: Simulation of Decarbonization Scenarios for Italy's National Energy System

Date: 2026-02-08

## Scope

- **Goal**: Identify the best open-source framework and data sources to build an energy system simulation model for Italy's decarbonization pathways (2025-2050)
- **Questions to answer**:
  - What open-source energy system models exist and which is best suited for Italy?
  - What data sources are available for the Italian energy system?
  - What are the key policy targets (PNIEC, EU Fit for 55)?
  - What sectors and technologies must the model cover?
  - What is the recommended architecture for the simulation tool?
- **Assumptions**:
  - The tool will be Python-based for accessibility and ecosystem richness
  - Target users are energy analysts and policymakers
  - The model should support scenario comparison (BAU, PNIEC, Net-Zero)
  - Hourly temporal resolution is needed for renewable integration analysis
  - The model must cover electricity, heat, transport, and industry sectors

## Codebase Analysis

- **Files examined**: Empty project - `/Users/roberdan/GitHub/Decarbonizzazione/` contains only `.copilot-tracking/` (empty)
- **Patterns found**: No existing code; greenfield project
- **Dependencies**: None yet; to be determined by chosen approach

## Key Discoveries

### 1. Italy's Current Energy System (2024 Baseline)

| Metric                                | Value                 | Source     |
| ------------------------------------- | --------------------- | ---------- |
| Total electricity consumption         | 312 TWh               | Terna 2024 |
| Renewable share of electricity demand | 41.2%                 | Terna 2024 |
| Fossil fuel share of electricity      | 51%                   | Ember 2024 |
| Total renewable capacity              | 76.6 GW               | Terna 2024 |
| Solar PV installed                    | 37.1 GW               | Terna 2024 |
| Wind installed                        | 13 GW                 | Terna 2024 |
| New renewable capacity added (2024)   | 7,480 MW              | Terna 2024 |
| Storage capacity                      | 5,565 MW / 12,942 MWh | Terna 2024 |
| Total GHG emissions (2023)            | 385 MtCO2eq           | ISPRA      |
| GHG reduction vs 1990                 | -26.4%                | ISPRA      |
| Energy sector share of emissions      | >80%                  | ISPRA      |
| Transport sector emissions share      | 28%                   | ISPRA      |
| Fossil fuel capacity (gas+coal)       | ~57 GW (47% of mix)   | E3G        |

### 2. Policy Targets (PNIEC 2024 + EU)

| Target                             | Value                 | Horizon   |
| ---------------------------------- | --------------------- | --------- |
| Renewable electricity share        | 65%                   | 2030      |
| Total renewable capacity           | 131 GW                | 2030      |
| ETS emissions reduction (vs 2005)  | -66%                  | 2030      |
| Effort Sharing reduction (vs 2005) | -43.7% (EU target)    | 2030      |
| Coal phase-out (mainland)          | Complete              | 2025      |
| Coal phase-out (Sardinia)          | Complete              | 2027-2028 |
| Nuclear capacity (potential)       | 8-16 GW               | 2050      |
| Hydrogen electrolyser capacity     | 5 GW                  | 2030      |
| Hydrogen in final energy demand    | 2% (2030), 20% (2050) | 2030/2050 |
| Net-zero emissions                 | Target                | 2050      |

### 3. Open-Source Energy System Models Evaluated

#### 3a. PyPSA / PyPSA-Eur

- **Repository**: https://github.com/PyPSA/PyPSA (MIT license)
- **Language**: Python (Linopy for optimization)
- **Strengths**: Detailed power network modeling (AC/DC power flow), sector coupling, massive community, PyPSA-Eur includes Italy with bidding zone support, Snakemake workflow, excellent documentation
- **Italy support**: Full Italian data in PyPSA-Eur; single-country extraction via `countries: ['IT']` config; Italian bidding zones from ENTSO-E properly handled
- **Solvers**: HiGHS (open-source), Gurobi, CPLEX
- **Weaknesses**: Steep learning curve; full model is resource-intensive; primarily European focus requires extraction for Italy-only
- **Key ref**: https://pypsa-eur.readthedocs.io/

#### 3b. oemof (Open Energy Modelling Framework)

- **Repository**: https://github.com/oemof/oemof (MIT license)
- **Language**: Python (Pyomo for optimization)
- **Strengths**: Highly modular, flexible graph-based modeling, multi-sector (electricity/heat/gas/mobility), both dispatch and investment modes, active community
- **Italy support**: Used in research for Italian energy system 2020-2050 horizon with multi-vector, multi-sector approach; benchmarked against Terna data with excellent alignment
- **Weaknesses**: Less specialized for power network physics; requires more manual setup; smaller pre-built model ecosystem
- **Key ref**: https://oemof.readthedocs.io/

#### 3c. Calliope

- **Repository**: https://github.com/calliope-project/calliope (Apache 2.0)
- **Language**: Python (Pyomo for optimization)
- **Strengths**: Clean YAML/CSV model definition (no coding needed), high spatial resolution (up to NUTS3), hourly resolution, Euro-Calliope covers all Europe, SPORES method for exploring near-optimal solutions
- **Italy support**: SPORES study applied specifically to Italy's power system decarbonization by 2050; Euro-Calliope includes Italy at national and regional level
- **Weaknesses**: LP only (no integer variables), less power network detail, smaller community than PyPSA
- **Key ref**: https://www.callio.pe/

#### 3d. EnergyScope

- **Repository**: https://github.com/energyscope/EnergyScope (open-source)
- **Language**: AMPL/Python hybrid
- **Strengths**: Whole-energy system, 30+ year pathway optimization, hourly resolution, fast computation (~15 min on laptop), investment pathway tracking
- **Italy support**: Applied to Italy in published research (EnergyScope Pathway for Italian energy transition); Italian data available in research context
- **Weaknesses**: AMPL dependency (less Python-native), smaller community, primary case studies are Belgium/Switzerland
- **Key ref**: https://energyscope.readthedocs.io/

### 4. Data Sources for Italy

| Source                     | Data Type                                              | URL                                                   |
| -------------------------- | ------------------------------------------------------ | ----------------------------------------------------- |
| **Terna Open Data**        | Generation, demand, capacity, storage (quarter-hourly) | https://dati.terna.it/                                |
| **GSE**                    | Renewable statistics, incentive data                   | https://www.gse.it/dati-e-scenari/statistiche         |
| **ISPRA**                  | GHG emissions inventory (1990-present)                 | https://emissioni.sina.isprambiente.it/               |
| **ENTSO-E**                | Pan-European generation, capacity, flows               | https://transparency.entsoe.eu/                       |
| **Ember**                  | Electricity generation mix (CC-BY-4.0)                 | https://ember-energy.org/countries-and-regions/italy/ |
| **IRENA**                  | Renewable energy capacity/generation statistics        | https://www.irena.org/Data                            |
| **Open Power System Data** | Consolidated power system data                         | https://open-power-system-data.org/                   |
| **PNIEC**                  | Policy scenarios, targets                              | https://www.mase.gov.it/                              |
| **ERA5 (ECMWF)**           | Weather data for renewable generation profiles         | https://cds.climate.copernicus.eu/                    |

### 5. Key Sectors to Model

1. **Power sector**: Electricity generation, grid, storage (largest lever: -64% emissions since 1990)
2. **Transport**: 28% of national emissions, +7% since 1990 (critical gap)
3. **Buildings (residential/commercial)**: 18% of emissions, heating electrification needed
4. **Industry**: 13% of emissions, hard-to-abate sectors (steel, cement, refining)
5. **Hydrogen/Power-to-X**: Cross-cutting, crucial for sector coupling and seasonal storage

### 6. Technologies to Include

- **Renewables**: Solar PV (utility + rooftop), onshore wind, offshore wind, hydroelectric, geothermal, biomass/biogas
- **Conventional**: CCGT, OCGT, coal (phase-out), oil (residual)
- **Nuclear**: SMR and Gen III+ (potential from 2035)
- **Storage**: Li-ion batteries, pumped hydro, hydrogen storage (seasonal)
- **Sector coupling**: Heat pumps, electric vehicles, electrolyzers, fuel cells
- **Grid**: Transmission expansion, interconnections (France, Switzerland, Austria, Slovenia, Greece, North Africa)
- **CCS/CCUS**: For hard-to-abate industry and blue hydrogen
- **Demand-side**: Energy efficiency, demand response, building retrofits

## Recommended Approach

**Selected**: PyPSA / PyPSA-Eur as primary framework

**Rationale**:

1. **Most complete Italy coverage**: PyPSA-Eur already includes full Italian data (bidding zones, network topology, generation fleet, renewable potentials, demand profiles) with documented single-country extraction
2. **Sector coupling**: PyPSA-Eur-Sec adds transport, heating, industry, hydrogen - essential for whole-system decarbonization analysis
3. **Active development**: Largest community among open-source energy models, frequent releases, institutional backing (TU Berlin + Open Energy Transition)
4. **Proven at scale**: Used by EIEE (Italian institute) for policy analysis and European Commission studies
5. **Reproducible workflow**: Snakemake pipeline ensures reproducibility from raw data to results
6. **Open solver support**: HiGHS solver (open-source) is now competitive with commercial solvers for LP/MIP
7. **Scenario analysis**: Built-in support for CO2 constraints, technology cost sensitivities, policy scenarios

**Implementation sketch** (high-level steps, NOT code):

1. **Project setup**: Initialize Python project with pixi/conda environment, clone PyPSA-Eur
2. **Italy extraction**: Configure PyPSA-Eur for Italy-only (`countries: ['IT']`) with appropriate spatial resolution (6-37 nodes for Italian bidding zones)
3. **Data integration**: Supplement with latest Terna/GSE 2024 data for baseline calibration
4. **Scenario definition**: Define 3-4 scenarios:
   - **BAU** (Business As Usual): Current policies trajectory
   - **PNIEC**: Official Italian plan targets (131 GW renewables, 65% RE share by 2030)
   - **Net-Zero 2050**: Full decarbonization with sector coupling
   - **Nuclear variant**: Net-Zero with 8-16 GW nuclear from 2035
5. **Model calibration**: Validate 2024 baseline against Terna data (generation mix, capacity, flows)
6. **Scenario runs**: Optimize each scenario for cost-minimal system meeting CO2 constraints
7. **Results analysis**: Dashboard with comparative visualizations (capacity mix, generation mix, emissions trajectory, costs, curtailment)
8. **Sensitivity analysis**: Technology cost ranges, weather years, demand growth

## Alternatives Considered

| Approach                     | Pros                                                                                             | Cons                                                                                         | Rejected Because                                                                                |
| ---------------------------- | ------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| **oemof (custom model)**     | Maximum flexibility, clean Python API, proven for Italy                                          | Requires building Italy model from scratch, no pre-built national dataset, smaller community | Higher development effort for equivalent functionality; no ready-made Italy dataset             |
| **Calliope / Euro-Calliope** | Clean YAML interface (no coding), SPORES for near-optimal exploration, Italy SPORES study exists | LP only (no unit commitment), less network detail, smaller community                         | Less suitable for detailed grid analysis; PyPSA offers same spatial coverage with more features |
| **EnergyScope**              | Fast computation, pathway optimization, whole-energy-system                                      | AMPL dependency, smaller community, primary focus Belgium/Switzerland                        | Non-Python-native core; less mature ecosystem for Italy                                         |
| **Custom Python model**      | Full control, tailored to needs                                                                  | Enormous development effort, reinventing the wheel, validation challenges                    | Would take months to replicate what PyPSA-Eur already provides                                  |

## Open Questions

1. **Spatial resolution**: Should we use 6 nodes (Italian bidding zones) or higher resolution (NUTS3)? Higher resolution = more accurate but slower. Recommend starting with bidding zones (6 nodes).
2. **Temporal scope**: Full year at hourly resolution, or representative periods (typical days/weeks)? PyPSA-Eur supports both. Recommend full year for first pass.
3. **Weather year**: Which reference year for renewable profiles? 2013 (PyPSA-Eur default) or multi-year average?
4. **Solver**: HiGHS (free) vs Gurobi (faster but commercial license needed). HiGHS is sufficient for Italy-only model.
5. **Nuclear scenarios**: How detailed should nuclear modeling be? SMR vs large reactor cost assumptions vary significantly.
6. **Dashboard technology**: Streamlit vs Dash vs Jupyter notebooks for interactive results? Depends on target audience.
7. **Hydrogen modeling depth**: Simple (electrolyzer + storage + fuel cell) or detailed (pipeline network, import terminals, industrial demand nodes)?
8. **Target users**: Researchers, policymakers, or general public? Determines UI complexity.

## References

### Academic Papers

- Limpens et al. (2024), "EnergyScope Pathway: An open-source model to optimise the energy transition pathways" - ScienceDirect
- Lombardi et al. (2021), "Deep decarbonisation of regional energy systems: A novel modelling approach and its application to the Italian energy transition" - Renewable and Sustainable Energy Reviews
- Duic et al. (2024), "Optimal decarbonisation pathways for the Italian energy system" - Applied Energy
- Pickering & Pfenninger (2021), SPORES method applied to Italy - Calliope
- Brown et al. (2018), "PyPSA: Python for Power System Analysis" - JORS

### Institutional Sources

- [PNIEC 2024 - MASE](https://www.mase.gov.it/portale/documents/d/guest/pniec_2024_revfin_01072024-pdf)
- [ECCO Climate - PNIEC Progress Report 2025](https://eccoclimate.org/wp-content/uploads/2025/11/PNIEC-2025_4.pdf)
- [ISPRA - Inventario Nazionale Emissioni](https://emissioni.sina.isprambiente.it/inventario-nazionale/)
- [Terna - Portale Dati](https://dati.terna.it/)
- [GSE - Statistiche](https://www.gse.it/dati-e-scenari/statistiche)
- [IEA - Italy 2023 Energy Policy Review](https://iea.blob.core.windows.net/assets/71b328b3-3e5b-4c04-8a22-3ead575b3a9a/Italy_2023_EnergyPolicyReview.pdf)
- [Ember - Italy](https://ember-energy.org/countries-and-regions/italy/)
- [IRENA - Data](https://www.irena.org/Data)

### Open-Source Tools

- [PyPSA](https://github.com/PyPSA/PyPSA) | [PyPSA-Eur](https://github.com/PyPSA/pypsa-eur) | [Docs](https://pypsa-eur.readthedocs.io/)
- [oemof](https://github.com/oemof/oemof) | [Docs](https://oemof.readthedocs.io/)
- [Calliope](https://github.com/calliope-project/calliope) | [Docs](https://www.callio.pe/)
- [EnergyScope](https://github.com/energyscope/EnergyScope) | [Docs](https://energyscope.readthedocs.io/)
- [MESSpy (Univ. Florence)](https://github.com/pielube/MESSpy)
