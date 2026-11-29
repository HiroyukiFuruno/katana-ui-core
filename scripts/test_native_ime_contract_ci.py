from __future__ import annotations

import unittest
from pathlib import Path


WORKFLOW = Path(__file__).resolve().parents[1] / ".github/workflows/native-ime-contract.yml"


class NativeImeContractWorkflowTest(unittest.TestCase):
    def test_every_master_pr_starts_the_three_os_compile_contract(self) -> None:
        source = WORKFLOW.read_text(encoding="utf-8")
        trigger = source[source.index("  pull_request:\n") : source.index("\n\nconcurrency:")]
        self.assertIn("branches: [master]", trigger)
        self.assertNotIn("paths:", trigger)
        self.assertIn("os: [macos-latest, ubuntu-24.04, windows-latest]", source)
        self.assertIn("name: Compile contract (${{ matrix.os }})", source)

    def test_change_does_not_reenable_master_push_checks(self) -> None:
        source = WORKFLOW.read_text(encoding="utf-8")
        self.assertNotIn("  push:\n", source)


if __name__ == "__main__":
    unittest.main()
