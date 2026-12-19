from __future__ import annotations
import json
import os
from pathlib import Path
from coverage_source import strict_source
import subprocess
import tempfile
from unittest.mock import patch
from .context import CONTAINER_ENTRYPOINT, REPO, SCRIPT, STRICT_COVERAGE, VOLUMES


class FailureArtifactKeepsCoverageReportsAndStorageStateMethods:
    def test_failure_artifact_keeps_coverage_reports_and_storage_state(self) -> None:
        source = CONTAINER_ENTRYPOINT.read_text(encoding="utf-8")
        self.assertIn("kuc-workspace-coverage-summary.json", source)
        self.assertIn("kuc-workspace-coverage.lcov", source)
        self.assertIn("kuc-workspace-coverage-profile-v3.sha256.strict-state", source)
        self.assertIn("failure-metadata.txt", source)

    def test_container_preserves_owned_target_when_evidence_or_run_is_incomplete(self) -> None:
        wrapper = (REPO / "scripts/coverage/run-container.sh").read_text(encoding="utf-8")
        self.assertIn('preserve_target=0', wrapper)
        self.assertIn('"${exit_status}" -ne 0', wrapper)
        self.assertIn(".kuc-preserve-target", wrapper)
        self.assertIn('"${preserve_target}" == "0"', wrapper)
        self.assertIn("volume-preserved.txt", wrapper)

        entrypoint = CONTAINER_ENTRYPOINT.read_text(encoding="utf-8")
        self.assertIn("copy_failed=0", entrypoint)
        self.assertIn('"${coverage_log_dir}/.kuc-preserve-target"', entrypoint)
        self.assertIn("copy_failed", entrypoint)

    def test_capacity_floor_is_checked_before_each_coverage_phase(self) -> None:
        source = strict_source(STRICT_COVERAGE)
        self.assertIn("check_coverage_capacity()", source)
        self.assertIn("check_coverage_capacity instrumented-build", source)
        self.assertIn(
            'coverage_report_min_free_gib="${KUC_COVERAGE_REPORT_MIN_FREE_GIB:-4}"',
            source,
        )
        self.assertIn(
            'check_coverage_capacity summary-report "${coverage_report_min_free_gib}"',
            source,
        )
        self.assertIn(
            'check_coverage_capacity lcov-report "${coverage_report_min_free_gib}"',
            source,
        )
        self.assertIn("coverage_report_min_free_gib < 4", source)
        self.assertIn("KUC_COVERAGE_REPORT_MIN_FREE_GIB", source)
        self.assertIn("KUC_COVERAGE_MIN_FREE_GIB", source)
        self.assertIn("return 75", source)

    def test_strict_coverage_capacity_function_keeps_build_floor_and_report_reserve(self) -> None:
        source = strict_source(STRICT_COVERAGE)
        function_start = source.index("check_coverage_capacity() {")
        function_end = source.index("\n}\n", function_start) + 3
        function = source[function_start:function_end]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fake_bin = root / "bin"
            fake_bin.mkdir()
            (fake_bin / "df").write_text(
                "#!/bin/sh\n"
                "printf '%s\\n' 'Filesystem 1024-blocks Used Available Capacity Mounted'\n"
                "printf '%s\\n' '/dev 100000000 92000000 8000000 92% /'\n"
            )
            (fake_bin / "df").chmod(0o755)
            fixture = root / "capacity.sh"
            fixture.write_text(
                "#!/usr/bin/env bash\nset -u\n"
                "coverage_storage_dir=\"$1\"\n"
                "coverage_min_free_gib=80\n"
                f"{function}\n"
                "set +e\n"
                "check_coverage_capacity instrumented-build\n"
                "build_status=$?\n"
                "check_coverage_capacity summary-report 4\n"
                "report_status=$?\n"
                "check_coverage_capacity lcov-report 8\n"
                "headroom_status=$?\n"
                "printf '%s %s %s\\n' \"$build_status\" \"$report_status\" \"$headroom_status\"\n"
            )
            fixture.chmod(0o755)
            result = subprocess.run(
                [str(fixture), str(root)],
                env={**os.environ, "PATH": f"{fake_bin}:{os.environ['PATH']}"},
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stdout.strip().splitlines()[-1], "75 0 75")

    def test_strict_coverage_report_reserve_rejects_invalid_values(self) -> None:
        source = strict_source(STRICT_COVERAGE)
        start = source.index('coverage_report_min_free_gib="${KUC_COVERAGE_REPORT_MIN_FREE_GIB:-4}"')
        end = source.index("\nfi\n", start) + 4
        validation = source[start:end]
        result = subprocess.run(
            ["bash", "-c", f"set -u\n{validation}"],
            env={**os.environ, "KUC_COVERAGE_REPORT_MIN_FREE_GIB": "3"},
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(result.returncode, 1)
        self.assertIn("at least 4 GiB", result.stderr)

    def test_preserved_volume_is_durable_until_explicit_reclaim(self) -> None:
        source = (REPO / "scripts/coverage/volumes.py").read_text(encoding="utf-8")
        self.assertIn('state.get("state") == "preserved"', source)
        self.assertIn('"reclaim-preserved"', source)
        self.assertIn('"mark-preserved"', source)
        self.assertIn("allow_preserved=True", source)
        wrapper = (REPO / "scripts/coverage/run-container.sh").read_text(encoding="utf-8")
        self.assertIn("mark-preserved", wrapper)
        self.assertIn("forget", wrapper)

    def test_local_guarded_cleanup_does_not_require_github_workspace(self) -> None:
        source = SCRIPT.read_text(encoding="utf-8")
        self.assertIn('python3 "${coverage_guard}" clean -- cargo clean', source)
        self.assertIn(' -n "${GITHUB_WORKSPACE:-}" ', source)

    def test_preserved_volume_is_not_removed_and_reclaim_is_explicit(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            usage = root / "usage.json"
            lock = root / "usage.lock"
            usage.write_text(json.dumps({"kuc-coverage-target-x": {"state": "preserved"}}))
            calls: list[tuple[str, ...]] = []
            def fake_docker(*args: str) -> str:
                calls.append(args)
                if args[:3] == ("volume", "ls", "--format"):
                    return "kuc-coverage-target-x\n"
                if args[:3] == ("system", "df", "-v"):
                    return "[]"
                if args[:2] == ("ps", "-a"):
                    return ""
                return ""
            with patch.object(VOLUMES, "USAGE", usage), patch.object(VOLUMES, "USAGE_LOCK", lock), patch.object(VOLUMES, "docker", fake_docker):
                self.assertEqual(VOLUMES.remove_unused(), [])
                self.assertNotIn(("volume", "rm", "kuc-coverage-target-x"), calls)
                self.assertEqual(VOLUMES.remove_unused(("kuc-coverage-target-x",), allow_preserved=True), ["kuc-coverage-target-x"])
