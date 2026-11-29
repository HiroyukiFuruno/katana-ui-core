#!/usr/bin/env python3
"""Keep scoped jobs from replacing required full jobs by accident."""

from __future__ import annotations

import importlib.util
import unittest
import re
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts/release"))
from validation_scope import AUTOMATION_FILES, SCOPED_TESTS_BY_SOURCE
CHECK_SCOPED_VALIDATION = ROOT / "scripts/release/check-scoped-validation.py"
CHECK_SPEC = importlib.util.spec_from_file_location("check_scoped_validation", CHECK_SCOPED_VALIDATION)
assert CHECK_SPEC and CHECK_SPEC.loader
check_scoped_validation = importlib.util.module_from_spec(CHECK_SPEC)
CHECK_SPEC.loader.exec_module(check_scoped_validation)
WORKFLOWS = (
    (".github/workflows/test-and-build.yml", "test", "scoped-test", "Test and Build"),
    (".github/workflows/native-ime-contract.yml", "compile-contract", "scoped-compile-contract", "Compile contract"),
    (".github/workflows/release-preflight.yml", "preflight", "scoped-preflight", "preflight"),
)


def job_block(source: str, job: str) -> str:
    marker = f"  {job}:\n"
    start = source.index(marker)
    next_job = re.search(r"^  [^ \n].*:\n", source[start + len(marker):], re.MULTILINE)
    end = len(source) if next_job is None else start + len(marker) + next_job.start()
    return source[start:end]


class ScopedCiContractTests(unittest.TestCase):
    def test_windows_scoped_runner_omits_only_posix_receipt_protocol(self) -> None:
        changed = {"scripts/release/verification_state.py"}
        linux = check_scoped_validation.selected_tests(changed, platform="linux")
        windows = check_scoped_validation.selected_tests(changed, platform="win32")
        self.assertIn("scripts/test_receipt_refresh_subprocess.py", linux)
        self.assertNotIn("scripts/test_receipt_refresh_subprocess.py", windows)
        self.assertIn("scripts/test_receipt_refresh.py", windows)

    def test_windows_scoped_runner_omits_posix_hook_execution(self) -> None:
        changed = {".githooks/pre-commit"}
        for platform in ("linux", "darwin"):
            self.assertIn("scripts/test_hook_policy.py", check_scoped_validation.selected_tests(changed, platform=platform))
        windows = check_scoped_validation.selected_tests(changed, platform="win32")
        self.assertNotIn("scripts/test_hook_policy.py", windows)
        self.assertIn("scripts/test_scoped_ci_contract.py", windows)

    def test_scoped_recovery_jobs_preserve_required_names_and_recheck_source(self) -> None:
        for relative, full_job, scoped_job, check_name in WORKFLOWS:
            with self.subTest(relative=relative):
                source = (ROOT / relative).read_text(encoding="utf-8")
                self.assertIn("validation-scope:", source)
                self.assertIn("release/recovery-*", source)
                self.assertIn("release/ci-*", source)
                full = job_block(source, full_job)
                scoped = job_block(source, scoped_job)
                self.assertIn("scope == 'full'", full)
                self.assertIn("scope != 'full'", scoped)
                self.assertIn(f"name: {check_name}", full)
                self.assertIn(f"name: {check_name}", scoped)
                self.assertIn("git rev-parse HEAD", scoped)
                self.assertIn("validation_scope.py --base", scoped)
                self.assertIn("git diff --check", scoped)
                self.assertIn("check-scoped-validation.py --base", scoped)
                self.assertIn("--documentation", scoped)
                self.assertIn("Install just for scoped contracts", scoped)
                self.assertIn("taiki-e/install-action@53aaa72a1fed2d5b9189d6d54c38e29bf9be2ab9", scoped)

    def test_recovery_release_contract_remains_source_bound(self) -> None:
        source = (ROOT / ".github/workflows/release.yml").read_text(encoding="utf-8")
        self.assertIn("candidate-admission:", source)
        self.assertIn("needs: candidate-admission", source)
        self.assertIn("assert-publication-admission.py", source)
        self.assertIn("verify-reusable-release-evidence.py", source)
        self.assertNotIn("run: just VERSION=", source)

    def test_every_automation_source_has_a_local_test_mapping(self) -> None:
        mappings = SCOPED_TESTS_BY_SOURCE
        self.assertEqual(set(mappings), AUTOMATION_FILES)
        for source, tests in mappings.items():
            with self.subTest(source=source):
                self.assertTrue(tests)
                for test in tests:
                    self.assertTrue((ROOT / test).is_file(), test)


if __name__ == "__main__":
    unittest.main()
