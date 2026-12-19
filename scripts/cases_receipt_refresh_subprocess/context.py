from __future__ import annotations
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
REPOSITORY = "owner/repository"
PR_NUMBER = 17
CONFIGURATION_TESTS = (
    ("test_ci_head_reuse.py", ()),
    ("test_metadata_attestation.py", ()),
    ("test_strict_coverage_measure.py", ()),
    ("test_publication_admission.py", ()),
    ("test_scope_receipt.py", ()),
    ("test_pr_ci_full_gate.py", ()),
    ("test_coverage_ci_storage.py", ()),
    ("test_verify_reusable_release_evidence.py", ()),
    ("test_kuc_guardrails.py", ()),
    ("test_ci_verification_state.py", ()),
    ("assert-kuc-release-readiness.py", ("--self-test",)),
    ("assert-kuc-release-readiness.py", ()),
)
DOCUMENTATION_TESTS = (
    ("assert-kuc-guardrails.py", ()),
    ("assert-kuc-release-readiness.py", ()),
    ("assert-root-plan-task-drift.py", ()),
)
