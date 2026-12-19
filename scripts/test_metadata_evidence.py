#!/usr/bin/env python3
from __future__ import annotations

import importlib.util
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


MODULE_PATH = Path(__file__).parent / "release" / "metadata_evidence.py"
SPEC = importlib.util.spec_from_file_location("metadata_evidence", MODULE_PATH)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)


class MetadataEvidenceTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory(prefix="kuc-metadata-evidence-")
        self.repo = Path(self.temp.name)
        subprocess.run(["git", "init", "-q", str(self.repo)], check=True)
        subprocess.run(["git", "-C", str(self.repo), "config", "user.email", "test@example.invalid"], check=True)
        subprocess.run(["git", "-C", str(self.repo), "config", "user.name", "test"], check=True)
        self.write_base()
        self.commit("base")
        self.base = self.head()

    def tearDown(self) -> None:
        self.temp.cleanup()

    def write(self, relative: str, content: str) -> None:
        path = self.repo / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")

    def write_base(self) -> None:
        self.write(
            "Cargo.toml",
            """[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"0.7.1\"\n\n[workspace.dependencies]\nkatana-ui-core = { version = \"0.7.1\", path = \"crates/katana-ui-core\" }\nother = \"1.0.0\"\n""",
        )
        self.write(
            "Cargo.lock",
            """version = 4\n\n[[package]]\nname = \"katana-ui-core\"\nversion = \"0.7.1\"\n\n[[package]]\nname = \"katana-ui-core-native-ime-evidence\"\nversion = \"0.7.1\"\n\n[[package]]\nname = \"katana-ui-core-storybook\"\nversion = \"0.7.1\"\n\n[[package]]\nname = \"third-party\"\nversion = \"9.0.0\"\n""",
        )
        self.write("src/lib.rs", "pub fn render() {}\n")
        self.write("automation/recheck.py", "print('base')\n")

    def write_next_patch(self) -> None:
        self.write(
            "Cargo.toml",
            """[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"0.7.2\"\n\n[workspace.dependencies]\nkatana-ui-core = { version = \"0.7.2\", path = \"crates/katana-ui-core\" }\nother = \"1.0.0\"\n""",
        )
        self.write(
            "Cargo.lock",
            """version = 4\n\n[[package]]\nname = \"katana-ui-core\"\nversion = \"0.7.2\"\n\n[[package]]\nname = \"katana-ui-core-native-ime-evidence\"\nversion = \"0.7.2\"\n\n[[package]]\nname = \"katana-ui-core-storybook\"\nversion = \"0.7.2\"\n\n[[package]]\nname = \"third-party\"\nversion = \"9.0.0\"\n""",
        )

    def commit(self, message: str) -> None:
        subprocess.run(["git", "-C", str(self.repo), "add", "-A"], check=True)
        subprocess.run(["git", "-C", str(self.repo), "commit", "-qm", message], check=True)

    def head(self) -> str:
        return subprocess.check_output(["git", "-C", str(self.repo), "rev-parse", "HEAD"], text=True).strip()

    def failures(self) -> list[str]:
        return MODULE.metadata_only_failures(self.repo, self.base, self.head())

    def test_rejects_exact_next_patch_mixed_with_automation_change(self) -> None:
        self.write_next_patch()
        self.write("automation/recheck.py", "print('candidate')\n")
        self.commit("patch metadata")
        self.assertTrue(any("automation/recheck.py" in failure for failure in self.failures()))

    def test_accepts_exact_next_patch_only(self) -> None:
        self.write_next_patch()
        self.commit("patch metadata")
        self.assertEqual([], self.failures())

    def test_ignores_non_rust_verifier_and_test_version_tokens(self) -> None:
        self.write("scripts/release/metadata_evidence.py", 'RUNTIME_VERSION_TOKEN = b"CARGO_PKG_VERSION"\n')
        self.write("scripts/test_metadata_evidence.py", 'RUNTIME_VERSION_TOKEN = b"CARGO_PKG_VERSION"\n')
        self.commit("add metadata verifier")
        self.base = self.head()
        self.write_next_patch()
        self.commit("patch metadata")
        self.assertEqual([], self.failures())

    def test_split_verifier_does_not_block_a_version_only_patch(self) -> None:
        for module in MODULE_PATH.parent.glob("metadata_evidence*.py"):
            self.write(f"scripts/release/{module.name}", module.read_text(encoding="utf-8"))
        self.commit("install split metadata verifier")
        self.base = self.head()
        self.write_next_patch()
        self.commit("patch metadata")
        self.assertEqual([], self.failures())

    def test_rejects_runtime_version_observer_in_a_build_script(self) -> None:
        self.write("build.rs", 'const VERSION: &str = env!("CARGO_PKG_VERSION");\n')
        self.commit("build version observer")
        self.base = self.head()
        self.write_next_patch()
        self.commit("metadata only")
        self.assertTrue(any("build.rs" in failure for failure in self.failures()))

    def test_rejects_runtime_version_observer_in_an_included_rust_source(self) -> None:
        self.write("src/lib.rs", 'include!("../scripts/version_source.rs");\n')
        self.write("scripts/version_source.rs", 'const VERSION: &str = env!("CARGO_PKG_VERSION");\n')
        self.commit("included version observer")
        self.base = self.head()
        self.write_next_patch()
        self.commit("metadata only")
        self.assertTrue(any("scripts/version_source.rs" in failure for failure in self.failures()))

    def test_rejects_runtime_version_observer_in_an_included_non_rust_source(self) -> None:
        self.write("src/lib.rs", 'const VERSION: &str = include_str!("../scripts/version_source.txt");\n')
        self.write("scripts/version_source.txt", "CARGO_PKG_VERSION\n")
        self.commit("included version data")
        self.base = self.head()
        self.write_next_patch()
        self.commit("metadata only")
        self.assertTrue(any("scripts/version_source.txt" in failure for failure in self.failures()))

    def test_rejects_single_version_cell_mismatch(self) -> None:
        self.write_next_patch()
        manifest = (self.repo / "Cargo.toml").read_text(encoding="utf-8")
        self.write("Cargo.toml", manifest.replace('version = "0.7.2", path', 'version = "0.7.1", path'))
        self.commit("bad manifest version")
        self.assertTrue(any("Cargo.toml version cells" in failure for failure in self.failures()))

    def test_rejects_third_party_lock_dependency_change(self) -> None:
        self.write_next_patch()
        lock = (self.repo / "Cargo.lock").read_text(encoding="utf-8")
        self.write("Cargo.lock", lock.replace('version = "9.0.0"', 'version = "9.0.1"'))
        self.commit("third party update")
        self.assertTrue(any("Cargo.lock changes entries" in failure for failure in self.failures()))

    def test_rejects_product_source_change(self) -> None:
        self.write_next_patch()
        self.write("src/lib.rs", "pub fn render() { println!(\"changed\"); }\n")
        self.commit("source change")
        self.assertTrue(any("changed product input: src/lib.rs" in failure for failure in self.failures()))

    def test_rejects_product_source_mode_change(self) -> None:
        self.write_next_patch()
        (self.repo / "src/lib.rs").chmod(0o755)
        self.commit("source mode change")
        self.assertTrue(any("changed product input: src/lib.rs" in failure for failure in self.failures()))

    def test_rejects_unknown_path_and_runtime_version_observer(self) -> None:
        self.write_next_patch()
        self.write("unknown/unchecked.txt", "changed\n")
        self.write("src/lib.rs", 'const VERSION: &str = env!("CARGO_PKG_VERSION");\n')
        self.commit("unsafe metadata reuse")
        failures = self.failures()
        self.assertTrue(any("unknown/unchecked.txt" in failure for failure in failures))
        self.assertTrue(any("src/lib.rs" in failure for failure in failures))

    def test_rejects_runtime_version_observer_without_source_delta(self) -> None:
        self.write("src/lib.rs", 'const VERSION: &str = env!("CARGO_PKG_VERSION");\n')
        self.commit("version observer base")
        self.base = self.head()
        self.write_next_patch()
        self.commit("metadata only")
        self.assertTrue(any("observes CARGO_PKG_VERSION" in failure for failure in self.failures()))


if __name__ == "__main__":
    unittest.main()
