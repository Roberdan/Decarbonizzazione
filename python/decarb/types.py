"""Type definitions for DecarbPlatform Python package"""

from dataclasses import dataclass
from typing import Dict, Any, List
from enum import Enum


class EnergySource(Enum):
    """Energy source types"""
    SOLAR = "solar"
    WIND = "wind"
    HYDRO = "hydro"
    NATURAL_GAS = "natural_gas"
    COAL = "coal"
    NUCLEAR = "nuclear"
    BIOMASS = "biomass"
    GEOTHERMAL = "geothermal"
    STORAGE = "storage"


@dataclass
class TimeHorizon:
    """Time horizon for simulation"""
    start_year: int
    end_year: int
    time_step_hours: int


@dataclass
class EnergySystem:
    """Energy system configuration"""
    name: str
    sources: List[EnergySource]
    emission_factors: Dict[EnergySource, float]


@dataclass
class SimulationConfig:
    """Configuration for simulation run"""
    solver: str = "cbc"
    optimize_emissions: bool = True
    optimize_costs: bool = True


@dataclass
class Scenario:
    """Complete scenario for simulation"""
    id: str
    name: str
    description: str
    time_horizon: TimeHorizon
    energy_system: EnergySystem
    config: SimulationConfig


@dataclass
class SimulationResult:
    """Result from simulation execution"""
    total_emissions_kg_co2: float
    total_cost_eur: float
    feasible: bool
    metadata: Dict[str, str]

    def __post_init__(self) -> None:
        """Validate simulation result"""
        if self.total_emissions_kg_co2 < 0:
            raise ValueError("Emissions cannot be negative")
        if self.total_cost_eur < 0:
            raise ValueError("Cost cannot be negative")
