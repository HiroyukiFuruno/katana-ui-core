#!/usr/bin/env python3
from __future__ import annotations

import importlib.util
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
from pathlib import Path


MODULE_PATH = Path(__file__).parent / "release" / "ci_head_reuse.py"
SPEC = importlib.util.spec_from_file_location("ci_head_reuse", MODULE_PATH)
assert SPEC and SPEC.loader
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)
import ci_head_reuse_command as commands


class CiHeadReuseTests(unittest.TestCase):
    def test_existing_executable_mode_is_allowed_but_mode_change_is_rejected(self) -> None:
        unchanged_mode = b":100755 100755 aaaaaaa bbbbbbb M\0.githooks/pre-commit\0"
        changed_mode = b":100644 100755 aaaaaaa bbbbbbb M\0.githooks/pre-commit\0"
        with patch.object(commands.subprocess, "check_output", return_value=unchanged_mode):
            self.assertEqual({".githooks/pre-commit"}, MODULE.changed_paths(Path("."), "a", "b"))
        with patch.object(commands.subprocess, "check_output", return_value=changed_mode):
            with self.assertRaises(ValueError):
                MODULE.changed_paths(Path("."), "a", "b")

    def test_command_reads_utf8_output_independently_of_system_locale(self) -> None:
        self.assertEqual("日本語", commands.command(sys.executable, "-c", "print('日本語')", cwd=Path(".")))

    def test_real_git_raw_diff_detects_modifications_and_rejects_deletion(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)
            def git(*args):
                return subprocess.run(["git", *args], cwd=repo, check=True, capture_output=True, text=True).stdout.strip()
            git("init", "-q")
            git("config", "user.name", "fixture")
            git("config", "user.email", "fixture@example.invalid")
            (repo / "example.txt").write_text("before\n", encoding="utf-8")
            git("add", ".")
            git("-c", "commit.gpgsign=false", "commit", "-qm", "base")
            base = git("rev-parse", "HEAD")
            (repo / "example.txt").write_text("after\n", encoding="utf-8")
            git("add", ".")
            git("-c", "commit.gpgsign=false", "commit", "-qm", "change")
            changed = git("rev-parse", "HEAD")
            self.assertEqual({"example.txt"}, MODULE.changed_paths(repo, base, changed))
            (repo / "example.txt").unlink()
            git("add", "-A")
            git("-c", "commit.gpgsign=false", "commit", "-qm", "delete")
            with self.assertRaises(ValueError):
                MODULE.changed_paths(repo, changed, git("rev-parse", "HEAD"))

    def test_reviewed_readiness_script_pair_accepts_only_the_exact_mutation(self) -> None:
        old_source = b"#!/usr/bin/env python3\nOLD_READINESS_FIXTURE = True\n"
        current_source = b"#!/usr/bin/env python3\nCURRENT_READINESS_FIXTURE = True\n"
        original_pair = commands.REVIEWED_READINESS_SCRIPT_PAIR
        commands.REVIEWED_READINESS_SCRIPT_PAIR = (
            commands.hashlib.sha256(old_source).hexdigest(),
            commands.hashlib.sha256(current_source).hexdigest(),
        )
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)

            def git(*args: str) -> str:
                return subprocess.run(
                    ["git", *args], cwd=repo, check=True, capture_output=True, text=True
                ).stdout.strip()

            try:
                git("init", "-q")
                git("config", "user.name", "fixture")
                git("config", "user.email", "fixture@example.invalid")
                readiness = repo / MODULE.READINESS_SCRIPT
                readiness.parent.mkdir(parents=True)
                readiness.write_bytes(old_source)
                git("add", ".")
                git("-c", "commit.gpgsign=false", "commit", "-qm", "old readiness")
                old_sha = git("rev-parse", "HEAD")
                readiness.write_bytes(current_source)
                git("add", ".")
                git("-c", "commit.gpgsign=false", "commit", "-qm", "reviewed readiness")
                reviewed_sha = git("rev-parse", "HEAD")
                self.assertTrue(MODULE.reviewed_readiness_script_pair(repo, old_sha, reviewed_sha))
                readiness.write_bytes(current_source + b"\n# mutation\n")
                git("add", ".")
                git("-c", "commit.gpgsign=false", "commit", "-qm", "unreviewed readiness")
                self.assertFalse(
                    MODULE.reviewed_readiness_script_pair(repo, old_sha, git("rev-parse", "HEAD"))
                )
            finally:
                commands.REVIEWED_READINESS_SCRIPT_PAIR = original_pair

    def test_reuse_requires_synthetic_merge_sha(self) -> None:
        failures, evidence = MODULE.verify(Path("."), "owner/repo", "b" * 40, 166)
        self.assertTrue(failures)
        self.assertEqual({}, evidence)

    def test_allowlist_is_explicit_and_does_not_admit_product_sources(self) -> None:
        self.assertIn("scripts/test_receipt_refresh_subprocess.py", MODULE.ALLOWLIST)
        self.assertIn("scripts/test_release_validation_scope.py", MODULE.ALLOWLIST)
        self.assertNotIn("Cargo.lock", MODULE.ALLOWLIST)
        self.assertNotIn("crates/katana-ui-core/src/lib.rs", MODULE.ALLOWLIST)

    def test_required_workflows_and_three_runner_labels_are_fixed(self) -> None:
        self.assertEqual(("macos-latest", "ubuntu-24.04", "windows-latest"), MODULE.RUNNERS)
        self.assertEqual("Test and Build", MODULE.WORKFLOWS[".github/workflows/test-and-build.yml"])
        self.assertEqual("Compile contract", MODULE.WORKFLOWS[".github/workflows/native-ime-contract.yml"])

    def test_extracts_actual_runner_image_log_shape(self) -> None:
        original = commands.command
        try:
            commands.command = lambda *_args, **_kwargs: "##[group]Runner Image\nImage: Ubuntu\nVersion: 20261122.23.1\nrustc 1.100.1 (20ddd0171 2026-11-25)"
            self.assertEqual(("20261122.23.1", "rustc 1.100.1 (20ddd0171 2026-11-25)"), MODULE.environment_from_log(1, {"id": 2}, Path(".")))
        finally:
            commands.command = original

    def test_workflows_fetch_history_and_fallback_inside_required_jobs(self) -> None:
        root = Path(__file__).resolve().parents[1]
        for relative in MODULE.WORKFLOWS:
            source = (root / relative).read_text(encoding="utf-8")
            self.assertIn("fetch-depth: 0", source)
            self.assertIn("Decide whether this runner can reuse prior CI evidence", source)
            self.assertIn("steps.reuse.outputs.reuse != 'true'", source)
            self.assertIn("--github-output", source)

    def test_missing_detached_source_is_fetched_by_exact_sha(self) -> None:
        source = Path(commands.__file__).read_text(encoding="utf-8")
        self.assertIn('"fetch", "--no-tags", "origin", SOURCE_SHA', source)

    def test_successful_jobs_requires_the_current_pull_request_and_all_three_runners(self) -> None:
        run = {
            "id": 123,
            "event": "pull_request",
            "status": "completed",
            "conclusion": "success",
            "head_sha": MODULE.SOURCE_SHA,
            "repository": {"full_name": "owner/repo"},
            "pull_requests": [{"number": 166}],
            "path": ".github/workflows/test-and-build.yml",
        }
        original = commands.github
        try:
            commands.github = lambda *_args, **_kwargs: {"jobs": [
                {"name": f"Test and Build ({runner})", "status": "completed", "conclusion": "success"}
                for runner in MODULE.RUNNERS
            ]}
            self.assertEqual([], MODULE.successful_jobs(run, ".github/workflows/test-and-build.yml", "Test and Build", Path("."), "owner/repo", 166)[0])
            self.assertTrue(MODULE.successful_jobs(run, ".github/workflows/test-and-build.yml", "Test and Build", Path("."), "owner/repo", 167)[0])
        finally:
            commands.github = original


if __name__ == "__main__":
    unittest.main()
