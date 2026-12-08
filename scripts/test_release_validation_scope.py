#!/usr/bin/env python3
from __future__ import annotations

import subprocess
import sys
import tempfile
import unittest
from unittest import mock
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts/release"))
import validation_scope
from validation_scope import AUTOMATION_FILES, scope


class ValidationScopeTests(unittest.TestCase):
    def test_only_reviewed_readiness_change_is_scoped(self) -> None:
        with mock.patch.object(validation_scope.subprocess, "check_output", side_effect=[b"old", b"new"]), mock.patch.object(validation_scope, "REVIEWED_READINESS_PAIR", (validation_scope.hashlib.sha256(b"old").hexdigest(), validation_scope.hashlib.sha256(b"new").hexdigest())):
            self.assertTrue(validation_scope.readiness_change_is_scoped(["git"], "old", "new"))
        with mock.patch.object(validation_scope.subprocess, "check_output", side_effect=[b"old", b"other"]):
            self.assertFalse(validation_scope.readiness_change_is_scoped(["git"], "old", "new"))

    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory(prefix="kuc-release-scope-")
        self.repo = Path(self.temp.name)
        subprocess.run(["git", "init", "-q", str(self.repo)], check=True)
        subprocess.run(["git", "-C", str(self.repo), "config", "user.email", "test@example.invalid"], check=True)
        subprocess.run(["git", "-C", str(self.repo), "config", "user.name", "test"], check=True)
        self.write("Cargo.lock", "locked\n")
        self.write("scripts/release/validation_scope.py", "base\n")
        self.write(
            "Justfile",
            "kuc-guardrails:\n    python3 scripts/test_coverage_xvfb.py\n",
        )
        self.commit("base")
        self.base = self.head()

    def tearDown(self) -> None:
        self.temp.cleanup()

    def write(self, relative: str, text: str) -> None:
        path = self.repo / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def append(self, relative: str, text: str) -> None:
        path = self.repo / relative
        path.write_text(path.read_text(encoding="utf-8") + text, encoding="utf-8")

    def commit(self, message: str) -> None:
        subprocess.run(["git", "-C", str(self.repo), "add", "."], check=True)
        subprocess.run(["git", "-C", str(self.repo), "commit", "-qm", message], check=True)

    def head(self) -> str:
        return subprocess.check_output(["git", "-C", str(self.repo), "rev-parse", "HEAD"], text=True).strip()

    def test_allowlist_change_is_automation(self) -> None:
        path = "scripts/release/validation_scope.py"
        self.write(path, "changed\n")
        self.commit("tool")
        self.assertEqual(scope(self.repo, self.base, self.head()), "automation")

    def test_allowlist_staged_change_is_automation(self) -> None:
        path = "scripts/release/validation_scope.py"
        self.write(path, "staged\n")
        subprocess.run(["git", "-C", str(self.repo), "add", path], check=True)
        self.assertEqual(validation_scope.staged_scope(self.repo), "automation")

    def test_empty_staged_change_requires_full_validation(self) -> None:
        self.assertEqual(validation_scope.staged_scope(self.repo), "full")

    def test_v070_recovery_tooling_set_is_automation(self) -> None:
        paths = (
            ".github/workflows/release.yml",
            ".github/workflows/native-ime-contract.yml",
            "Justfile",
            "scripts/release/package-native-ime-tools.py",
            "scripts/release/assert-v070-recovery.py",
            "scripts/test_package_native_ime_tools.py",
            "scripts/test_assert_v070_recovery.py",
            "scripts/test_native_ime_contract_ci.py",
        )
        self.assertTrue(set(paths).issubset(AUTOMATION_FILES))
        for path in paths:
            if path == "Justfile":
                self.append(
                    path,
                    "    python3 scripts/test_native_ime_contract_ci.py\n"
                    "    python3 scripts/test_assert_v070_recovery.py\n",
                )
            else:
                self.write(path, "recovery tool change\n")
        self.commit("v070 recovery tooling")
        self.assertEqual(scope(self.repo, self.base, self.head()), "automation")

    def test_justfile_allowed_test_additions_are_automation(self) -> None:
        self.append(
            "Justfile",
            "    python3 scripts/test_native_ime_contract_ci.py\n"
            "    python3 scripts/test_assert_v070_recovery.py\n",
        )
        self.commit("add recovery tests")
        self.assertEqual(scope(self.repo, self.base, self.head()), "automation")

    def test_justfile_recipe_change_requires_full(self) -> None:
        self.write("Justfile", "kuc-guardrails:\n    cargo test --workspace\n")
        self.commit("alter cargo recipe")
        self.assertEqual(scope(self.repo, self.base, self.head()), "full")

    def test_vetted_prose_and_rule_only_changes_are_documentation_scope(self) -> None:
        for path in ("README.md", "README.ja.md", "docs/guide.md", "docs/directory-structure.md", "AGENTS.md", "openspec/changes/example/tasks.md", "openspec/specs/example/spec.md"):
            with self.subTest(path=path):
                self.write(path, "documentation\n")
                self.commit(path)
                self.assertEqual(scope(self.repo, self.base, self.head()), "documentation")

    def test_documentation_and_product_change_requires_full(self) -> None:
        self.write("README.md", "documentation\n")
        self.write("src/lib.rs", "product\n")
        self.commit("mixed")
        self.assertEqual(scope(self.repo, self.base, self.head()), "full")

    def test_policy_and_documentation_metadata_require_full(self) -> None:
        for path in ("docs/guide.json", "openspec/change.yaml", ".codex/rules.md", ".agents/rules.md", "docs/quality-gates.md", "docs/release.md", "openspec/rules.md"):
            with self.subTest(path=path):
                self.write(path, "documentation\n")
                self.commit(path)
                self.assertEqual(scope(self.repo, self.base, self.head()), "full")

    def test_executable_or_unknown_documentation_extensions_require_full(self) -> None:
        for path in ("docs/check.py", "openspec/hook.sh", ".codex/config.json", ".agents/tool.py", "docs/unknown.bin"):
            with self.subTest(path=path):
                self.write(path, "unsafe\n")
                self.commit(path)
                self.assertEqual(scope(self.repo, self.base, self.head()), "full")

    def test_missing_local_test_mapping_requires_full(self) -> None:
        self.write("scripts/release/validation_scope.py", "changed\n")
        self.commit("change classifier")
        with mock.patch.object(validation_scope, "SCOPED_TESTS_BY_SOURCE", {}):
            self.assertEqual(scope(self.repo, self.base, self.head()), "full")

    def test_full_guard_receipt_hook_sources_require_full_validation(self) -> None:
        for path in ("scripts/hooks/full_guard_receipt.py", "scripts/hooks/test_full_guard_receipt.py"):
            with self.subTest(path=path):
                self.write(path, "changed\n")
                self.commit("receipt hook")
                self.assertEqual(scope(self.repo, self.base, self.head()), "full")

    def test_lock_source_unknown_and_delete_fail_closed(self) -> None:
        for relative, delete in (("Cargo.lock", False), ("crates/core/src/lib.rs", False), ("scripts/release/validation_scope.py", True)):
            with self.subTest(relative=relative, delete=delete), tempfile.TemporaryDirectory(prefix="kuc-release-scope-case-") as directory:
                repo = Path(directory)
                subprocess.run(["git", "init", "-q", str(repo)], check=True)
                subprocess.run(["git", "-C", str(repo), "config", "user.email", "test@example.invalid"], check=True)
                subprocess.run(["git", "-C", str(repo), "config", "user.name", "test"], check=True)
                initial = repo / "scripts/release/validation_scope.py"
                initial.parent.mkdir(parents=True)
                initial.write_text("base\n", encoding="utf-8")
                (repo / "Cargo.lock").write_text("locked\n", encoding="utf-8")
                subprocess.run(["git", "-C", str(repo), "add", "."], check=True)
                subprocess.run(["git", "-C", str(repo), "commit", "-qm", "base"], check=True)
                base = subprocess.check_output(["git", "-C", str(repo), "rev-parse", "HEAD"], text=True).strip()
                changed = repo / relative
                if delete:
                    changed.unlink()
                else:
                    changed.parent.mkdir(parents=True, exist_ok=True)
                    changed.write_text("changed\n", encoding="utf-8")
                subprocess.run(["git", "-C", str(repo), "add", "-A"], check=True)
                subprocess.run(["git", "-C", str(repo), "commit", "-qm", "change"], check=True)
                head = subprocess.check_output(["git", "-C", str(repo), "rev-parse", "HEAD"], text=True).strip()
                self.assertEqual(scope(repo, base, head), "full")

    def test_release_metadata_rejects_mixed_validator_and_workflow_changes(self) -> None:
        self.write(
            "Cargo.toml",
            "[workspace]\n[workspace.package]\nversion = '0.7.1'\n"
            "[workspace.dependencies]\nkatana-ui-core = { version = '0.7.1', path = 'crates/katana-ui-core' }\n",
        )
        self.write(
            "Cargo.lock",
            "version = 4\n"
            "[[package]]\nname = 'katana-ui-core'\nversion = '0.7.1'\n"
            "[[package]]\nname = 'katana-ui-core-native-ime-evidence'\nversion = '0.7.1'\n"
            "[[package]]\nname = 'katana-ui-core-storybook'\nversion = '0.7.1'\n",
        )
        self.commit("metadata base")
        base = self.head()
        self.write(
            "Cargo.toml",
            "[workspace]\n[workspace.package]\nversion = '0.7.2'\n"
            "[workspace.dependencies]\nkatana-ui-core = { version = '0.7.2', path = 'crates/katana-ui-core' }\n",
        )
        self.write(
            "Cargo.lock",
            "version = 4\n"
            "[[package]]\nname = 'katana-ui-core'\nversion = '0.7.2'\n"
            "[[package]]\nname = 'katana-ui-core-native-ime-evidence'\nversion = '0.7.2'\n"
            "[[package]]\nname = 'katana-ui-core-storybook'\nversion = '0.7.2'\n",
        )
        self.write("scripts/release/validation_scope.py", "changed\n")
        self.write(".github/workflows/release-preflight.yml", "changed\n")
        self.commit("release metadata")
        self.assertEqual(scope(self.repo, base, self.head()), "full")

    def test_release_metadata_rejects_tampering_and_non_patch_versions(self) -> None:
        cases = (
            ("dependency", "0.7.2", "serde = '1.0.0'\n"),
            ("lock package", "0.7.2", "[[package]]\nname = 'serde'\nversion = '1.0.1'\n"),
            ("lock mismatch", "0.7.2", ""),
            ("mismatch", "0.7.3", ""),
            ("minor", "0.8.0", ""),
            ("deleted automation", "0.7.2", ""),
        )
        for name, dependency_version, extra in cases:
            with self.subTest(name=name), tempfile.TemporaryDirectory(prefix="kuc-release-metadata-") as directory:
                repo = Path(directory)
                subprocess.run(["git", "init", "-q", str(repo)], check=True)
                subprocess.run(["git", "-C", str(repo), "config", "user.email", "test@example.invalid"], check=True)
                subprocess.run(["git", "-C", str(repo), "config", "user.name", "test"], check=True)
                root = repo / "Cargo.toml"
                root.write_text(
                    "[workspace]\n[workspace.package]\nversion = '0.7.1'\n"
                    "[workspace.dependencies]\nkatana-ui-core = { version = '0.7.1', path = 'crates/katana-ui-core' }\n",
                    encoding="utf-8",
                )
                lock = repo / "Cargo.lock"
                lock.write_text(
                    "version = 4\n"
                    "[[package]]\nname = 'katana-ui-core'\nversion = '0.7.1'\n"
                    "[[package]]\nname = 'katana-ui-core-native-ime-evidence'\nversion = '0.7.1'\n"
                    "[[package]]\nname = 'katana-ui-core-storybook'\nversion = '0.7.1'\n",
                    encoding="utf-8",
                )
                tool = repo / "scripts/release/validation_scope.py"
                tool.parent.mkdir(parents=True)
                tool.write_text("base\n", encoding="utf-8")
                subprocess.run(["git", "-C", str(repo), "add", "."], check=True)
                subprocess.run(["git", "-C", str(repo), "commit", "-qm", "base"], check=True)
                base = subprocess.check_output(["git", "-C", str(repo), "rev-parse", "HEAD"], text=True).strip()
                root.write_text(
                    "[workspace]\n[workspace.package]\nversion = '0.7.2'\n"
                    f"[workspace.dependencies]\nkatana-ui-core = {{ version = '{dependency_version}', path = 'crates/katana-ui-core' }}\n"
                    + ("[workspace.dependencies.extra]\nvalue = 'tampered'\n" if name == "dependency" else ""),
                    encoding="utf-8",
                )
                updated_lock = lock.read_text(encoding="utf-8").replace("0.7.1", "0.7.2") + extra
                if name == "lock mismatch":
                    updated_lock = updated_lock.replace("katana-ui-core-storybook'\nversion = '0.7.2'", "katana-ui-core-storybook'\nversion = '0.7.3'")
                lock.write_text(updated_lock, encoding="utf-8")
                if name == "deleted automation":
                    tool.unlink()
                else:
                    tool.write_text("changed\n", encoding="utf-8")
                subprocess.run(["git", "-C", str(repo), "add", "-A"], check=True)
                subprocess.run(["git", "-C", str(repo), "commit", "-qm", name], check=True)
                head = subprocess.check_output(["git", "-C", str(repo), "rev-parse", "HEAD"], text=True).strip()
                self.assertEqual(scope(repo, base, head), "full")


if __name__ == "__main__":
    unittest.main()
