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
    def test_metadata_scope_requires_matching_head_and_base_classifiers(self) -> None:
        for path in REQUIRED_WORKFLOWS:
            with self.subTest(path=path):
                workflow = tracked(path)
                self.assertIn('candidate="$(python3 scripts/release/validation_scope.py', workflow)
                self.assertIn('git show "$PR_BASE_SHA:scripts/release/validation_scope.py"', workflow)
                self.assertIn('[[ "$trusted" == release-metadata ]] || candidate=full', workflow)
                self.assertNotIn("base管理の独立admissionが導入されるまでは全量検査を維持する。", workflow)
                self.assertNotIn("              candidate=full\n", workflow)
        preflight = tracked(REQUIRED_WORKFLOWS[2])
        self.assertIn('git archive "$PR_BASE_SHA" scripts/release', preflight)
        self.assertIn('"$RUNNER_TEMP/kuc-trusted-base/scripts/release/metadata_pipeline.py" attest', preflight)
        self.assertIn("needs: [validation-scope, scoped-preflight]", preflight)
        self.assertIn("needs.scoped-preflight.result != 'success'", preflight)
        self.assertIn('"${SCOPE}" == release-metadata', preflight)
        self.assertIn('"${SCOPED_RESULT}" != success', preflight)
        self.assertLess(preflight.index("name: Check release readiness before expensive setup"), preflight.index("name: Release check"))

    def test_release_linux_deduplicates_only_checks_in_required_preflight(self) -> None:
        ci = tracked(REQUIRED_WORKFLOWS[0])
        preflight = tracked(REQUIRED_WORKFLOWS[2])
        justfile = tracked("Justfile")
        self.assertIn("release-verify: check coverage", justfile)
        self.assertIn("check: fmt-check ast-lint check-types lint unit-test", justfile)
        self.assertIn("run: just VERSION=", preflight)
        for name in ("Check types", "Check formatting", "Run linter", "Run AST linter", "Run tests"):
            step = ci.split(f"      - name: {name}\n", 1)[1].split("      - name:", 1)[0]
            self.assertIn("matrix.os != 'ubuntu-24.04' || !startsWith(github.head_ref, 'release/v')", step)
        for key in ("CARGO_INCREMENTAL", "CARGO_PROFILE_DEV_DEBUG", "CARGO_PROFILE_TEST_DEBUG"):
            self.assertEqual(
                next(line.strip() for line in ci.splitlines() if line.strip().startswith(key + ":")),
                next(line.strip() for line in preflight.splitlines() if line.strip().startswith(key + ":")),
            )
        packaging = ci.split("      - name: Verify native tool packaging on Windows\n", 1)[1].split("      - name:", 1)[0]
        self.assertIn("matrix.os == 'windows-latest'", packaging)
        self.assertIn("scripts/release/package-native-ime-tools.py", packaging)
        self.assertIn("target/debug/katana-ui-core-native-ime-evidence.exe", packaging)
        self.assertIn("target/debug/kuc-native-ime-verify.exe", packaging)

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
