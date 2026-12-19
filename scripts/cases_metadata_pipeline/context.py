from __future__ import annotations
import importlib.util
import sys
from pathlib import Path


MODULE_PATH = Path(__file__).parent.parent / "release" / "metadata_pipeline.py"
SPEC = importlib.util.spec_from_file_location("metadata_pipeline", MODULE_PATH)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)
