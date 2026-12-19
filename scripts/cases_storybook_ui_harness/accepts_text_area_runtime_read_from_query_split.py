import tempfile
from pathlib import Path
from .context import StorybookUiHarness
from .minimal_repo import write_minimal_repo
from .text import write_text


class AcceptsTextAreaRuntimeReadFromQuerySplitMethods:
    def test_accepts_text_area_runtime_read_from_query_split(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/text_area_screen_state.rs",
                "struct TextAreaStateStore { instances: BTreeMap<&'static str, TextAreaRuntimeState> }\n"
                'const DEFAULT_TEXT_AREA_INSTANCE: &str = "text-area.preview";\n',
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/screen_state_text_area.rs",
                "fn text_area_runtime_mut_for(instance) {}\n",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/screen_state_text_area_scroll.rs",
                "fn text_area_runtime_mut_for(instance) {}\n",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/screen_state_text_area_queries.rs",
                "fn text_area_runtime_for(instance) {}\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertNotIn(
                "text-area Storybook preview state must read runtime store",
                failures,
            )

    def test_rejects_preset_tab_labels_without_measured_clip(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/preset_tabs.rs",
                "fn draw_tab_label() {}\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "preset tab labels must be measured and clipped inside each tab: missing preset_tab_label::fit",
                failures,
            )

    def test_rejects_button_family_contract_without_menu_button_cursor(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/window_interaction/tests/button_operation_tests.rs"
            )
            source = path.read_text(encoding="utf-8")
            path.write_text(source.replace('"menu-button"', '"menu"'), encoding="utf-8")

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                'button cursor contract missing token: "menu-button"',
                failures,
            )

    def test_rejects_button_family_contract_without_menu_hover_border(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = root / "crates/katana-ui-core-storybook/src/visual/visual_interaction_menu_button_tests.rs"
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace("menu_button_hover_draws_shared_button_family_border_token", ""),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "menu-button hover contract missing token: "
                "menu_button_hover_draws_shared_button_family_border_token",
                failures,
            )

    def test_rejects_button_family_contract_without_measured_center(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = root / "crates/katana-ui-core-storybook/src/visual/visual_interaction_button_center_tests.rs"
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace("measure_button_label_width", "label_chars_count"),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "button measured center contract missing token: measure_button_label_width",
                failures,
            )

    def test_rejects_button_option_contract_without_action_event_state(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_inspector_button_preset_tests.rs"
            )
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace(
                    "button_inspector_rows_apply_action_event_and_state_for_every_button_page",
                    "button_inspector_rows_select_matching_preset_tabs_only",
                ),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "button option state contract missing token: "
                "button_inspector_rows_apply_action_event_and_state_for_every_button_page",
                failures,
            )
