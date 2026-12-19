import tempfile
from pathlib import Path
from .context import StorybookUiHarness
from .minimal_repo import write_minimal_repo


class RejectsDragAndDropInstanceInteractionTestsMissingMethods:
    def test_rejects_drag_and_drop_instance_interaction_tests_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_drag_and_drop_state_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("drag-and-drop instance interaction tests are missing", failures)

    def test_rejects_command_palette_instance_interaction_test_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_command_palette_options_tests.rs"
            )
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace(
                    "command_palette_window_interaction_keeps_query_and_highlight_instance_isolated",
                    "command_palette_window_interaction_missing",
                ),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "command-palette instance interaction test missing token: "
                "command_palette_window_interaction_keeps_query_and_highlight_instance_isolated",
                failures,
            )

    def test_rejects_command_palette_options_without_runtime_state_assertions(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_command_palette_options_tests.rs"
            )
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace(
                    "assert_command_palette_runtime;",
                    "assert_command_palette_label_only;",
                ),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "command-palette option semantic state test missing token: "
                "assert_command_palette_runtime",
                failures,
            )

    def test_rejects_shortcut_cheatsheet_options_without_runtime_state_assertions(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_shortcut_cheatsheet_options_tests.rs"
            )
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace(
                    "assert_shortcut_cheatsheet_runtime;",
                    "assert_shortcut_cheatsheet_label_only;",
                ),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "shortcut-cheatsheet option semantic state test missing token: "
                "assert_shortcut_cheatsheet_runtime",
                failures,
            )

    def test_rejects_runtime_structured_options_without_runtime_state_assertions(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_runtime_structured_options_tests.rs"
            )
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace(
                    "assert_runtime_structured_state;",
                    "assert_runtime_structured_label_only;",
                ),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "runtime structured option semantic state test missing token: "
                "assert_runtime_structured_state",
                failures,
            )
