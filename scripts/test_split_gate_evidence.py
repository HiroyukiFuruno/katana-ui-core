#!/usr/bin/env python3
from __future__ import annotations

import importlib.util
import json
import sys
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[1]
MODULE_PATH = ROOT / "scripts/release/split_gate_evidence.py"
SPEC = importlib.util.spec_from_file_location("split_gate_evidence", MODULE_PATH)
assert SPEC and SPEC.loader
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)


REPO = "owner/repo"
SOURCE = "a" * 40
TESTED = "b" * 40
VERSION = "v0.7.3"
DIGEST = "tree-digest"
COVERAGE_ENVIRONMENT = {
    "os": "Linux", "arch": "x86_64", "rustc": "rustc 1.97.1", "just": "just 1.40.0",
    "cargo_llvm_cov": "cargo-llvm-cov 0.6.16", "runner_image_os": "ubuntu",
    "runner_image_version": "24.04", "os_release": "ubuntu:24.04", "xvfb_path": "/usr/bin/Xvfb",
    "ffmpeg_version": "ffmpeg 7", "native_packages": "xvfb=1", "emoji_font_sha256": "e" * 64,
    "mono_font_sha256": "f" * 64, "coverage_image_runtime_id": "runtime-v1:sha256:" + "1" * 64,
}
NONCOVERAGE_ENVIRONMENT = {"rustc": "rustc 1.97.1", "cargo": "cargo 1.97.1", "just": "just 1.40.0"}


def intermediate(gate: str = "coverage", **overrides: object) -> dict[str, object]:
    value: dict[str, object] = {
        "schema_version": 1,
        "kind": "katana-ui-core/split-gate-evidence",
        "gate": gate,
        "result": "success",
        "job_result": "success",
        "repository": REPO,
        "run_id": "123",
        "run_attempt": "2",
        "source_sha": SOURCE,
        "tested_sha": TESTED,
        "version": VERSION,
        "content_digest": DIGEST,
        "environment": COVERAGE_ENVIRONMENT if gate == "coverage" else NONCOVERAGE_ENVIRONMENT,
    }
    value.update(overrides)
    return value


