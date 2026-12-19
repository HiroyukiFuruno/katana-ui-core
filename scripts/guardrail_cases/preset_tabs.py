import tempfile
import unittest
from pathlib import Path
from storybook_ui_harness_interaction_assertions import StorybookUiInteractionHarness
from .fixtures import write_text


class PresetTabsTest(unittest.TestCase):
    def test_rejects_preset_tab_scroll_clip_hit_guard_gap(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base = root / "crates/katana-ui-core-storybook/src/visual"
            write_text(base / "preset_tab_scroll.rs", "fn max_scroll_x_for_page() {}\n")
            write_text(base / "preset_tabs.rs", "fn draw() { canvas.with_clip(); }\n")
            write_text(
                base / "visual_preset_tab_scroll_tests.rs",
                "fn overflowing_preset_tabs_have_horizontal_scroll_range() {}\n",
            )
            write_text(base / "mod.rs", "")

            failures = (
                StorybookUiInteractionHarness(root)
                .preset_tab_scroll_clip_hit_contract_failures()
            )

            self.assertTrue(
                any("overflow scroll contract missing token: scroll_delta" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("current follow contract missing token: ensure_index_visible" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("clipping contract missing token: preset_tab_label::fit" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("label fitting contract is missing" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("hit bounds contract missing token: hit_index_at" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("scroll guard tests missing token: wheel_over_preset_tabs_scrolls_tabs_without_scrolling_root" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("scroll guard wiring is missing" in it for it in failures),
                failures,
            )

    def test_accepts_preset_tab_scroll_clip_hit_guard_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base = root / "crates/katana-ui-core-storybook/src/visual"
            write_text(
                base / "preset_tab_scroll.rs",
                "fn max_scroll_x_for_page() {}\n"
                "fn scroll_delta() { clamp_offset(); viewport_rect(); visible_index_range(); }\n"
                "fn ensure_index_visible() {\n"
                "    if tab_left < offset {}\n"
                "    if tab_right > offset + viewport_width() {}\n"
                "}\n"
                "fn active_index_scroll_x() {}\n"
                "fn hit_index_at() {\n"
                "    viewport.contains(x, y);\n"
                "    visual_rect_for_index(page, index, false, scroll_x);\n"
                "    rect.contains(x, y);\n"
                "}\n",
            )
            write_text(
                base / "preset_tabs.rs",
                "fn draw() { canvas.with_clip(); preset_tab_label::fit(); }\n",
            )
            write_text(
                base / "preset_tab_label.rs",
                "fn fit() { measure_width(); }\n"
                "const TRUNCATION_MARKER: &str = \"...\";\n"
                "fn measured_width_for_test() {}\n",
            )
            write_text(
                base / "visual_preset_tab_scroll_tests.rs",
                "fn overflowing_preset_tabs_have_horizontal_scroll_range() {}\n"
                "fn visible_preset_tab_rects_stay_fully_inside_viewport() {}\n"
                "fn rendered_preset_tabs_are_clipped_at_preview_right_edge() {\n"
                "    pixel_at(&canvas);\n"
                "}\n"
                "fn external_preset_selection_scrolls_current_tab_into_view() {\n"
                "    state.select_preset(last_preset);\n"
                "    active_tab_is_inside_viewport();\n"
                "}\n"
                "fn clicking_scrolled_preset_tab_uses_logical_tab_index() {}\n"
                "fn wheel_over_preset_tabs_scrolls_tabs_without_scrolling_root() {\n"
                "    apply_scroll_delta_at_for_test();\n"
                "    state.scroll_y;\n"
                "}\n"
                "fn external_render_preset_scrolls_active_overflow_tab_into_view() {}\n",
            )
            write_text(base / "mod.rs", "mod visual_preset_tab_scroll_tests;\n")

            failures = (
                StorybookUiInteractionHarness(root)
                .preset_tab_scroll_clip_hit_contract_failures()
            )

            self.assertEqual([], failures)
