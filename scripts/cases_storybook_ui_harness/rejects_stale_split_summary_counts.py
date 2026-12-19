import tempfile
from pathlib import Path
from .context import StorybookUiHarness
from .minimal_repo import write_minimal_repo
from .text import write_text


class RejectsStaleSplitSummaryCountsMethods:
    def test_rejects_stale_split_summary_counts(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = root / "openspec/changes/establish-kuc-atoms-molecules-catalog/storybook-menu-change-split.md"
            source = path.read_text(encoding="utf-8")
            path.write_text(source.replace("page 別描画あり: 2", "page 別描画あり: 1"), encoding="utf-8")

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "storybook menu split summary count `あり` must be 2, got 1",
                failures,
            )

    def test_rejects_missing_window_interaction_required_page_tests(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = root / "crates/katana-ui-core-storybook/src/visual/window_interaction/tests/required_page_tests.rs"
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace("component_body_pixel_diff", "component_body_delta"),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "window_interaction required-page tests missing token: component_body_pixel_diff",
                failures,
            )

    def test_rejects_layout_pages_without_specific_window_interaction_tests(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_text(
                root / "crates/katana-ui-core-storybook/src/requirements.rs",
                'const REQUIRED_PAGES: &[&str] = &["text", "button", "align-center", "scroll-area"];\n'
                "const MIN_SINGLE_NODE: usize = 1;\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "align-center: missing specific window_interaction test token: "
                "align_center_window_interaction_click_updates_preview_state",
                failures,
            )
            self.assertIn(
                "scroll-area: missing specific window_interaction test token: "
                "scroll_area_window_interaction_scroll_updates_preview_state",
                failures,
            )

    def test_rejects_missing_inspector_option_contract_test(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = root / "crates/katana-ui-core-storybook/src/visual/visual_inspector_option_contract_tests.rs"
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("Inspector option contract test is missing", failures)

    def test_rejects_inspector_option_contract_without_click_application(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = root / "crates/katana-ui-core-storybook/src/visual/visual_inspector_option_contract_tests.rs"
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace("apply_click(&mut state;", "click_state();"),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "Inspector option contract test missing token: apply_click(&mut state",
                failures,
            )

    def test_rejects_missing_inspector_fallback_status_test(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_inspector_fallback_status_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("Inspector fallback status test is missing", failures)

    def test_rejects_missing_preset_distinct_contract_for_required_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = root / "crates/katana-ui-core-storybook/src/visual/visual_text_tests.rs"
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "text: preset tabs must have a distinct rendering contract test",
                failures,
            )
