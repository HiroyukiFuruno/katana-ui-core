from __future__ import annotations
import importlib.util
from pathlib import Path
import sys


ROOT = Path(__file__).resolve().parents[2]
PATH = ROOT / "scripts/release/trusted_metadata_admission.py"
SPEC = importlib.util.spec_from_file_location("trusted_metadata_verification", PATH)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)
