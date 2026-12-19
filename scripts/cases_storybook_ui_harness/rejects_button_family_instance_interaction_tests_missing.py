import tempfile
from pathlib import Path
from .context import StorybookUiHarness
from .minimal_repo import write_minimal_repo


class RejectsButtonFamilyInstanceInteractionTestsMissingMethods:
    def test_rejects_button_family_instance_interaction_tests_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_button_instance_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("button family instance interaction tests are missing", failures)

    def test_rejects_selection_instance_interaction_tests_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_selection_instance_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("selection instance interaction tests are missing", failures)

    def test_rejects_selection_list_preset_instance_interaction_tests_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_selection_list_preset_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("selection-list preset instance interaction tests are missing", failures)

    def test_rejects_side_menu_instance_interaction_tests_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_side_menu_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("side-menu instance interaction tests are missing", failures)

    def test_rejects_tree_view_instance_interaction_tests_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tree_view_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("tree-view instance interaction tests are missing", failures)

    def test_rejects_menu_instance_interaction_tests_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_menu_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("menu instance interaction tests are missing", failures)

    def test_rejects_context_menu_instance_interaction_tests_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_context_menu_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("context-menu instance interaction tests are missing", failures)

    def test_rejects_color_picker_instance_interaction_tests_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_color_picker_options_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("color-picker-rgba instance interaction tests are missing", failures)

    def test_rejects_color_picker_options_without_runtime_state_assertions(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_color_picker_options_tests.rs"
            )
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace("assert_color_picker_runtime;", "assert_color_picker_label_only;"),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "color-picker option semantic state test missing token: "
                "assert_color_picker_runtime",
                failures,
            )
