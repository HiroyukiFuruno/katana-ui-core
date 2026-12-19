from __future__ import annotations
import importlib.util
from pathlib import Path
import sys


ROOT = Path(__file__).resolve().parents[1]
REPO = ROOT.parent
MODULE_PATH = ROOT / "release" / "native_candidate_artifacts.py"
SPEC = importlib.util.spec_from_file_location("native_candidate_artifacts", MODULE_PATH)
assert SPEC and SPEC.loader
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)
