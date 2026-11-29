#!/usr/bin/env python3
"""PR全pathのformal CI起動とrelease full gateを検査する。"""

from __future__ import annotations

import subprocess
import unittest


REQUIRED_WORKFLOWS = (
    ".github/workflows/test-and-build.yml",
    ".github/workflows/native-ime-contract.yml",
    ".github/workflows/release-preflight.yml",
)
OS_MATRIX = "os: [macos-latest, ubuntu-24.04, windows-latest]"


def tracked(path: str) -> str:
    return subprocess.run(
        ["git", "show", f":{path}"],
        check=True,
        text=True,
        capture_output=True,
    ).stdout


def pull_request_block(workflow: str) -> str:
    lines = workflow.splitlines(keepends=True)
    start = lines.index("  pull_request:\n")
    end = next(
        (
            index
            for index in range(start + 1, len(lines))
            if lines[index].strip() and not lines[index][0].isspace()
        ),
        len(lines),
    )
    return "".join(lines[start:end])


class FullPrCiGateTest(unittest.TestCase):
    def test_all_required_workflows_start_for_every_pr_path(self) -> None:
        for path in REQUIRED_WORKFLOWS:
            with self.subTest(path=path):
                self.assertNotIn("    paths:\n", pull_request_block(tracked(path)))

    def test_required_matrices_still_cover_three_operating_systems(self) -> None:
        self.assertIn(OS_MATRIX, tracked(REQUIRED_WORKFLOWS[0]))
        self.assertIn(OS_MATRIX, tracked(REQUIRED_WORKFLOWS[1]))

    def test_normal_pr_and_release_coverage_paths_remain_formal(self) -> None:
        ci = tracked(REQUIRED_WORKFLOWS[0])
        preflight = tracked(REQUIRED_WORKFLOWS[2])
        justfile = tracked("Justfile")
        self.assertIn("run: just coverage", ci)
        self.assertIn("!startsWith(github.head_ref, 'release/v')", ci)
        self.assertIn("if: startsWith(github.head_ref, 'release/v')", preflight)
        self.assertIn('run: just VERSION="${{ steps.version.outputs.version }}" release-check', preflight)
        self.assertIn("release-verify: check coverage", justfile)


if __name__ == "__main__":
    unittest.main()
