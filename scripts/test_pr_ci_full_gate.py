#!/usr/bin/env python3
"""PR全pathのformal CI起動とrelease full gateを検査する。"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import tempfile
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
    def test_release_documents_use_verified_just_entrypoints(self) -> None:
        skill = working_tree(".codex/skills/pr-release-flow/SKILL.md")
        workflow = working_tree(".codex/workflows/impl-release.md")
        self.assertIn("rtk proxy just release-ready <PR>", skill)
        self.assertIn("rtk proxy just release-merge <PR>", skill)
        self.assertIn("rtk proxy just release-ready <PR>", workflow)
        self.assertIn("rtk proxy just release-merge <PR>", workflow)
        for document in (skill, workflow):
            self.assertNotIn("gh pr ready", document)
            self.assertNotIn("gh pr merge", document)

    @unittest.skipUnless(os.name == "posix", "the fixture uses POSIX shell launchers")
    def test_release_ready_does_not_call_ready_api_when_verification_fails(self) -> None:
        just = shutil.which("just")
        if just is None:
            self.skipTest("just is required to execute the release wrapper")
        with tempfile.TemporaryDirectory(prefix="kuc-release-ready-test-") as directory:
            bin_dir = Path(directory) / "bin"
            bin_dir.mkdir()
            ready_marker = Path(directory) / "ready-called"
            verifier_marker = Path(directory) / "verifier-called"
            fake_python = bin_dir / "python3"
            fake_python.write_text(
                "#!/bin/sh\n"
                f"if [ \"$1\" = \"scripts/release/verification_state.py\" ]; then touch {verifier_marker!s}; exit 1; fi\n"
                f"exec {sys.executable!s} \"$@\"\n",
                encoding="utf-8",
            )
            fake_python.chmod(0o755)
            fake_gh = bin_dir / "gh"
            fake_gh.write_text(
                "#!/bin/sh\n"
                f"touch {ready_marker!s}\n"
                "exit 0\n",
                encoding="utf-8",
            )
            fake_gh.chmod(0o755)
            environment = {
                **os.environ,
                "PATH": f"{bin_dir}:{os.environ['PATH']}",
                "RTK": "",
                "RELEASE_REPO": "owner/repository",
            }
            result = subprocess.run(
                [just, "--justfile", str(Path(__file__).resolve().parents[1] / "Justfile"), "release-ready", "123"],
                cwd=Path(__file__).resolve().parents[1],
                env=environment,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertTrue(verifier_marker.exists(), result.stdout + result.stderr)
            self.assertFalse(ready_marker.exists(), result.stdout + result.stderr)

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

    def test_windows_tools_use_git_bash_and_do_not_require_unzip(self) -> None:
        ci = working_tree(".github/workflows/test-and-build.yml")
        preflight = working_tree(".github/workflows/release-preflight.yml")
        smoke = ci.split("  windows-tool-smoke:\n", 1)[1].split("\n  test:\n", 1)[0]
        self.assertIn("github.event.pull_request.draft", smoke)
        self.assertIn("needs.validation-scope.outputs.scope == 'full'", smoke)
        self.assertIn("runs-on: windows-latest", smoke)
        self.assertIn("cargo install just --locked --jobs 2", smoke)
        self.assertIn('try-run -- bash scripts/maintenance/run-resource-command.sh', smoke)
        self.assertIn('try-run -- "$shell_path"', smoke)
        setup = ci.split("      - name: Configure Git Bash on Windows\n", 1)[1].split("      - name:", 1)[0]
        self.assertIn("$env:GITHUB_PATH", setup)
        self.assertIn("Git\\bin", setup)
        install = ci.split("      - name: Install just on Windows\n", 1)[1].split("      - name:", 1)[0]
        self.assertIn("matrix.os == 'windows-latest'", install)
        self.assertIn("cargo install just --locked --jobs 2", install)
        native = preflight.split("      - name: Build release native producer and verifier\n", 1)[1].split("      - name:", 1)[0]
        self.assertIn('shell_path="$BASH"', native)
        self.assertIn('cygpath -w "$shell_path"', native)
        self.assertIn('try-run -- "$shell_path"', native)

    def test_macos_resource_budget_is_used_by_both_release_builds(self) -> None:
        ci = working_tree(".github/workflows/test-and-build.yml")
        preflight = working_tree(".github/workflows/release-preflight.yml")
        smoke = ci.split("  macos-resource-smoke:\n", 1)[1].split("\n  test:\n", 1)[0]
        self.assertIn("github.event.pull_request.draft", smoke)
        self.assertIn("JOBS: 1", smoke)
        self.assertIn("just check-types", smoke)
        self.assertIn("run-resource-command.sh . 1 cargo build --release", smoke)
        self.assertIn("JOBS: ${{ matrix.os == 'macos-latest' && '1' || '2' }}", ci)
        self.assertIn('if [[ "$RUNNER_OS" == macOS ]]; then build_jobs=1; fi', preflight)
        self.assertIn('run-resource-command.sh . "$build_jobs"', preflight)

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

    def test_release_preflight_splits_noncoverage_and_strict_coverage_under_one_required_check(self) -> None:
        preflight = working_tree(REQUIRED_WORKFLOWS[2])
        self.assertIn("release-check-noncoverage", preflight)
        self.assertIn("  strict-coverage:\n", preflight)
        coverage = preflight.split("  strict-coverage:\n", 1)[1].split("  native-tools-candidate:\n", 1)[0]
        self.assertIn("startsWith(github.head_ref, 'release/v')", coverage)
        self.assertIn("needs.validation-scope.outputs.scope == 'full'", coverage)
        self.assertIn("needs.validation-scope.outputs.scope == 'release-metadata'", coverage)
        self.assertIn("run: just VERSION=\"${{ steps.version.outputs.version }}\" coverage", coverage)
        self.assertNotIn("release-check\"", coverage)

        aggregate = preflight.split("  preflight:\n", 1)[1]
        self.assertIn("strict-coverage", aggregate.split("    needs:", 1)[1].split("\n", 1)[0])
        self.assertIn('COVERAGE_RESULT: ${{ needs.strict-coverage.result }}', aggregate)
        self.assertIn('test "${COVERAGE_RESULT}" = success', aggregate)
        self.assertIn("split_gate_evidence.py write", preflight)
        self.assertIn("split_gate_evidence.py merge", aggregate)
        self.assertIn("--coverage-result \"${COVERAGE_RESULT}\"", aggregate)
        self.assertIn("--noncoverage-result \"${NONCOVERAGE_RESULT}\"", aggregate)
        self.assertIn("kuc-release-check-evidence", aggregate)
        self.assertIn("kuc-release-check-coverage-evidence-attempt-${{ github.run_attempt }}", preflight)
        self.assertIn("kuc-release-check-noncoverage-evidence-attempt-${{ github.run_attempt }}", preflight)
        self.assertIn("kuc-release-gate-state-attempt-${{ github.run_attempt }}", preflight)
        final_steps = aggregate.split("      - name: Checkout source for final evidence merge", 1)[1]
        for marker in (
            "needs.full-preflight.result == 'success'",
            "needs.strict-coverage.result == 'success'",
        ):
            self.assertGreaterEqual(final_steps.count(marker), 6)
        self.assertIn("Install Rust for final evidence merge", final_steps)
        self.assertIn("Install just for final evidence merge", final_steps)
        self.assertLess(final_steps.index("Merge source-bound release evidence"), final_steps.index("Record final release gate result"))
        self.assertLess(final_steps.index("Record final release gate result"), final_steps.index("Upload reusable release-check evidence"))
        self.assertIn("steps.record_final_release_gate.outcome == 'success'", final_steps)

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
