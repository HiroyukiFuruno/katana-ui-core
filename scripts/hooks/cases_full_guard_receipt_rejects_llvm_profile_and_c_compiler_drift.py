from __future__ import annotations
import json
import os
import subprocess
import sys
from pathlib import Path
from unittest.mock import patch
from cases_full_guard_receipt_context import MODULE, MODULE_PATH


class RejectsLlvmProfileAndCCompilerDriftMethods:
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
