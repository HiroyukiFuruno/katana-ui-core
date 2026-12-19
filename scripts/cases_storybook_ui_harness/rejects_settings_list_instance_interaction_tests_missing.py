import tempfile
from pathlib import Path
from .context import StorybookUiHarness
from .minimal_repo import write_minimal_repo


class RejectsSettingsListInstanceInteractionTestsMissingMethods:
    def test_rejects_settings_list_instance_interaction_tests_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_settings_list_options_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("settings-list instance interaction tests are missing", failures)

    def test_rejects_settings_list_options_without_runtime_state_assertions(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_settings_list_options_tests.rs"
            )
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace("assert_settings_list_runtime;", "assert_settings_list_label_only;"),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "settings-list option semantic state test missing token: "
                "assert_settings_list_runtime",
                failures,
            )

    def test_rejects_diagnostics_list_instance_interaction_tests_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_diagnostics_list_options_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("diagnostics-list instance interaction tests are missing", failures)

    def test_rejects_diagnostics_list_options_without_runtime_state_assertions(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_diagnostics_list_options_tests.rs"
            )
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace(
                    "assert_diagnostics_list_runtime;",
                    "assert_diagnostics_list_label_only;",
                ),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "diagnostics-list option semantic state test missing token: "
                "assert_diagnostics_list_runtime",
                failures,
            )

    def test_rejects_toolbar_instance_interaction_tests_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_toolbar_state_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("toolbar instance interaction tests are missing", failures)

    def test_rejects_text_input_instance_interaction_tests_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_text_input_state_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("text-input instance interaction tests are missing", failures)

    def test_rejects_text_area_instance_interaction_tests_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_text_area_state_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn("text-area instance interaction tests are missing", failures)

    def test_rejects_dynamic_array_instance_interaction_tests_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_dynamic_array_editor_state_tests.rs"
            )
            path.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "dynamic-array-editor instance interaction tests are missing",
                failures,
            )