class SplitGateEvidenceTest(unittest.TestCase):
    def write_pair(self, directory: Path, coverage: object = None, noncoverage: object = None) -> tuple[Path, Path]:
        coverage_path = directory / "coverage.json"
        noncoverage_path = directory / "noncoverage.json"
        coverage_path.write_text(json.dumps(intermediate("coverage") if coverage is None else coverage), encoding="utf-8")
        noncoverage_path.write_text(json.dumps(intermediate("noncoverage") if noncoverage is None else noncoverage), encoding="utf-8")
        return coverage_path, noncoverage_path

    def merge(self, directory: Path, **overrides: object) -> dict[str, object]:
        coverage, noncoverage = self.write_pair(directory)
        output = directory / "release-evidence.json"
        args = {
            "repository": REPO,
            "run_id": "123",
            "run_attempt": "2",
            "source_sha": SOURCE,
            "tested_sha": TESTED,
            "version": VERSION,
            "coverage_result": "success",
            "noncoverage_result": "success",
        }
        args.update(overrides)
        with patch.object(MODULE.EVIDENCE, "content_digest", return_value=DIGEST), patch.object(MODULE.EVIDENCE, "command", return_value=TESTED), patch("split_gate_evidence_merge.common_environment_identity", return_value={"rustc": "rustc 1.97.1", "just": "just 1.40.0"}):
            result = MODULE.merge(directory, coverage, noncoverage, **args)
        self.assertEqual(result["result"], "passed")
        output.write_text(json.dumps(result), encoding="utf-8")
        return result

    def test_merge_accepts_two_successful_matching_gates(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            result = self.merge(Path(directory))
        self.assertEqual(result["schema_version"], MODULE.FINAL_SCHEMA_VERSION)
        self.assertEqual(result["run_attempt"], "2")
        self.assertEqual(result["version"], VERSION)
        self.assertEqual(result["content_digest"], DIGEST)

    def test_coverage_intermediate_reuses_existing_identity_and_digest_helpers(self) -> None:
        with tempfile.TemporaryDirectory() as directory, patch.object(MODULE.EVIDENCE, "content_digest", return_value=DIGEST) as digest, patch.object(MODULE.EVIDENCE, "environment_identity", return_value=COVERAGE_ENVIRONMENT) as environment, patch.object(MODULE.EVIDENCE, "command", return_value=TESTED):
            value = MODULE.intermediate(Path(directory), "coverage", REPO, "123", "2", SOURCE, TESTED, VERSION)
        digest.assert_called_once_with(Path(directory))
        environment.assert_called_once_with()
        self.assertEqual(value["kind"], MODULE.KIND)

    def test_rejects_missing_failure_or_skipped_gate(self) -> None:
        for overrides in ({"result": "failure"}, {"result": "skipped"}, {"environment": None}, {"content_digest": None}):
            with self.subTest(overrides=overrides), tempfile.TemporaryDirectory() as directory:
                coverage, noncoverage = self.write_pair(Path(directory), intermediate("coverage", **overrides))
                with patch.object(MODULE.EVIDENCE, "content_digest", return_value=DIGEST), patch.object(MODULE.EVIDENCE, "command", return_value=TESTED), patch("split_gate_evidence_merge.common_environment_identity", return_value={"rustc": "rustc 1.97.1", "just": "just 1.40.0"}), self.assertRaises(ValueError):
                    MODULE.merge(Path(directory), coverage, noncoverage, REPO, "123", "2", SOURCE, TESTED, VERSION, "success", "success")

    def test_rejects_identity_tree_environment_and_version_drift(self) -> None:
        cases = (
            ("run_id", "999"),
            ("run_attempt", "3"),
            ("source_sha", "c" * 40),
            ("tested_sha", "d" * 40),
            ("version", "v0.7.4"),
            ("content_digest", "other-tree"),
            ("environment", {"runner": "windows-latest"}),
        )
        for key, value in cases:
            with self.subTest(key=key), tempfile.TemporaryDirectory() as directory:
                coverage, noncoverage = self.write_pair(Path(directory), intermediate("coverage", **{key: value}))
                with patch.object(MODULE.EVIDENCE, "content_digest", return_value=DIGEST), patch.object(MODULE.EVIDENCE, "command", return_value=TESTED), patch("split_gate_evidence_merge.common_environment_identity", return_value={"rustc": "rustc 1.97.1", "just": "just 1.40.0"}), self.assertRaises(ValueError):
                    MODULE.merge(Path(directory), coverage, noncoverage, REPO, "123", "2", SOURCE, TESTED, VERSION, "success", "success")

    def test_final_is_compatible_with_existing_reuse_schema(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            result = self.merge(Path(directory))
        source_run = {"id": 123, "event": "pull_request", "head_branch": "release/v0.7.3", "status": "completed", "conclusion": "success", "repository": {"full_name": REPO}, "head_sha": SOURCE, "path": ".github/workflows/release-preflight.yml"}
        failures = MODULE.EVIDENCE.reuse_failures(result, source_run, DIGEST, REPO, SOURCE, datetime.now(timezone.utc))
        self.assertEqual(failures, [])

    def test_runner_specific_environment_values_are_retained_without_cross_runner_equality(self) -> None:
        noncoverage = {**NONCOVERAGE_ENVIRONMENT, "runner": "windows-latest"}
        with tempfile.TemporaryDirectory() as directory:
            coverage, noncoverage_path = self.write_pair(Path(directory), noncoverage=intermediate("noncoverage", environment=noncoverage))
            with patch.object(MODULE.EVIDENCE, "content_digest", return_value=DIGEST), patch.object(MODULE.EVIDENCE, "command", return_value=TESTED), patch("split_gate_evidence_merge.common_environment_identity", return_value={"rustc": "rustc 1.97.1", "just": "just 1.40.0"}):
                result = MODULE.merge(Path(directory), coverage, noncoverage_path, REPO, "123", "2", SOURCE, TESTED, VERSION, "success", "success")
        self.assertEqual(result["runner_environments"]["noncoverage"]["runner"], "windows-latest")

    def test_merge_requires_explicit_success_for_both_job_results(self) -> None:
        for result_name in ("failure", "skipped", "cancelled"):
            with self.subTest(result=result_name), tempfile.TemporaryDirectory() as directory:
                with self.assertRaises(ValueError):
                    self.merge(Path(directory), coverage_result=result_name)
                with self.assertRaises(ValueError):
                    self.merge(Path(directory), noncoverage_result=result_name)

    def test_python_api_does_not_default_job_results(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            coverage, noncoverage = self.write_pair(Path(directory))
            with self.assertRaises(TypeError):
                MODULE.merge(Path(directory), coverage, noncoverage, REPO, "123", "2", SOURCE, TESTED, VERSION)

    def test_cli_write_and_merge_round_trip(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            coverage = root / "coverage.json"
            noncoverage = root / "noncoverage.json"
            output = root / "release-evidence.json"
            common = [
                "--repository", REPO, "--run-id", "123", "--run-attempt", "2",
                "--source-sha", SOURCE, "--tested-sha", TESTED, "--version", VERSION,
            ]
            with patch.object(MODULE.EVIDENCE, "content_digest", return_value=DIGEST), patch.object(MODULE.EVIDENCE, "environment_identity", return_value=COVERAGE_ENVIRONMENT), patch("split_gate_evidence_identity.noncoverage_environment_identity", return_value=NONCOVERAGE_ENVIRONMENT), patch.object(MODULE.EVIDENCE, "command", return_value=TESTED), patch("split_gate_evidence_merge.common_environment_identity", return_value={"rustc": "rustc 1.97.1", "just": "just 1.40.0"}):
                self.assertEqual(MODULE.main(["write", "--repo", str(root), "--gate", "coverage", *common, "--output", str(coverage)]), 0)
                self.assertEqual(MODULE.main(["write", "--repo", str(root), "--gate", "noncoverage", *common, "--output", str(noncoverage)]), 0)
                self.assertEqual(MODULE.main(["merge", "--repo", str(root), "--coverage", str(coverage), "--noncoverage", str(noncoverage), *common, "--coverage-result", "success", "--noncoverage-result", "success", "--output", str(output)]), 0)
            self.assertEqual(json.loads(output.read_text(encoding="utf-8"))["result"], "passed")


if __name__ == "__main__":
    unittest.main()
