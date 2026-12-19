from __future__ import annotations
import unittest
from .context import WORKFLOW

workflow = WORKFLOW.read_text(encoding="utf-8")


class SerialBaselineWorkflowContractTests(unittest.TestCase):
    def test_manual_mode_and_coverage_mode_are_separate(self):
        self.assertIn("workflow_dispatch:", workflow)
        self.assertIn("default: coverage", workflow)
        self.assertIn("- serial-release", workflow)
        self.assertIn("github.event_name == 'workflow_dispatch' && inputs.mode == 'serial-release'", workflow)
        self.assertIn("--settings 2,4", workflow)

    def test_serial_mode_is_source_bound_and_runs_full_release_check(self):
        self.assertIn("runs-on: ubuntu-24.04", workflow)
        self.assertIn("ref: ${{ inputs.source_sha }}", workflow)
        self.assertIn('[[ "${SOURCE_SHA}" =~ ^[0-9a-f]{40}$ ]]', workflow)
        self.assertIn('[[ "${VERSION}" =~ ^v[0-9]+\\.[0-9]+\\.[0-9]+$ ]]', workflow)
        self.assertIn('just VERSION="${VERSION}" release-check', workflow)
        self.assertNotIn("release-check-noncoverage", workflow)

    def test_serial_mode_records_matching_identity_and_fails_closed(self):
        for marker in (
            "CARGO_INCREMENTAL: 0", "CARGO_PROFILE_DEV_DEBUG: line-tables-only",
            "CARGO_PROFILE_TEST_DEBUG: line-tables-only", "COVERAGE_TEST_THREADS: 2",
            "KUC_COVERAGE_EPHEMERAL_CLEANUP: 1",
            "release-preflight-ubuntu-stable-all-features", "install-headless-display.sh --with-ffmpeg",
            '"started_at"', '"ended_at"', '"duration_seconds"', '"exit_code"',
            '"rust_toolchain"', '"cargo_version"', '"just_version"',
            "source_sha and tested_sha differ", "failed to write or validate baseline evidence",
            "Upload serial baseline evidence",
        ):
            self.assertIn(marker, workflow)
        self.assertNotIn("env |", workflow)
        self.assertNotIn("set -x", workflow)
