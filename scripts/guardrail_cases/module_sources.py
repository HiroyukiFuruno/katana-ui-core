from pathlib import Path
import tempfile
import unittest

from guardrails.python_source import read_support
from guardrails.rust_source import read_module
from guardrails.source import SourceChecks


class ModuleSourceTest(unittest.TestCase):
    def test_snapshot_expires_and_only_connected_sources_count(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            entry = root / "menu.rs"
            area = root / "menu"
            area.mkdir()
            entry.write_text(
                'include!("declared.rs");\n'
                '#[path = "menu/layout.rs"]\nmod layout;\n'
                '#[cfg(test)]\n#[path = "menu/tests.rs"]\nmod tests;\n'
            )
            (root / "declared.rs").write_text("mod colors;")
            (area / "orphan.rs").write_text("fn unreachable() {}")
            (area / "tests.rs").write_text("fn test_contract() {}")
            layout = area / "layout.rs"
            layout.write_text("fn horizontal() {}")
            checks = SourceChecks()
            first = checks.with_snapshot(lambda: checks.read(entry))
            self.assertIn("mod colors;", first)
            self.assertIn("horizontal", first)
            self.assertIn("test_contract", first)
            self.assertNotIn("unreachable", first)
            self.assertNotIn("test_contract", read_module(entry, include_tests=False))
            layout.write_text("fn vertical() {}")
            second = checks.with_snapshot(lambda: checks.read(entry))
            self.assertIn("vertical", second)
            self.assertNotIn("horizontal", second)

    def test_python_support_must_be_imported_by_entry(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            area = root / "layout"
            area.mkdir()
            entry = root / "check.py"
            entry.write_text("from layout.checks import validate\n")
            (area / "checks.py").write_text("from .policy import validate\n")
            (area / "policy.py").write_text("def validate(): return True\n")
            (area / "unused.py").write_text("def unused(): return True\n")
            source = read_support(entry, "layout")
            self.assertIn("def validate", source)
            self.assertNotIn("def unused", source)
