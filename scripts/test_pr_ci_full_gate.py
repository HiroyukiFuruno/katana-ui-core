#!/usr/bin/env python3
"""PR全pathのformal CI起動とrelease full gateを検査する。"""

from __future__ import annotations

import subprocess
import unittest
from pathlib import Path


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


def working_tree(path: str) -> str:
    return (Path(__file__).resolve().parents[1] / path).read_text(encoding="utf-8")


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
        preflight = working_tree(REQUIRED_WORKFLOWS[2])
        justfile = working_tree("Justfile")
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

    def test_metadata_exception_is_explicit_and_never_enters_full_fallback(self) -> None:
        preflight = working_tree(REQUIRED_WORKFLOWS[2])
        justfile = working_tree("Justfile")
        scoped = preflight.split("  scoped-preflight:\n", 1)[1].split("  metadata-scope-accepted:\n", 1)[0]
        full = preflight.split("  full-preflight:\n", 1)[1].split("  native-tools-candidate:\n", 1)[0]
        native = preflight.split("  native-tools-candidate:\n", 1)[1].split("  scoped-preflight:\n", 1)[0]
        self.assertIn("scripts/release/assert-full-gate-admission.py --metadata-scope", scoped)
        self.assertIn("scripts/release/assert-full-gate-admission.py --metadata-scope", native)
        self.assertIn('Metadata-scoped release verification awaits Ready for review; Draft is not accepted.', scoped)
        self.assertIn('Metadata-scoped release verification awaits Ready for review; Draft is not accepted.', native)
        self.assertIn('shell: bash', native)
        self.assertIn('PYTHON: ${{ runner.os == \'Windows\' && \'python\' || \'python3\' }}', native)
        self.assertNotIn('GITHUB_SHA: ${{ github.event.pull_request.head.sha }}', native)
        self.assertNotIn("--metadata-scope", full)
        self.assertIn('release-ready pr metadata_scope="false"', justfile)
        self.assertIn('release-merge pr metadata_scope="false"', justfile)
        self.assertIn("metadata_args+=(--metadata-scope)", justfile)

    def test_scoped_os_jobs_use_metadata_wrapper_only_for_metadata_scope(self) -> None:
        for path in REQUIRED_WORKFLOWS[:2]:
            workflow = working_tree(path)
            metadata = workflow.split("      - name: Preserve release metadata full-gate admission\n", 1)[1].split(
                "      - name: Preserve release full-gate admission\n", 1
            )[0]
            full = workflow.split("      - name: Preserve release full-gate admission\n", 1)[1].split(
                "      - name:", 1
            )[0]
            with self.subTest(path=path):
                self.assertIn("needs.validation-scope.outputs.scope == 'release-metadata'", metadata)
                self.assertIn("assert-full-gate-admission.py --metadata-scope", metadata)
                self.assertIn("runner.os == 'Windows' && 'python' || 'python3'", metadata)
                self.assertIn("needs.validation-scope.outputs.scope != 'release-metadata'", full)
                self.assertNotIn("--metadata-scope", full)


if __name__ == "__main__":
    unittest.main()
