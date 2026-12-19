import tempfile
from pathlib import Path
from .context import StorybookUiHarness, StorybookUiHarnessManifest
from .minimal_repo import write_minimal_repo
from .text import write_text


class RejectsManualPendingManifestWithoutAcceptanceContractMethods:
    def test_rejects_manual_pending_manifest_without_acceptance_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(root / "scripts/assert-storybook-ui-harness.py", "# fixture\n")
            write_text(root / "scripts/storybook_ui_harness_manifest.py", "# fixture\n")
            write_text(root / "scripts/storybook_manual_acceptance_smoke.py", "# fixture\n")
            write_text(root / "scripts/test_storybook_manual_acceptance_smoke.py", "# fixture\n")
            write_text(
                root / "docs/storybook-77ui-interaction-manifest.json",
                "{"
                '"schema_version":1,'
                '"policy":{'
                '"harness_scope":"core_public_api_harness",'
                '"uses_storybook_only_state":false,'
                '"uses_inspector_only_change":false,'
                '"uses_preset_label_only_change":false,'
                '"bypasses_core_public_api":false'
                "},"
                '"ui":[{'
                '"page":"progress-bar",'
                '"group":"atoms",'
                '"engine":"layout_alignment",'
                '"public_props_options":["props"],'
                '"state":["state"],'
                '"action":["action"],'
                '"event":["event"],'
                '"callback":["callback"],'
                '"required_operations":["pointer","timed_tick"],'
                '"minimum_observation_frames":48,'
                '"tests":{'
                '"window_interaction":["shared:window"],'
                '"visual_interaction":["shared:visual"],'
                '"guard":["scripts/storybook_manual_acceptance_smoke.py","scripts/test_storybook_manual_acceptance_smoke.py"]'
                "},"
                '"audit_status":"partial",'
                '"evidence":['
                '"progress_bar_timed_tick_advances_via_core_progress_action",'
                '"progress_bar_timed_tick_cycles_after_reaching_maximum",'
                '"progress_bar_live_audit_reports_timed_tick_progress_contract",'
                '"progress_bar_live_audit_reports_timed_cycle_after_maximum",'
                '"progress_bar_live_audit_reports_indeterminate_segment_motion",'
                '"progress_bar_indeterminate_segment_moves_on_runtime_tick",'
                '"progress_bar_dedicated_render_uses_core_progress_bar_public_api",'
                '"progress_bar_window_runtime_tick_repaints_meter_body",'
                '"progress_bar_window_runtime_tick_cycles_after_maximum"'
                "],"
                '"acceptance_checks":["progress_timed_tick","progress_timed_cycle"],'
                '"acceptance_observations":["meter advances from 65% to 82%"],'
                '"gaps":["manual_acceptance_pending: user confirmation is required"]'
                "}]"
                "}\n",
            )
            manifest = root / "docs/storybook-77ui-interaction-manifest.json"
            source = manifest.read_text(encoding="utf-8")
            source = source.replace(
                '"acceptance_checks":["progress_timed_tick","progress_timed_cycle"],',
                "",
            )
            source = source.replace(
                '"acceptance_observations":["meter advances from 65% to 82%"],',
                "",
            )
            source = source.replace('"minimum_observation_frames":48,', "")
            manifest.write_text(source, encoding="utf-8")

            failures = StorybookUiHarnessManifest(root, ["progress-bar"]).failures()

            self.assertIn(
                "docs/storybook-77ui-interaction-manifest.json: "
                "progress-bar.acceptance_checks must be a non-empty array while manual acceptance is pending",
                failures,
            )
            self.assertIn(
                "docs/storybook-77ui-interaction-manifest.json: "
                "progress-bar.acceptance_observations must be a non-empty array while manual acceptance is pending",
                failures,
            )
            self.assertIn(
                "docs/storybook-77ui-interaction-manifest.json: "
                "progress-bar.minimum_observation_frames must be a positive integer while manual acceptance is pending",
                failures,
            )

    def test_rejects_manual_acceptance_smoke_without_fresh_live_audit(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            justfile = root / "Justfile"
            justfile.write_text(
                justfile.read_text(encoding="utf-8").replace(
                    "    cargo run --release -p katana-ui-core-storybook --bin "
                    "katana-ui-core-storybook --locked -- --headless-interaction-audit\n",
                    "",
                ),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "Justfile: storybook-manual-acceptance-smoke must regenerate live interaction audit",
                failures,
            )
