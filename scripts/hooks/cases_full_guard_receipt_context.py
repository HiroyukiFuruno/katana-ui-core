from __future__ import annotations
import importlib.util
from pathlib import Path


MODULE_PATH = Path(__file__).with_name("full_guard_receipt.py")
SPEC = importlib.util.spec_from_file_location("full_guard_receipt", MODULE_PATH)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)
