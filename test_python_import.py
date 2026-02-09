"""Basic tests for Python module"""
import sys
sys.path.insert(0, 'python')

import decarb
from decarb import OemofEngine, Scenario, SimulationConfig, SimulationResult
from decarb.types import TimeHorizon, EnergySystem, EnergySource

def test_version():
    """Test version string"""
    assert decarb.__version__ == "0.1.0"
    print("✓ Version test passed")

def test_imports():
    """Test all imports work"""
    assert OemofEngine is not None
    assert Scenario is not None
    assert SimulationConfig is not None
    assert SimulationResult is not None
    print("✓ Import test passed")

def test_oemof_engine_creation():
    """Test OemofEngine can be created"""
    engine = OemofEngine(fallback_to_mock=True)
    assert engine is not None
    print("✓ OemofEngine creation test passed")

def test_scenario_validation():
    """Test scenario validation"""
    engine = OemofEngine(fallback_to_mock=True)
    
    scenario = Scenario(
        id="test-001",
        name="Test Scenario",
        description="Test scenario for validation",
        time_horizon=TimeHorizon(
            start_year=2024,
            end_year=2030,
            time_step_hours=8760
        ),
        energy_system=EnergySystem(
            name="TestGrid",
            sources=[EnergySource.SOLAR, EnergySource.WIND],
            emission_factors={
                EnergySource.SOLAR: 0.05,
                EnergySource.WIND: 0.01
            }
        ),
        config=SimulationConfig(
            solver="cbc",
            optimize_emissions=True,
            optimize_costs=True
        )
    )
    
    is_valid = engine.validate_scenario(scenario)
    assert is_valid is True
    print("✓ Scenario validation test passed")

def test_cost_estimation():
    """Test cost estimation"""
    engine = OemofEngine(fallback_to_mock=True)
    
    scenario = Scenario(
        id="test-002",
        name="Cost Test",
        description="Test cost estimation",
        time_horizon=TimeHorizon(
            start_year=2024,
            end_year=2030,
            time_step_hours=8760
        ),
        energy_system=EnergySystem(
            name="TestGrid",
            sources=[EnergySource.SOLAR],
            emission_factors={EnergySource.SOLAR: 0.05}
        ),
        config=SimulationConfig()
    )
    
    cost = engine.estimate_cost(scenario, scenario.config)
    assert "cpu_seconds" in cost
    assert "memory_mb" in cost
    assert "wall_time_seconds" in cost
    assert cost["cpu_seconds"] > 0
    print("✓ Cost estimation test passed")

def test_mock_run():
    """Test mock scenario run"""
    engine = OemofEngine(fallback_to_mock=True)
    
    scenario = Scenario(
        id="test-003",
        name="Mock Run Test",
        description="Test mock execution",
        time_horizon=TimeHorizon(
            start_year=2024,
            end_year=2030,
            time_step_hours=8760
        ),
        energy_system=EnergySystem(
            name="TestGrid",
            sources=[EnergySource.SOLAR],
            emission_factors={EnergySource.SOLAR: 0.05}
        ),
        config=SimulationConfig()
    )
    
    result = engine.run_scenario(scenario, scenario.config)
    assert result.total_emissions_kg_co2 > 0
    assert result.total_cost_eur > 0
    assert result.feasible is True
    assert "mode" in result.metadata
    print("✓ Mock run test passed")

if __name__ == "__main__":
    test_version()
    test_imports()
    test_oemof_engine_creation()
    test_scenario_validation()
    test_cost_estimation()
    test_mock_run()
    print("\n✅ All Python tests passed!")
