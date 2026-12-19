from __future__ import annotations
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from .context import OS_MATRIX, REQUIRED_WORKFLOWS
from .tracked import pull_request_block, tracked, working_tree


class ReleaseDocumentsUseVerifiedJustEntrypointsMethods:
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
                [just, "--justfile", str(Path(__file__).resolve().parents[2] / "Justfile"), "release-ready", "123"],
                cwd=Path(__file__).resolve().parents[2],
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
                self.assertIn('git archive "$PR_BASE_SHA" scripts/release | tar -x -C "$base_scope"', workflow)
                self.assertIn('python3 -I "$base_scope/scripts/release/validation_scope.py"', workflow)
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
