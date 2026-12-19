import importlib.util
from pathlib import Path


P = Path(__file__).resolve().parents[2] / "scripts/release/verification_state.py"
S = importlib.util.spec_from_file_location("state", P); state = importlib.util.module_from_spec(S); S.loader.exec_module(state)
ROOT = P.parents[2]
LOCAL_CONTEXT = {"platform": "darwin", "python": "fixture"}
LOCAL_ENVIRONMENT = state.context_digest(LOCAL_CONTEXT)
