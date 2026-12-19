import tempfile
from pathlib import Path
from .context import StorybookUiHarness, StorybookUiHarnessManifest
from .minimal_manifest import write_minimal_manifest
from .minimal_repo import write_minimal_repo
from .text import write_text


class RejectsManifestMissingRequiredPageMethods:
    def test_rejects_manifest_missing_required_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_minimal_manifest(root, pages=("text",))

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "docs/storybook-77ui-interaction-manifest.json: "
                "required page missing from manifest: button",
                failures,
            )

    def test_rejects_manifest_test_placeholder_reference(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_minimal_manifest(root, pages=("text", "button"))
            manifest = root / "docs/storybook-77ui-interaction-manifest.json"
            source = manifest.read_text(encoding="utf-8")
            manifest.write_text(
                source.replace(
                    "shared:visual_interaction_tests",
                    "visual/visual_interaction_<page>_tests.rs",
                    1,
                ),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "docs/storybook-77ui-interaction-manifest.json: "
                "text.tests.visual_interaction must not use <page> placeholders",
                failures,
            )

    def test_rejects_manifest_missing_test_reference(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_minimal_manifest(root, pages=("text", "button"))
            manifest = root / "docs/storybook-77ui-interaction-manifest.json"
            source = manifest.read_text(encoding="utf-8")
            manifest.write_text(
                source.replace("shared:guard", "scripts/missing-guard.py", 1),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "docs/storybook-77ui-interaction-manifest.json: "
                "text.tests.guard reference does not exist: scripts/missing-guard.py",
                failures,
            )

    def test_rejects_manual_pending_manifest_without_manual_acceptance_smoke_guard(self) -> None:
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
                '"defaults_by_engine":{"layout_alignment":{'
                '"public_props_options":["props"],'
                '"state":["state"],'
                '"action":["action"],'
                '"event":["event"],'
                '"callback":["callback"],'
                '"required_operations":["pointer"],'
                '"tests":{'
                '"window_interaction":["shared:window"],'
                '"visual_interaction":["shared:visual"],'
                '"guard":["scripts/assert-storybook-ui-harness.py","scripts/storybook_ui_harness_manifest.py"]'
                "}}},"
                '"ui":[{'
                '"page":"progress-bar",'
                '"engine":"layout_alignment",'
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
                '"gaps":["manual_acceptance_pending: user confirmation is required"]'
                "}]"
                "}\n",
            )

            failures = StorybookUiHarnessManifest(root, ["progress-bar"]).failures()

            self.assertIn(
                "docs/storybook-77ui-interaction-manifest.json: "
                "progress-bar manual pending tests.guard must include "
                "scripts/storybook_manual_acceptance_smoke.py",
                failures,
            )
