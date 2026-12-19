from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_smoke import (
    manual_acceptance_evidence_report,
    manual_acceptance_evidence_report_failures,
    manual_acceptance_smoke_failures,
)
from .preview_click_scenario import preview_click_scenario
from .required_operations_for import progress_scenario, write_audit, write_manifest


class RunsManualAcceptanceSmokeCommandsFromQueueMethods:
    def test_runs_manual_acceptance_smoke_commands_from_queue(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            manifest = write_manifest(Path(tmp))
            commands: list[list[str]] = []

            failures = manual_acceptance_smoke_failures(
                manifest,
                lambda command: commands.append(command) or 0,
            )

            self.assertEqual([], failures)
            self.assertEqual(
                [
                    [
                        "rtk",
                        "cargo",
                        "run",
                        "--release",
                        "-p",
                        "katana-ui-core-storybook",
                        "--bin",
                        "katana-ui-core-storybook",
                        "--locked",
                        "--",
                        "--open-window",
                        "48",
                        "progress-bar",
                    ]
                ],
                commands,
            )

    def test_reports_failed_manual_acceptance_smoke_command(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            manifest = write_manifest(Path(tmp))

            failures = manual_acceptance_smoke_failures(
                manifest,
                lambda _command: 17,
            )

            self.assertEqual(
                ["progress-bar: smoke_command failed with exit code 17"],
                failures,
            )

    def test_can_run_smoke_for_one_manual_pending_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            manifest = write_manifest(
                Path(tmp),
                pages=("text", "progress-bar"),
            )
            commands: list[list[str]] = []

            failures = manual_acceptance_smoke_failures(
                manifest,
                lambda command: commands.append(command) or 0,
                pages={"progress-bar"},
            )

            self.assertEqual([], failures)
            self.assertEqual(1, len(commands))
            self.assertEqual("progress-bar", commands[0][-1])
            self.assertEqual("48", commands[0][-2])

    def test_reports_missing_acceptance_audit_evidence(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            audit = write_audit(root, [])

            failures = manual_acceptance_smoke_failures(
                manifest,
                lambda _command: 0,
                audit_path=audit,
            )

            self.assertEqual(
                [
                    "progress-bar: progress_preview_click is missing from live interaction audit",
                    "progress-bar: progress_timed_tick is missing from live interaction audit",
                    "progress-bar: progress_timed_cycle is missing from live interaction audit",
                    "progress-bar: progress_indeterminate_segment_motion is missing from live interaction audit",
                ],
                failures,
            )

    def test_reports_missing_manifest_acceptance_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            payload["ui"][0].pop("acceptance_checks")
            payload["ui"][0].pop("acceptance_observations")
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            audit = write_audit(
                root,
                [
                    preview_click_scenario("percent=82", 120),
                    progress_scenario("progress_timed_tick", "percent=82", 120),
                    progress_scenario("progress_timed_cycle", "percent=0", 120),
                    progress_scenario(
                        "progress_indeterminate_segment_motion",
                        "percent=82",
                        120,
                    ),
                ],
            )

            with self.assertRaisesRegex(ValueError, "acceptance_checks"):
                manual_acceptance_smoke_failures(
                    manifest,
                    lambda _command: 0,
                    audit_path=audit,
                )
