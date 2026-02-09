"""OEMOF Wrapper - Bridge between DecarbPlatform and OEMOF.solph

This module provides the OemofEngine class that implements scenario execution
using the OEMOF energy optimization framework.
"""

import logging
from typing import Optional, Dict, Any

# Optional imports
try:
    import pandas as pd
    import numpy as np
    PANDAS_AVAILABLE = True
except ImportError:
    PANDAS_AVAILABLE = False
    pd = None
    np = None

try:
    from oemof import solph
    from oemof.solph import processing, views
    OEMOF_AVAILABLE = True
except ImportError:
    OEMOF_AVAILABLE = False
    solph = None
    logging.warning("oemof.solph not available, OemofEngine will run in mock mode")

from decarb.types import Scenario, SimulationConfig, SimulationResult

logger = logging.getLogger(__name__)


class OemofEngine:
    """
    Simulation engine using OEMOF.solph for energy system optimization.
    
    This class bridges the DecarbPlatform Scenario format to OEMOF's
    energy system model, runs optimization, and returns results.
    """

    def __init__(self, fallback_to_mock: bool = True):
        """
        Initialize OEMOF engine.
        
        Args:
            fallback_to_mock: If True, use mock implementation when OEMOF unavailable
        """
        self.fallback_to_mock = fallback_to_mock
        self.oemof_available = OEMOF_AVAILABLE
        
        if not self.oemof_available and not fallback_to_mock:
            raise RuntimeError("oemof.solph is not available and fallback disabled")
        
        logger.info(f"OemofEngine initialized (OEMOF available: {self.oemof_available})")

    def run_scenario(
        self, 
        scenario: Scenario, 
        config: SimulationConfig
    ) -> SimulationResult:
        """
        Execute a simulation scenario using OEMOF.
        
        Args:
            scenario: The scenario to simulate
            config: Simulation configuration
            
        Returns:
            SimulationResult with emissions, costs, and feasibility
            
        Raises:
            RuntimeError: If simulation fails
        """
        logger.info(f"Running scenario: {scenario.name} (ID: {scenario.id})")
        
        if not self.oemof_available:
            return self._mock_run_scenario(scenario, config)
        
        try:
            # Build OEMOF energy system
            energy_system = self._build_energy_system(scenario)
            
            # Create and solve optimization model
            model = solph.Model(energy_system)
            
            # Solve with specified solver
            model.solve(
                solver=config.solver,
                solve_kwargs={"tee": False}
            )
            
            # Extract results
            results = processing.results(model)
            
            # Calculate metrics
            total_emissions = self._calculate_emissions(results, scenario)
            total_cost = self._calculate_costs(results, scenario)
            feasible = model.solver_results.solver.termination_condition == "optimal"
            
            # Metadata
            metadata = {
                "solver": config.solver,
                "solver_time": str(model.solver_results.solver.wallclock_time),
                "objective_value": str(model.objective()),
            }
            
            return SimulationResult(
                total_emissions_kg_co2=total_emissions,
                total_cost_eur=total_cost,
                feasible=feasible,
                metadata=metadata
            )
            
        except Exception as e:
            logger.error(f"Simulation failed: {e}")
            raise RuntimeError(f"OEMOF simulation failed: {e}")

    def validate_scenario(self, scenario: Scenario) -> bool:
        """
        Validate a scenario without running full simulation.
        
        Args:
            scenario: The scenario to validate
            
        Returns:
            True if scenario is valid, False otherwise
        """
        try:
            # Basic validation
            if not scenario.id or not scenario.name:
                return False
            
            if scenario.time_horizon.start_year >= scenario.time_horizon.end_year:
                return False
            
            if scenario.time_horizon.time_step_hours <= 0:
                return False
            
            if not scenario.energy_system.sources:
                return False
            
            logger.info(f"Scenario {scenario.id} validation passed")
            return True
            
        except Exception as e:
            logger.error(f"Scenario validation failed: {e}")
            return False

    def estimate_cost(
        self, 
        scenario: Scenario, 
        config: SimulationConfig
    ) -> Dict[str, float]:
        """
        Estimate computational cost of running a scenario.
        
        Args:
            scenario: The scenario to estimate
            config: Simulation configuration
            
        Returns:
            Dictionary with cost estimates (cpu_seconds, memory_mb, wall_time_seconds)
        """
        # Simple heuristic based on time horizon and energy sources
        years = scenario.time_horizon.end_year - scenario.time_horizon.start_year
        timesteps = years * 8760 // scenario.time_horizon.time_step_hours
        num_sources = len(scenario.energy_system.sources)
        
        # Rough estimates (would be calibrated based on actual runs)
        cpu_seconds = timesteps * num_sources * 0.01
        memory_mb = timesteps * num_sources * 0.5
        wall_time_seconds = cpu_seconds * 1.5  # Accounting for overhead
        
        return {
            "cpu_seconds": cpu_seconds,
            "memory_mb": memory_mb,
            "wall_time_seconds": wall_time_seconds,
        }

    def _build_energy_system(self, scenario: Scenario) -> Any:
        """
        Build OEMOF energy system from scenario.
        
        This is a simplified implementation. A production version would
        create detailed bus, source, sink, and transformer components.
        """
        if not OEMOF_AVAILABLE or not PANDAS_AVAILABLE:
            return None
        
        # Create date range
        years = scenario.time_horizon.end_year - scenario.time_horizon.start_year
        timesteps = years * 8760 // scenario.time_horizon.time_step_hours
        
        date_range = pd.date_range(
            f"{scenario.time_horizon.start_year}-01-01",
            periods=timesteps,
            freq=f"{scenario.time_horizon.time_step_hours}H"
        )
        
        # Initialize energy system
        energy_system = solph.EnergySystem(timeindex=date_range)
        
        # TODO: Add buses, sources, sinks, transformers based on scenario.energy_system
        # This is a placeholder for the actual implementation
        
        logger.debug(f"Built energy system with {timesteps} timesteps")
        return energy_system

    def _calculate_emissions(self, results: Any, scenario: Scenario) -> float:
        """Calculate total emissions from OEMOF results"""
        # Simplified calculation - production version would sum emissions
        # from all energy sources weighted by their production
        return 1000.0  # Placeholder

    def _calculate_costs(self, results: Any, scenario: Scenario) -> float:
        """Calculate total costs from OEMOF results"""
        # Simplified calculation - production version would sum costs
        # from all components
        return 5000.0  # Placeholder

    def _mock_run_scenario(
        self,
        scenario: Scenario,
        config: SimulationConfig
    ) -> SimulationResult:
        """
        Mock implementation for testing without OEMOF installed.
        """
        logger.warning("Using mock implementation - OEMOF not available")
        
        # Generate deterministic but realistic-looking results
        years = scenario.time_horizon.end_year - scenario.time_horizon.start_year
        num_sources = len(scenario.energy_system.sources)
        
        # Mock calculations
        base_emissions = 1000.0 * years * num_sources
        base_cost = 5000.0 * years * num_sources
        
        return SimulationResult(
            total_emissions_kg_co2=base_emissions,
            total_cost_eur=base_cost,
            feasible=True,
            metadata={
                "solver": config.solver,
                "mode": "mock",
                "warning": "OEMOF not available, using mock results"
            }
        )
