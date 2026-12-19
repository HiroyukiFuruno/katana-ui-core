from __future__ import annotations
import subprocess
import hashlib
import tempfile
from unittest import mock
from pathlib import Path
import validation_scope
from validation_scope import AUTOMATION_FILES, scope


class OnlyReviewedReadinessChangeIsScopedMethods:
    def test_only_reviewed_readiness_change_is_scoped(self) -> None:
        with mock.patch.object(subprocess, "check_output", side_effect=[b"old", b"new"]), mock.patch("validation_scope_reviewed_justfile_pair.REVIEWED_READINESS_PAIR", (hashlib.sha256(b"old").hexdigest(), hashlib.sha256(b"new").hexdigest())):
            self.assertTrue(validation_scope.readiness_change_is_scoped(["git"], "old", "new"))
        with mock.patch.object(subprocess, "check_output", side_effect=[b"old", b"other"]):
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
        with mock.patch("validation_scope_release_metadata_change_is_scoped.SCOPED_TESTS_BY_SOURCE", {}):
            self.assertEqual(scope(self.repo, self.base, self.head()), "full")
