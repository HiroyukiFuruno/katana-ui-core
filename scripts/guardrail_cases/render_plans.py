import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class RenderPlansTest(unittest.TestCase):
    def test_rejects_missing_svg_render_plan_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/render_model/svg_icon_render_plan.rs",
                "pub struct UiSvgIconRenderPlan { pub svg_source: String }\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/render_model/mod.rs",
                "mod svg_icon_render_plan;\n",
            )

            failures = KucGuardrails(root).adapter_svg_render_plan_failures()

            self.assertGreaterEqual(len(failures), 3)
            self.assertTrue(
                any("core/tests/svg_icon_render_plan_contract.rs" in it for it in failures),
                failures,
            )

    def test_accepts_svg_render_plan_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/render_model/svg_icon_render_plan.rs",
                "pub struct UiSvgIconRenderPlan {\n"
                "    pub svg_source: String,\n"
                "    pub view_box: String,\n"
                "    pub path_summary: String,\n"
                "    pub paint_policy: super::UiSvgPaintPolicy,\n"
                "    pub theme_token: String,\n"
                "    pub callback: String,\n"
                "}\n"
                "impl UiSvgIconRenderPlan {\n"
                "    pub fn collect_from_tree() { leading_slot; trailing_icon_buttons; }\n"
                "}\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/render_model/svg_icon_pixel_plan.rs",
                "pub struct UiSvgIconViewBox;\n"
                "pub struct UiSvgIconPixelPlan {\n"
                "    pub viewport: UiRect,\n"
                "    pub scale_x_milli: u32,\n"
                "    pub scale_y_milli: u32,\n"
                "    pub pixel_ready: bool,\n"
                "}\n"
                "const DEFAULT_SVG_ICON_BOX_PX: u32 = 16;\n"
                "fn collect() { UiSvgIconRenderPlan::collect_from_tree(); }\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/render_model/mod.rs",
                "pub use svg_icon_pixel_plan::{UiSvgIconPixelPlan, UiSvgIconViewBox};\n"
                "pub use svg_icon_render_plan::UiSvgIconRenderPlan;\n",
            )
            write_text(
                root / "crates/katana-ui-core/tests/svg_icon_render_plan_contract.rs",
                "CALLER_SEARCH_SVG\n"
                "CALLER_CLEAR_SVG\n"
                "UiSvgIconRenderPlan::collect_from_tree\n"
                "UiSvgIconPixelPlan::collect_from_tree\n"
                "svg_icon_pixel_plan_preserves_viewbox_scale_and_paint_contract\n"
                "semantic_fingerprint_changes_when_text_entry_svg_or_callback_changes\n"
                "svg_icon_render_plan_preserves_external_svg_metadata_for_adapters\n"
                "UiSvgPaintPolicy::StrokeOnly\n",
            )

            failures = KucGuardrails(root).adapter_svg_render_plan_failures()

            self.assertEqual([], failures)

    def test_rejects_missing_host_action_render_plan_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/render_model/host_action_types.rs",
                "pub struct UiHostActionPlan { pub action_id: String }\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/render_model/mod.rs",
                "mod host_action_plan;\n"
                "mod host_action_types;\n",
            )

            failures = KucGuardrails(root).host_action_render_plan_failures()

            self.assertGreaterEqual(len(failures), 3)
            self.assertTrue(
                any("host_action_plan_contract.rs" in it for it in failures),
                failures,
            )

    def test_accepts_host_action_render_plan_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/render_model/host_action_types.rs",
                "pub struct UiHostActionPlan {\n"
                "    pub action_id: String,\n"
                "    pub enabled: bool,\n"
                "}\n"
                "ui.link.open\n"
                "ui.disclosure.\n"
                "ui.image.highlight\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/render_model/host_action_plan.rs",
                "impl UiHostActionPlan {\n"
                "    pub fn collect_from_tree() {}\n"
                "}\n"
                "push_context_menu_item_plans\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/render_model/common.rs",
                "pub host_actions: Vec<UiHostActionSpec>\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/render_model/mod.rs",
                "pub use host_action_types::{UiHostActionPlan, UiHostActionSpec};\n",
            )
            write_text(
                root / "crates/katana-ui-core/tests/host_action_plan_contract.rs",
                "generic_host_action_plan_collects_action_ids_and_enabled_state\n"
                "app.toolbar.\n"
                "ui.surface.\n"
                "UI_IMAGE_HIGHLIGHT_ACTION_ID\n",
            )

            failures = KucGuardrails(root).host_action_render_plan_failures()

            self.assertEqual([], failures)
