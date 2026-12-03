#!/usr/bin/env python3
"""Keep scoped jobs from replacing required full jobs by accident."""

from __future__ import annotations

import importlib.util
import json
import unittest
import re
import os
import subprocess
import textwrap
import sys
import tempfile
from pathlib import Path
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts/release"))
from validation_scope import AUTOMATION_FILES, SCOPED_TESTS_BY_SOURCE
CHECK_SCOPED_VALIDATION = ROOT / "scripts/release/check-scoped-validation.py"
CHECK_SPEC = importlib.util.spec_from_file_location("check_scoped_validation", CHECK_SCOPED_VALIDATION)
assert CHECK_SPEC and CHECK_SPEC.loader
check_scoped_validation = importlib.util.module_from_spec(CHECK_SPEC)
CHECK_SPEC.loader.exec_module(check_scoped_validation)
PROOF_ENVIRONMENT = (
    {
        "platform": "fixture",
        "python": "3.fixture",
        "python_executable": {"path": "/fixture/python", "sha256": "fixture"},
        "tools": {
            tool: {"path": f"/fixture/{tool}", "sha256": "fixture"}
            for tool in ("rtk", "just", "cargo", "rustc")
        },
        "configured_executables": {},
        "cargo_configuration": [],
        "environment_values": {},
        "cargo": "cargo fixture",
        "rustc": "rustc fixture",
    },
    "fixture-environment-digest",
)
WORKFLOWS = (
    (".github/workflows/test-and-build.yml", "test", "scoped-test", "Test and Build", "Test and Build"),
    (".github/workflows/native-ime-contract.yml", "compile-contract", "scoped-compile-contract", "Compile contract", "Compile contract"),
    (".github/workflows/release-preflight.yml", "full-preflight", "scoped-preflight", "Full release preflight", "Scoped preflight"),
)


def job_block(source: str, job: str) -> str:
    marker = f"  {job}:\n"
    start = source.index(marker)
    next_job = re.search(r"^  [^ \n].*:\n", source[start + len(marker):], re.MULTILINE)
    end = len(source) if next_job is None else start + len(marker) + next_job.start()
    return source[start:end]


