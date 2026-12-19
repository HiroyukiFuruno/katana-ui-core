import tempfile
from pathlib import Path
from .context import StorybookUiHarness, StorybookUiHarnessManifest
from .minimal_manifest import write_progress_manifest
from .minimal_repo import write_minimal_repo
from .text import write_text


class RejectsTextManualPendingWithoutSelectionCopyChecksMethods:
    def test_rejects_text_manual_pending_without_selection_copy_checks(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(root / "scripts/assert-storybook-ui-harness.py", "# fixture\n")
            write_text(root / "scripts/storybook_ui_harness_manifest.py", "# fixture\n")
            write_text(root / "scripts/storybook_manual_acceptance_queue.py", "# fixture\n")
            write_text(root / "scripts/test_storybook_manual_acceptance_queue.py", "# fixture\n")
            write_text(
                root / "scripts/storybook_manual_acceptance_smoke.py",
                "storybook-manual-acceptance-evidence.json\n"
                "manual_acceptance_evidence_report\n"
                "write_evidence_report\n"
                '"command": entry.get("command")\n'
                '"smoke_command": entry.get("smoke_command")\n'
                '"minimum_observation_frames": entry.get("minimum_observation_frames")\n',
            )
            write_text(root / "scripts/test_storybook_manual_acceptance_smoke.py", "# fixture\n")
            write_text(
                root / "docs/storybook-77ui-interaction-manifest.json",
                "{"
                '"schema_version":1,'
                '"ui":[{'
                '"page":"text",'
                '"audit_status":"partial",'
                '"manual_acceptance_order":10,'
                '"dependency_layer":"foundation-text-selection",'
                '"depends_on":[],'
                '"required_operations":["drag","keyboard"],'
                '"minimum_observation_frames":1,'
                '"acceptance_checks":[],'
                '"acceptance_observations":["manual"],'
                '"gaps":["manual_acceptance_pending: user confirmation is required"]'
                "}]"
                "}\n",
            )
            write_text(
                root / "Justfile",
                "storybook-manual-acceptance-smoke:\n"
                "    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_smoke.py\n"
                "    cargo run -- --headless-interaction-audit\n"
                "storybook-regression: storybook-manual-acceptance-smoke\n",
            )

            failures = StorybookUiHarness(root).manual_acceptance_queue_failures()

            self.assertIn(
                "text: acceptance_checks must be a non-empty string array",
                failures,
            )

    def test_rejects_manual_acceptance_smoke_without_evidence_report(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            smoke = root / "scripts/storybook_manual_acceptance_smoke.py"
            smoke.write_text(
                smoke.read_text(encoding="utf-8").replace(
                    "manual_acceptance_evidence_report",
                    "manual_acceptance_label_only_report",
                ),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "manual acceptance smoke must write storybook-manual-acceptance-evidence.json",
                failures,
            )

    def test_rejects_manual_acceptance_smoke_without_replay_command_evidence(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            smoke = root / "scripts/storybook_manual_acceptance_smoke.py"
            smoke.write_text(
                smoke.read_text(encoding="utf-8").replace(
                    '"smoke_command": entry.get("smoke_command"),',
                    "",
                ),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "manual acceptance smoke must write storybook-manual-acceptance-evidence.json",
                failures,
            )

    def test_rejects_verified_progress_bar_without_tick_and_core_evidence(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_progress_manifest(root, evidence=("old progress evidence",))

            failures = StorybookUiHarnessManifest(root, ["progress-bar"]).failures()

            self.assertIn(
                "docs/storybook-77ui-interaction-manifest.json: "
                "progress-bar evidence must include "
                "progress_bar_timed_tick_advances_via_core_progress_action",
                failures,
            )
            self.assertIn(
                "docs/storybook-77ui-interaction-manifest.json: "
                "progress-bar evidence must include "
                "progress_bar_dedicated_render_uses_core_progress_bar_public_api",
                failures,
            )
            self.assertIn(
                "docs/storybook-77ui-interaction-manifest.json: "
                "progress-bar evidence must include "
                "progress_bar_live_audit_reports_indeterminate_segment_motion",
                failures,
            )
            self.assertIn(
                "docs/storybook-77ui-interaction-manifest.json: "
                "progress-bar evidence must include "
                "progress_bar_indeterminate_segment_moves_on_runtime_tick",
                failures,
            )

    def test_rejects_low_option_count(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = root / "crates/katana-ui-core-storybook/src/visual/storybook_ui_option_contract.rs"
            source = path.read_text(encoding="utf-8")
            path.write_text(source.replace("new(\"d\", \"0\", \"1\"),", ""), encoding="utf-8")

            failures = StorybookUiHarness(root).failures()

            self.assertIn("text: Storybook option contract must cover at least 4 options", failures)
