from __future__ import annotations
import subprocess
import tempfile
from pathlib import Path
from validation_scope import AUTOMATION_FILES, scope


class FullGuardReceiptHookSourcesRequireFullValidationMethods:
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
