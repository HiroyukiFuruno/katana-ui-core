from __future__ import annotations



SOURCE_SHA = "9b1dbe07479ceb6fd94bf176d07bf5815345fb30"
READINESS_SCRIPT = "scripts/assert-kuc-release-readiness.py"
REVIEWED_READINESS_SCRIPT_PAIR = (
    "857fb23a4a9ff92c6676cdcf6ad6ddea99708329323d4aedf2b9e437ffe7b0e5",
    "c053692f94166c6346fbcfc33da64e9ef8d729fdf85bcfe6cb9d7e5e00d64dac",
)
ALLOWLIST = frozenset(
    {
        ".github/workflows/test-and-build.yml",
        ".github/workflows/native-ime-contract.yml",
        ".github/workflows/release-preflight.yml",
        ".githooks/pre-commit",
        "Justfile",
        "scripts/hooks/pre_commit_scope.py",
        "scripts/test_hook_policy.py",
        "scripts/test_kuc_guardrails.py",
        "scripts/kuc_guardrails.py",
        "scripts/release/ci_head_reuse.py",
        "scripts/test_ci_head_reuse.py",
        "scripts/test_scoped_ci_contract.py",
        "scripts/release/ci_verification_state.py",
        "scripts/test_ci_verification_state.py",
        "scripts/test_receipt_refresh_subprocess.py",
        "scripts/test_receipt_refresh.py",
        "scripts/test_release_validation_scope.py",
        "scripts/test_review_admission_wait.py",
        READINESS_SCRIPT,
        "scripts/release/verification_state.py",
        "scripts/release/validation_scope.py",
        "scripts/test_release_readiness_routing.py",
        "ci/local-verification.json",
    }
)
WORKFLOWS = {
    ".github/workflows/test-and-build.yml": "Test and Build",
    ".github/workflows/native-ime-contract.yml": "Compile contract",
}
RUNNERS = ("macos-latest", "ubuntu-24.04", "windows-latest")
