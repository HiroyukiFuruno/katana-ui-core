from __future__ import annotations
from pathlib import Path
from validation_scope import SCOPED_TESTS_BY_SOURCE


ROOT = Path(__file__).resolve().parents[2]
SCOPE_TESTS = (
    "scripts/test_release_validation_scope.py",
    "scripts/test_scoped_ci_contract.py",
)
TESTS_BY_CHANGED_PATH = SCOPED_TESTS_BY_SOURCE
WINDOWS_UNSUPPORTED_TESTS = frozenset({
    "scripts/test_hook_policy.py",
    "scripts/test_receipt_refresh_subprocess.py",
})
DOCUMENTATION_COMMANDS = (
    "scripts/assert-kuc-guardrails.py",
    "scripts/assert-kuc-release-readiness.py",
    "scripts/assert-root-plan-task-drift.py",
)
STAGED_PROOF_RELATIVE = Path("kuc-scoped-validation/staged-proof-v1.json")
