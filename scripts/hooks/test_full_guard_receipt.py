from __future__ import annotations

import importlib.util
import json
import os
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch


MODULE_PATH = Path(__file__).with_name("full_guard_receipt.py")
SPEC = importlib.util.spec_from_file_location("full_guard_receipt", MODULE_PATH)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class FullGuardReceiptTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory(prefix="kuc-full-guard-receipt-")
        self.receipt_temp = tempfile.TemporaryDirectory(prefix="kuc-full-guard-receipt-state-")
        self.repo = Path(self.temp.name)
        self.receipt = Path(self.receipt_temp.name) / "receipt.json"
        subprocess.run(("git", "init", "-q", str(self.repo)), check=True)
        subprocess.run(("git", "-C", str(self.repo), "config", "user.email", "test@example.invalid"), check=True)
        subprocess.run(("git", "-C", str(self.repo), "config", "user.name", "test"), check=True)
        self.write("src/lib.rs", "pub const VALUE: &str = \"base\";\n")
        self.commit("base")
        self.environment = {"os": "test", "tool": "test"}

    def tearDown(self) -> None:
        self.receipt_temp.cleanup()
        self.temp.cleanup()

    def write(self, relative: str, value: str) -> None:
        path = self.repo / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(value, encoding="utf-8")

    def stage(self, value: str = "pub const VALUE: &str = \"candidate\";\n") -> str:
        self.write("src/lib.rs", value)
        subprocess.run(("git", "-C", str(self.repo), "add", "src/lib.rs"), check=True)
        return subprocess.check_output(("git", "-C", str(self.repo), "write-tree"), text=True).strip()

    def commit(self, message: str) -> str:
        subprocess.run(("git", "-C", str(self.repo), "add", "-A"), check=True)
        subprocess.run(("git", "-C", str(self.repo), "commit", "-qm", message), check=True)
        return subprocess.check_output(("git", "-C", str(self.repo), "rev-parse", "HEAD"), text=True).strip()

    def capture_and_commit(self) -> str:
        tree = self.stage()
        MODULE.capture(self.repo, tree, self.receipt, now=100, environment=self.environment)
        return self.commit("candidate")

    def test_captures_an_atomic_full_guard_receipt_for_the_staged_tree(self) -> None:
        head = self.capture_and_commit()
        self.assertEqual(0o600, stat.S_IMODE(self.receipt.stat().st_mode))
        self.assertEqual([], list(self.receipt.parent.glob("*.pending")))
        self.assertTrue(MODULE.accepted(self.repo, head, self.receipt, now=200, environment=self.environment))

    def test_rejects_a_receipt_when_the_staged_tree_does_not_match_the_worktree(self) -> None:
        tree = self.stage()
        self.write("src/lib.rs", "pub const VALUE: &str = \"unstaged\";\n")
        with self.assertRaisesRegex(ValueError, "worktree"):
            MODULE.capture(self.repo, tree, self.receipt, now=100, environment=self.environment)

    def test_rejects_tampered_receipts(self) -> None:
        head = self.capture_and_commit()
        payload = json.loads(self.receipt.read_text(encoding="utf-8"))
        payload["source_tree"] = "0" * 40
        self.receipt.write_text(json.dumps(payload), encoding="utf-8")
        self.assertFalse(MODULE.accepted(self.repo, head, self.receipt, now=200, environment=self.environment))

    def test_rejects_dirty_worktrees(self) -> None:
        head = self.capture_and_commit()
        self.write("src/lib.rs", "pub const VALUE: &str = \"dirty\";\n")
        self.assertFalse(MODULE.accepted(self.repo, head, self.receipt, now=200, environment=self.environment))

    def test_rejects_untracked_worktrees(self) -> None:
        head = self.capture_and_commit()
        self.write("untracked.txt", "dirty\n")
        self.assertFalse(MODULE.accepted(self.repo, head, self.receipt, now=200, environment=self.environment))

    def test_rejects_an_environment_change(self) -> None:
        head = self.capture_and_commit()
        self.assertFalse(MODULE.accepted(self.repo, head, self.receipt, now=200, environment={"os": "other", "tool": "test"}))

    def test_rejects_a_rustflags_change(self) -> None:
        baseline = {"variables": MODULE.environment_variables({"PATH": "/bin", "RUSTFLAGS": "-C opt-level=2"})}
        changed = {"variables": MODULE.environment_variables({"PATH": "/bin", "RUSTFLAGS": "-C opt-level=3"})}
        tree = self.stage()
        MODULE.capture(self.repo, tree, self.receipt, now=100, environment=baseline)
        head = self.commit("candidate")
        self.assertFalse(MODULE.accepted(self.repo, head, self.receipt, now=200, environment=changed))

    def test_rejects_a_home_change(self) -> None:
        cargo_home = Path(self.receipt_temp.name) / "cargo-home"
        cargo_home.mkdir()
        home_one = Path(self.receipt_temp.name) / "home-one"
        home_two = Path(self.receipt_temp.name) / "home-two"
        home_one.mkdir()
        home_two.mkdir()
        with patch.dict(os.environ, {"HOME": str(home_one), "CARGO_HOME": str(cargo_home)}, clear=False):
            tree = self.stage()
            MODULE.capture(self.repo, tree, self.receipt, now=100)
            head = self.commit("candidate")
        with patch.dict(os.environ, {"HOME": str(home_two), "CARGO_HOME": str(cargo_home)}, clear=False):
            self.assertFalse(MODULE.accepted(self.repo, head, self.receipt, now=200))

    def test_binds_cargo_kuc_and_python_environment_variables(self) -> None:
        values = {
            "PATH": "/bin",
            "CARGO_TARGET_DIR": "/tmp/one",
            "KUC_FEATURE_SWITCH": "one",
            "PYTHONPATH": "/tmp/python-one",
        }
        baseline = {"variables": MODULE.environment_variables(values)}
        changed = {"variables": MODULE.environment_variables(values | {"CARGO_TARGET_DIR": "/tmp/two"})}
        self.assertEqual({"CARGO_TARGET_DIR", "KUC_FEATURE_SWITCH", "PYTHONPATH", "PATH"}, set(baseline["variables"]))
        tree = self.stage()
        MODULE.capture(self.repo, tree, self.receipt, now=100, environment=baseline)
        head = self.commit("candidate")
        self.assertFalse(MODULE.accepted(self.repo, head, self.receipt, now=200, environment=changed))

    def test_rejects_llvm_profile_and_c_compiler_drift(self) -> None:
        values = {
            "PATH": "/bin",
            "LLVM_PROFILE_FILE": "/tmp/coverage-%p.profraw",
            "CC": "clang",
            "CC_aarch64_apple_darwin": "clang-targeted",
        }
        baseline = {"variables": MODULE.environment_variables(values)}
        tree = self.stage()
        MODULE.capture(self.repo, tree, self.receipt, now=100, environment=baseline)
        head = self.commit("candidate")
        self.assertFalse(
            MODULE.accepted(
                self.repo,
                head,
                self.receipt,
                now=200,
                environment={"variables": MODULE.environment_variables(values | {"LLVM_PROFILE_FILE": "/tmp/other-%p.profraw"})},
            )
        )
        self.assertFalse(
            MODULE.accepted(
                self.repo,
                head,
                self.receipt,
                now=200,
                environment={"variables": MODULE.environment_variables(values | {"CC": "clang-18"})},
            )
        )
        self.assertFalse(
            MODULE.accepted(
                self.repo,
                head,
                self.receipt,
                now=200,
                environment={"variables": MODULE.environment_variables(values | {"CC_aarch64_apple_darwin": "clang-other"})},
            )
        )

    def test_rejects_cargo_configuration_addition(self) -> None:
        cargo_home = Path(self.receipt_temp.name) / "cargo-home"
        configuration = cargo_home / "config.toml"
        cargo_home.mkdir()
        with patch.dict(os.environ, {"CARGO_HOME": str(cargo_home)}, clear=False):
            tree = self.stage()
            MODULE.capture(self.repo, tree, self.receipt, now=100)
            head = self.commit("candidate")
            self.assertTrue(MODULE.accepted(self.repo, head, self.receipt, now=200))
            configuration.write_text('[build]\ntarget-dir = "target-added"\n', encoding="utf-8")
            self.assertFalse(MODULE.accepted(self.repo, head, self.receipt, now=200))

    def test_rejects_cargo_configuration_deletion(self) -> None:
        cargo_home = Path(self.receipt_temp.name) / "cargo-home"
        configuration = cargo_home / "config.toml"
        cargo_home.mkdir()
        configuration.write_text('[build]\ntarget-dir = "target-before-delete"\n', encoding="utf-8")
        with patch.dict(os.environ, {"CARGO_HOME": str(cargo_home)}, clear=False):
            tree = self.stage()
            MODULE.capture(self.repo, tree, self.receipt, now=100)
            head = self.commit("candidate")
            configuration.unlink()
            self.assertFalse(MODULE.accepted(self.repo, head, self.receipt, now=200))

    def test_rejects_cargo_configuration_content_change(self) -> None:
        cargo_home = Path(self.receipt_temp.name) / "cargo-home"
        configuration = cargo_home / "config.toml"
        cargo_home.mkdir()
        configuration.write_text('[build]\ntarget-dir = "target-before-change"\n', encoding="utf-8")
        with patch.dict(os.environ, {"CARGO_HOME": str(cargo_home)}, clear=False):
            tree = self.stage()
            MODULE.capture(self.repo, tree, self.receipt, now=100)
            head = self.commit("candidate")
            configuration.write_text('[build]\ntarget-dir = "target-after-change"\n', encoding="utf-8")
            self.assertFalse(MODULE.accepted(self.repo, head, self.receipt, now=200))

    def test_reuses_a_receipt_with_the_same_cargo_configuration(self) -> None:
        cargo_home = Path(self.receipt_temp.name) / "cargo-home"
        configuration = cargo_home / "config.toml"
        cargo_home.mkdir()
        configuration.write_text('[build]\ntarget-dir = "target-unchanged"\n', encoding="utf-8")
        with patch.dict(os.environ, {"CARGO_HOME": str(cargo_home)}, clear=False):
            tree = self.stage()
            MODULE.capture(self.repo, tree, self.receipt, now=100)
            head = self.commit("candidate")
            self.assertTrue(MODULE.accepted(self.repo, head, self.receipt, now=200))

    def test_accepts_hook_local_environment_differences(self) -> None:
        pre_commit = {"variables": MODULE.environment_variables({
            "PATH": "/bin",
            "RUSTFLAGS": "-C opt-level=2",
            "KUC_GUARDRAILS_SCOPE": "full",
        })}
        pre_push = {"variables": MODULE.environment_variables({
            "PATH": "/bin",
            "RUSTFLAGS": "-C opt-level=2",
            "KUC_PUSH_CONFIRMED": "1",
        })}
        tree = self.stage()
        MODULE.capture(self.repo, tree, self.receipt, now=100, environment=pre_commit)
        head = self.commit("candidate")
        self.assertTrue(MODULE.accepted(self.repo, head, self.receipt, now=200, environment=pre_push))

    def test_hook_cli_reuses_a_matching_receipt_and_rejects_rustflags_drift(self) -> None:
        tree = self.stage()
        pre_commit_environment = os.environ | {"KUC_GUARDRAILS_SCOPE": "full"}
        subprocess.run(
            (sys.executable, str(MODULE_PATH), "--repo", str(self.repo), "capture", "--tree", tree),
            check=True,
            env=pre_commit_environment,
        )
        head = self.commit("candidate")
        pre_push_environment = pre_commit_environment | {"KUC_PUSH_CONFIRMED": "1"}
        pre_push_environment.pop("KUC_GUARDRAILS_SCOPE", None)
        accepted = subprocess.run(
            (sys.executable, str(MODULE_PATH), "--repo", str(self.repo), "verify", "--commit", head),
            check=False,
            env=pre_push_environment,
        )
        self.assertEqual(0, accepted.returncode)
        fallback = subprocess.run(
            (sys.executable, str(MODULE_PATH), "--repo", str(self.repo), "verify", "--commit", head),
            check=False,
            env=pre_push_environment | {"RUSTFLAGS": "-C opt-level=3"},
        )
        self.assertEqual(1, fallback.returncode)

    def test_rejects_expired_receipts(self) -> None:
        head = self.capture_and_commit()
        self.assertFalse(MODULE.accepted(self.repo, head, self.receipt, now=100 + MODULE.MAX_AGE_SECONDS + 1, environment=self.environment))

    def test_rejects_a_non_full_scope(self) -> None:
        head = self.capture_and_commit()
        payload = json.loads(self.receipt.read_text(encoding="utf-8"))
        payload["scope"] = "automation"
        self.receipt.write_text(json.dumps(payload), encoding="utf-8")
        self.assertFalse(MODULE.accepted(self.repo, head, self.receipt, now=200, environment=self.environment))


if __name__ == "__main__":
    unittest.main()
