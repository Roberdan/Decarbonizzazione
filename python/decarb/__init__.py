"""DecarbPlatform Python Package

Provides Python bindings for decarbonization simulation platform.
Integrates OEMOF energy optimization with Rust-based core.
"""

__version__ = "0.1.0"
__author__ = "DecarbPlatform Team"

from decarb.oemof_wrapper import OemofEngine
from decarb.types import Scenario, SimulationConfig, SimulationResult

__all__ = [
    "OemofEngine",
    "Scenario",
    "SimulationConfig",
    "SimulationResult",
    "__version__",
]