class ScopedCiContractTests(unittest.TestCase):
    def test_staged_snapshot_rejects_an_unstaged_tracked_change(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)
            subprocess.run(["git", "init", "--quiet", repo], check=True)
            subprocess.run(["git", "-C", repo, "config", "user.email", "proof@example.invalid"], check=True)
            subprocess.run(["git", "-C", repo, "config", "user.name", "Scoped Proof"], check=True)
            source = repo / "script.py"
            source.write_text("base\n", encoding="utf-8")
            subprocess.run(["git", "-C", repo, "add", "script.py"], check=True)
            subprocess.run(["git", "-C", repo, "-c", "commit.gpgsign=false", "commit", "--quiet", "-m", "base"], check=True)
            source.write_text("unstaged\n", encoding="utf-8")

            with self.assertRaisesRegex(ValueError, "unstaged or untracked"):
                check_scoped_validation.staged_input_snapshot(repo)

    def test_staged_snapshot_rejects_an_unstaged_first_porcelain_row_before_a_staged_row(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)
            subprocess.run(["git", "init", "--quiet", repo], check=True)
            subprocess.run(["git", "-C", repo, "config", "user.email", "proof@example.invalid"], check=True)
            subprocess.run(["git", "-C", repo, "config", "user.name", "Scoped Proof"], check=True)
            for name in ("a.py", "z.py"):
                (repo / name).write_text("base\n", encoding="utf-8")
            subprocess.run(["git", "-C", repo, "add", "a.py", "z.py"], check=True)
            subprocess.run(["git", "-C", repo, "-c", "commit.gpgsign=false", "commit", "--quiet", "-m", "base"], check=True)
            (repo / "z.py").write_text("staged\n", encoding="utf-8")
            subprocess.run(["git", "-C", repo, "add", "z.py"], check=True)
            (repo / "a.py").write_text("unstaged\n", encoding="utf-8")
            status = subprocess.check_output(
                ["git", "-C", repo, "status", "--porcelain=v1", "--untracked-files=all"],
                text=True,
            )
            self.assertTrue(status.startswith(" M a.py\nM  z.py\n"), status)

            with self.assertRaisesRegex(ValueError, "unstaged or untracked"):
                check_scoped_validation.staged_input_snapshot(repo)

    @patch.object(check_scoped_validation, "proof_environment", return_value=PROOF_ENVIRONMENT)
    def test_staged_proof_binds_head_tree_targets_results_and_environment(self, _proof_environment: object) -> None:
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)
            subprocess.run(["git", "init", "--quiet", repo], check=True)
            subprocess.run(["git", "-C", repo, "config", "user.email", "proof@example.invalid"], check=True)
            subprocess.run(["git", "-C", repo, "config", "user.name", "Scoped Proof"], check=True)
            source = repo / "script.py"
            source.write_text("before\n", encoding="utf-8")
            subprocess.run(["git", "-C", repo, "add", "script.py"], check=True)
            subprocess.run(["git", "-C", repo, "-c", "commit.gpgsign=false", "commit", "--quiet", "-m", "base"], check=True)
            source.write_text("after\n", encoding="utf-8")
            subprocess.run(["git", "-C", repo, "add", "script.py"], check=True)
            before = check_scoped_validation.staged_input_snapshot(repo)
            environment = PROOF_ENVIRONMENT

            proof = check_scoped_validation.write_staged_proof(
                repo,
                before,
                environment,
                {"script.py"},
                ("scripts/test_scope.py",),
                [{"command": ["python3", "scripts/test_scope.py"], "exit_code": 0}],
            )

            saved = json.loads(proof.read_text(encoding="utf-8"))
            self.assertEqual(saved["schema_version"], 1)
            self.assertEqual(saved["head"], subprocess.check_output(["git", "-C", repo, "rev-parse", "HEAD"], text=True).strip())
            self.assertEqual(saved["staged_tree"], subprocess.check_output(["git", "-C", repo, "write-tree"], text=True).strip())
            self.assertEqual(saved["changed_paths"], ["script.py"])
            self.assertEqual(saved["targets"], ["scripts/test_scope.py"])
            self.assertEqual(saved["results"], [{"command": ["python3", "scripts/test_scope.py"], "exit_code": 0}])
            self.assertEqual(saved["local_context"], environment[0])
            self.assertEqual(saved["environment_digest"], environment[1])
            proof.unlink()
            with self.assertRaises(ValueError):
                check_scoped_validation.write_staged_proof(
                    repo,
                    before,
                    environment,
                    {"script.py"},
                    ("scripts/test_scope.py",),
                    [{"command": ["python3", "scripts/test_scope.py"], "exit_code": 1}],
                )
            self.assertFalse(proof.exists())
            changed_environment = ({"platform": "different"}, "different")
            with patch.object(check_scoped_validation, "proof_environment", return_value=changed_environment):
                self.assertIsNone(
                    check_scoped_validation.write_staged_proof(
                        repo,
                        before,
                        environment,
                        {"script.py"},
                        ("scripts/test_scope.py",),
                        [{"command": ["python3", "scripts/test_scope.py"], "exit_code": 0}],
                    )
                )
            self.assertFalse(proof.exists())

    @patch.object(check_scoped_validation, "proof_environment", return_value=PROOF_ENVIRONMENT)
    def test_staged_proof_rejects_dirty_worktree(self, _proof_environment: object) -> None:
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)
            subprocess.run(["git", "init", "--quiet", repo], check=True)
            subprocess.run(["git", "-C", repo, "config", "user.email", "proof@example.invalid"], check=True)
            subprocess.run(["git", "-C", repo, "config", "user.name", "Scoped Proof"], check=True)
            source = repo / "script.py"
            source.write_text("base\n", encoding="utf-8")
            subprocess.run(["git", "-C", repo, "add", "script.py"], check=True)
            subprocess.run(["git", "-C", repo, "-c", "commit.gpgsign=false", "commit", "--quiet", "-m", "base"], check=True)
            source.write_text("staged\n", encoding="utf-8")
            subprocess.run(["git", "-C", repo, "add", "script.py"], check=True)
            before = check_scoped_validation.staged_input_snapshot(repo)
            environment = PROOF_ENVIRONMENT
            source.write_text("unstaged\n", encoding="utf-8")

            with self.assertRaises(ValueError):
                check_scoped_validation.write_staged_proof(
                    repo,
                    before,
                    environment,
                    {"script.py"},
                    ("scripts/test_scope.py",),
                    [{"command": ["python3", "scripts/test_scope.py"], "exit_code": 0}],
                )

    @patch.object(check_scoped_validation, "proof_environment", return_value=PROOF_ENVIRONMENT)
    def test_staged_proof_rejects_tree_changed_after_test_start(self, _proof_environment: object) -> None:
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)
            subprocess.run(["git", "init", "--quiet", repo], check=True)
            subprocess.run(["git", "-C", repo, "config", "user.email", "proof@example.invalid"], check=True)
            subprocess.run(["git", "-C", repo, "config", "user.name", "Scoped Proof"], check=True)
            source = repo / "script.py"
            source.write_text("base\n", encoding="utf-8")
            subprocess.run(["git", "-C", repo, "add", "script.py"], check=True)
            subprocess.run(["git", "-C", repo, "-c", "commit.gpgsign=false", "commit", "--quiet", "-m", "base"], check=True)
            source.write_text("first staged input\n", encoding="utf-8")
            subprocess.run(["git", "-C", repo, "add", "script.py"], check=True)
            before = check_scoped_validation.staged_input_snapshot(repo)
            environment = PROOF_ENVIRONMENT
            source.write_text("changed during test\n", encoding="utf-8")
            subprocess.run(["git", "-C", repo, "add", "script.py"], check=True)

            with self.assertRaisesRegex(ValueError, "staged inputs changed"):
                check_scoped_validation.write_staged_proof(
                    repo,
                    before,
                    environment,
                    {"script.py"},
                    ("scripts/test_scope.py",),
                    [{"command": ["python3", "scripts/test_scope.py"], "exit_code": 0}],
                )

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
        for relative, full_job, scoped_job, full_name, scoped_name in WORKFLOWS:
            with self.subTest(relative=relative):
                source = (ROOT / relative).read_text(encoding="utf-8")
                self.assertIn("validation-scope:", source)
                self.assertIn("release/recovery-*", source)
                self.assertIn("release/ci-*", source)
                self.assertIn("release-metadata", source)
                self.assertIn("release/v*", source)
                full = job_block(source, full_job)
                scoped = job_block(source, scoped_job)
                self.assertIn("scope == 'full'", full)
                if full_job == "full-preflight":
                    self.assertIn("needs: [validation-scope, scoped-preflight]", full)
                    self.assertIn("needs.scoped-preflight.result != 'success'", full)
                self.assertIn("scope != 'full'", scoped)
                self.assertIn(f"name: {full_name}", full)
                self.assertIn(f"name: {scoped_name}", scoped)
                self.assertIn("git rev-parse HEAD", scoped)
                self.assertIn("validation_scope.py --base", scoped)
                self.assertIn("git diff --check", scoped)
                self.assertIn("check-scoped-validation.py --base", scoped)
                self.assertIn("--documentation", scoped)
                self.assertIn("Install just for scoped contracts", scoped)
                self.assertIn("taiki-e/install-action@53aaa72a1fed2d5b9189d6d54c38e29bf9be2ab9", scoped)

    def test_metadata_preflight_writes_a_current_head_attestation(self) -> None:
        source = (ROOT / ".github/workflows/release-preflight.yml").read_text(encoding="utf-8")
        scoped = job_block(source, "scoped-preflight")
        self.assertIn("actions: read", source)
        self.assertIn("Install Rust for release metadata attestation", scoped)
        self.assertIn('"$RUNNER_TEMP/kuc-trusted-base/scripts/release/metadata_pipeline.py" attest', scoped)
        self.assertIn('git archive "$PR_BASE_SHA" scripts/release', scoped)
        for argument in ("--base-sha", "--head-sha", "--head-ref", "--repository", "--run-id", "--output"):
            self.assertIn(argument, scoped)
        self.assertIn("kuc-release-metadata-attestation", scoped)
        self.assertIn("metadata-attestation.json", scoped)

    def test_release_preflight_aggregates_candidate_matrix_under_required_name(self) -> None:
        source = (ROOT / ".github/workflows/release-preflight.yml").read_text(encoding="utf-8")
        aggregate = job_block(source, "preflight")
        self.assertIn("name: preflight", aggregate)
        self.assertIn("needs: [validation-scope, full-preflight, strict-coverage, scoped-preflight, native-tools-candidate]", aggregate)
        self.assertIn("if: always()", aggregate)
        self.assertIn("full)", aggregate)
        self.assertIn('test "${FULL_RESULT}" = success', aggregate)
        self.assertIn('test "${COVERAGE_RESULT}" = success', aggregate)
        self.assertIn('"${SCOPE}" == release-metadata', aggregate)
        self.assertIn('"${SCOPED_RESULT}" != success', aggregate)
        self.assertIn('test "${NATIVE_RESULT}" = success', aggregate)
        self.assertIn("automation|documentation|release-metadata)", aggregate)
        self.assertIn('if [[ "${HEAD_REF}" == release/v* ]]; then', aggregate)
        self.assertIn('test "${NATIVE_RESULT}" = skipped', aggregate)

    def test_metadata_admission_waits_for_current_run_before_falling_back(self) -> None:
        for relative in (".github/workflows/release-preflight.yml", ".github/workflows/test-and-build.yml", ".github/workflows/native-ime-contract.yml"):
            source = (ROOT / relative).read_text(encoding="utf-8")
            self.assertIn("for attempt in $(seq 1 36)", source)
            self.assertIn("event=pull_request_target&head_sha=${PR_HEAD_SHA}&per_page=1", source)
            self.assertIn(".status", source)
            self.assertIn("queued || \"$run_status\" == in_progress", source)
            self.assertIn('"$run_status" == completed', source)
            if relative != ".github/workflows/release-preflight.yml":
                self.assertIn('"$run_conclusion" != success', source)
                self.assertIn('"$run_status" == completed', source)
            self.assertNotIn('"$run_created" < "$PR_EVENT_UPDATED_AT"', source)
            self.assertIn('"$run_repository" != "$REPOSITORY"', source)
    def test_release_preflight_aggregate_executes_all_scope_and_candidate_outcomes(self) -> None:
        source = (ROOT / ".github/workflows/release-preflight.yml").read_text(encoding="utf-8")
        aggregate = job_block(source, "preflight")
        match = re.search(r"        run: \|\n((?:          .*\n?)+)", aggregate)
        self.assertIsNotNone(match)
        script = textwrap.dedent(match.group(1))  # type: ignore[union-attr]

        def outcome(scope: str, head_ref: str, full: str, coverage: str, scoped: str, native: str, scoped_failed: str = "false") -> int:
            result = subprocess.run(
                ["bash", "-c", script],
                env={
                    **os.environ,
                    "SCOPE": scope,
                    "HEAD_REF": head_ref,
                    "FULL_RESULT": full,
                    "COVERAGE_RESULT": coverage,
                    "SCOPED_RESULT": scoped,
                    "SCOPED_FAILED": scoped_failed,
                    "NATIVE_RESULT": native,
                },
                capture_output=True,
                text=True,
            )
            return result.returncode

        # Valid routes: full non-release, full release, scoped non-release,
        # and scoped release all have exactly one allowed job-result shape.
        self.assertEqual(outcome("full", "fix/example", "success", "skipped", "skipped", "skipped"), 0)
        self.assertEqual(outcome("full", "release/v0.7.2", "success", "success", "skipped", "success"), 0)
        self.assertEqual(outcome("automation", "release/ci-fix", "skipped", "skipped", "success", "skipped"), 0)
        self.assertEqual(outcome("release-metadata", "release/v0.7.2", "skipped", "skipped", "success", "success"), 0)
        self.assertEqual(outcome("release-metadata", "release/v0.7.2", "success", "success", "success", "success", "true"), 0)
        self.assertNotEqual(outcome("release-metadata", "release/v0.7.2", "skipped", "success", "success", "success", "true"), 0)
        self.assertNotEqual(outcome("release-metadata", "release/v0.7.2", "skipped", "skipped", "success", "success", ""), 0)

        # A failed, cancelled, or skipped required worker cannot be hidden by
        # the aggregate check on either release or non-release routes.
        invalid = (
            # Release full gate must reject every native matrix failure state.
            ("full", "release/v0.7.2", "success", "success", "skipped", "failure"),
            ("full", "release/v0.7.2", "success", "success", "skipped", "cancelled"),
            ("full", "release/v0.7.2", "success", "success", "skipped", "skipped"),
            ("full", "release/v0.7.2", "success", "failure", "skipped", "success"),
            ("full", "release/v0.7.2", "success", "cancelled", "skipped", "success"),
            ("full", "release/v0.7.2", "success", "skipped", "skipped", "success"),
            # Non-release full routes must not run coverage or native jobs.
            ("full", "fix/example", "failure", "skipped", "skipped", "skipped"),
            ("full", "fix/example", "cancelled", "skipped", "skipped", "skipped"),
            ("full", "fix/example", "success", "success", "skipped", "skipped"),
            ("full", "fix/example", "success", "skipped", "skipped", "failure"),
            ("full", "fix/example", "success", "skipped", "skipped", "cancelled"),
            ("full", "fix/example", "success", "skipped", "skipped", "success"),
            # Scoped non-release routes must not accept native failures.
            ("automation", "release/ci-fix", "skipped", "skipped", "failure", "skipped"),
            ("automation", "release/ci-fix", "skipped", "skipped", "cancelled", "skipped"),
            ("automation", "release/ci-fix", "skipped", "skipped", "success", "success"),
            ("automation", "release/ci-fix", "skipped", "skipped", "success", "failure"),
            ("automation", "release/ci-fix", "skipped", "skipped", "success", "cancelled"),
            # Metadata fallback requires both full legs and all native candidates.
            ("release-metadata", "release/v0.7.2", "skipped", "failure", "success", "success"),
            ("release-metadata", "release/v0.7.2", "skipped", "cancelled", "success", "success"),
            ("release-metadata", "release/v0.7.2", "success", "success", "success", "failure", "true"),
            ("release-metadata", "release/v0.7.2", "success", "success", "success", "cancelled", "true"),
            ("release-metadata", "release/v0.7.2", "success", "success", "success", "skipped", "true"),
            # Metadata-scoped success must keep full and coverage skipped and native success.
            ("release-metadata", "release/v0.7.2", "skipped", "skipped", "success", "failure"),
            ("release-metadata", "release/v0.7.2", "skipped", "skipped", "success", "cancelled"),
            ("release-metadata", "release/v0.7.2", "skipped", "skipped", "success", "skipped"),
        )
        for case in invalid:
            with self.subTest(case=case):
                self.assertNotEqual(outcome(*case), 0)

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
