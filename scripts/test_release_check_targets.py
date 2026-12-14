#!/usr/bin/env python3
"""release-check の通常経路と CI 用非coverage経路の契約を検査する。"""

from __future__ import annotations

import os
import subprocess
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
JUSTFILE = ROOT / "Justfile"


def dry_run(recipe: str) -> str:
    environment = dict(os.environ)
    environment["RTK"] = ""
    result = subprocess.run(
        ["just", "--dry-run", "VERSION=v0.7.8", recipe],
        cwd=ROOT,
        env=environment,
        check=True,
        text=True,
        capture_output=True,
    )
    return result.stdout + result.stderr


def noncoverage_commands(output: str) -> list[str]:
    return [
        line
        for line in output.splitlines()
        if "scripts/coverage/prepare-ci-storage.sh" not in line
        and "scripts/coverage/volumes.py remove-unused" not in line
        and line != "just coverage-container"
    ]


class ReleaseCheckTargetTest(unittest.TestCase):
    def test_existing_release_check_keeps_full_coverage_dependency(self) -> None:
        source = JUSTFILE.read_text(encoding="utf-8")
        self.assertIn("release-verify: check coverage", source)
        self.assertIn("release-verify: check coverage _release-verify-common", source)
        self.assertIn("_release-verify-common:", source)
        self.assertIn(
            "release-check: release-target-check fmt-check ast-lint release-readiness-check release-verify",
            source,
        )
        output = dry_run("release-check")
        self.assertIn("just coverage-container", output)
        self.assertIn("cargo publish -p katana-ui-core --dry-run", output)
        self.assertLess(
            output.index("just coverage-container"),
            output.rindex('bash scripts/release/verify-version.sh "v0.7.8"'),
        )

    def test_noncoverage_target_preserves_release_steps_without_strict_coverage(self) -> None:
        source = JUSTFILE.read_text(encoding="utf-8")
        self.assertIn("release-verify-noncoverage: check", source)
        self.assertIn(
            "release-check-noncoverage: release-target-check fmt-check ast-lint release-readiness-check release-verify-noncoverage",
            source,
        )
        output = dry_run("release-check-noncoverage")
        self.assertIn("scripts/release/verify-version.sh", output)
        self.assertIn("cargo package -p katana-ui-core --locked --allow-dirty", output)
        self.assertIn("cargo publish -p katana-ui-core --dry-run", output)
        self.assertIn("scripts/release/verify-core-release-scope.sh", output)
        self.assertIn("scripts/release/assert-crate-not-published.sh", output)
        self.assertNotIn("scripts/coverage/run-container.sh", output)
        self.assertNotIn("scripts/run-strict-coverage.sh", output)
        self.assertNotIn("cargo llvm-cov", output)

    def test_noncoverage_command_sequence_matches_full_gate_without_coverage(self) -> None:
        full = dry_run("release-check")
        noncoverage = dry_run("release-check-noncoverage")
        self.assertEqual(noncoverage_commands(full), noncoverage_commands(noncoverage))


if __name__ == "__main__":
    unittest.main()
