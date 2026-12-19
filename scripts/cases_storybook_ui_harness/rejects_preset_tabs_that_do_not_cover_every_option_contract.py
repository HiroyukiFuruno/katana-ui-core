import tempfile
from pathlib import Path
from .context import StorybookUiHarness
from .minimal_repo import write_minimal_repo
from .text import write_text


class RejectsPresetTabsThatDoNotCoverEveryOptionContractMethods:
    def test_rejects_preset_tabs_that_do_not_cover_every_option_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/storybook_ui_option_contract.rs"
            )
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace(
                    "const BUTTON_OPTIONS: [StorybookUiOptionContract; 4] = ["
                    'StorybookUiOptionContract::new("a", "0", "1"),'
                    'StorybookUiOptionContract::new("b", "0", "1"),'
                    'StorybookUiOptionContract::new("c", "0", "1"),'
                    'StorybookUiOptionContract::new("d", "0", "1"),];',
                    "const BUTTON_OPTIONS: [StorybookUiOptionContract; 5] = ["
                    'StorybookUiOptionContract::new("a", "0", "1"),'
                    'StorybookUiOptionContract::new("b", "0", "1"),'
                    'StorybookUiOptionContract::new("c", "0", "1"),'
                    'StorybookUiOptionContract::new("d", "0", "1"),'
                    'StorybookUiOptionContract::new("e", "0", "1"),];',
                ),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "button: Storybook preset tabs must cover every option contract "
                "(4 presets < 5 options)",
                failures,
            )

    def test_rejects_public_option_without_storybook_inspector_option(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_text(
                root / "crates/katana-ui-core/src/atom/typed.rs",
                "impl Input { pub fn clear_action(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "text-input: public option `pub fn clear_action` "
                "missing Storybook Inspector option `text_entry.clear_action`",
                failures,
            )

    def test_accepts_public_option_when_storybook_inspector_option_exists(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_text(
                root / "crates/katana-ui-core/src/atom/typed.rs",
                "impl Input { pub fn clear_action(mut self) -> Self { self } }\n",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/storybook_ui_form_options.rs",
                "const INPUT_OPTIONS: [StorybookUiOptionContract; 1] = ["
                'StorybookUiOptionContract::new("text_entry.clear_action", "none", "visible"),'
                "];\n",
            )
            path = root / "crates/katana-ui-core-storybook/src/visual/storybook_ui_option_contract.rs"
            source = path.read_text(encoding="utf-8")
            path.write_text(
                "use super::storybook_ui_form_options::INPUT_OPTIONS;\n"
                + source.replace(
                    '"button" => &BUTTON_OPTIONS,',
                    '"button" => &BUTTON_OPTIONS, "text-input" => &INPUT_OPTIONS,',
                ),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertNotIn(
                "text-input: public option `pub fn clear_action` "
                "missing Storybook Inspector option `text_entry.clear_action`",
                failures,
            )

    def test_rejects_button_common_public_option_without_storybook_inspector_option(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_text(
                root / "crates/katana-ui-core/src/atom/mod.rs",
                "impl Button { pub fn focusable(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "button: public option `pub fn focusable` "
                "missing Storybook Inspector option `focusable`",
                failures,
            )

    def test_accepts_button_common_public_option_when_storybook_inspector_option_exists(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(
                root,
                option_arm=(
                    '"button" | "text-button" | "svg-button" | "icon-text-button" '
                    "=> &BUTTON_OPTIONS,"
                ),
            )
            write_text(
                root / "crates/katana-ui-core/src/atom/mod.rs",
                "impl Button { pub fn focusable(mut self) -> Self { self } }\n",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/storybook_ui_runtime_options.rs",
                "const BUTTON_OPTIONS: [StorybookUiOptionContract; 4] = ["
                'StorybookUiOptionContract::new("focusable", "true", "false"),'
                'StorybookUiOptionContract::new("b", "0", "1"),'
                'StorybookUiOptionContract::new("c", "0", "1"),'
                'StorybookUiOptionContract::new("d", "0", "1"),];\n',
            )
            path = root / "crates/katana-ui-core-storybook/src/visual/storybook_ui_option_contract.rs"
            path.write_text(
                "use super::storybook_ui_runtime_options::BUTTON_OPTIONS;\n"
                + path.read_text(encoding="utf-8"),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertNotIn(
                "button: public option `pub fn focusable` "
                "missing Storybook Inspector option `focusable`",
                failures,
            )
