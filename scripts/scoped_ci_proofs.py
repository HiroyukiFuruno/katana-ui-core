#!/usr/bin/env python3
"""Prove that scoped results belong to the staged tree."""

from __future__ import annotations

import importlib.util
import json
import unittest
import subprocess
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
class StagedProofTests(unittest.TestCase):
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

    @patch("check_scoped_validation_changed_paths.proof_environment", return_value=PROOF_ENVIRONMENT)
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
            with patch("check_scoped_validation_changed_paths.proof_environment", return_value=changed_environment):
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

    @patch("check_scoped_validation_changed_paths.proof_environment", return_value=PROOF_ENVIRONMENT)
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

    @patch("check_scoped_validation_changed_paths.proof_environment", return_value=PROOF_ENVIRONMENT)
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
