import tempfile
from pathlib import Path
from .context import StorybookUiHarness
from .minimal_repo import write_minimal_repo
from .text import write_text


class AcceptsOptionCountsFromSplitSourceFileMethods:
    def test_accepts_option_counts_from_split_source_file(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = root / "crates/katana-ui-core-storybook/src/visual/storybook_ui_option_contract.rs"
            source = path.read_text(encoding="utf-8")
            path.write_text(
                "use super::storybook_ui_runtime_options::BUTTON_OPTIONS;\n"
                + source.split("const BUTTON_OPTIONS", 1)[0],
                encoding="utf-8",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/storybook_ui_runtime_options.rs",
                "const BUTTON_OPTIONS: [StorybookUiOptionContract; 4] = ["
                'StorybookUiOptionContract::new("a", "0", "1"),'
                'StorybookUiOptionContract::new("b", "0", "1"),'
                'StorybookUiOptionContract::new("c", "0", "1"),'
                'StorybookUiOptionContract::new("d", "0", "1"),];\n',
            )

            self.assertEqual([], StorybookUiHarness(root).failures())

    def test_accepts_multiline_storybook_option_contract_setting(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/storybook_ui_runtime_options.rs",
                "const BUTTON_OPTIONS: [StorybookUiOptionContract; 4] = ["
                "StorybookUiOptionContract::new(\n"
                '    "a",\n'
                '    "0",\n'
                '    "1",\n'
                "),"
                'StorybookUiOptionContract::new("b", "0", "1"),'
                'StorybookUiOptionContract::new("c", "0", "1"),'
                'StorybookUiOptionContract::new("d", "0", "1"),];\n',
            )

            failures = StorybookUiHarness(root).failures()

            self.assertNotIn(
                "button: Storybook option contract must cover at least 4 options",
                failures,
            )

    def test_rejects_low_preset_count(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = root / "crates/katana-ui-core-storybook/src/catalog/preset_labels.rs"
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace('"button" => &["a","b","c","d"]', '"button" => &["a","b","c"]'),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn("button: Storybook presets must expose at least 4 tabs", failures)

    def test_reads_preset_labels_from_wired_helper_modules(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_text(
                root / "crates/katana-ui-core-storybook/src/catalog/preset_labels.rs",
                '#[path = "preset_label_helper.rs"]\n'
                "mod preset_label_helper;\n"
                "fn for_page(page: &str) {\n"
                "    preset_label_helper::for_page(page).unwrap_or(&[])\n"
                "}\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/catalog/preset_label_helper.rs",
                "fn for_page(page: &str) { match page {\n"
                '    "text" => Some(&["a", "b", "c", "d"]),\n'
                '    "button" => Some(&["a", "b", "c", "d"]),\n'
                "    _ => None,\n"
                "} }\n",
            )

            self.assertEqual([], StorybookUiHarness(root).failures())

    def test_rejects_preset_helper_module_that_is_not_wired_from_entrypoint(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_text(
                root / "crates/katana-ui-core-storybook/src/catalog/preset_labels.rs",
                '#[path = "preset_label_helper.rs"]\n'
                "mod preset_label_helper;\n"
                "fn for_page(page: &str) { match page {\n"
                '    "text" => &["a", "b", "c", "d"],\n'
                "    _ => &[],\n"
                "} }\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/catalog/preset_label_helper.rs",
                "fn for_page(page: &str) { match page {\n"
                '    "button" => Some(&["a", "b", "c", "d"]),\n'
                "    _ => None,\n"
                "} }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn("button: missing explicit Storybook preset labels", failures)

    def test_reads_options_from_wired_child_module(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = root / "crates/katana-ui-core-storybook/src/visual/storybook_ui_option_contract.rs"
            source = path.read_text(encoding="utf-8")
            path.write_text(
                "use super::storybook_ui_diagnostics_options::BUTTON_OPTIONS;\n"
                + source.replace(
                    "const BUTTON_OPTIONS: [StorybookUiOptionContract; 4] = ["
                    'StorybookUiOptionContract::new("a", "0", "1"),'
                    'StorybookUiOptionContract::new("b", "0", "1"),'
                    'StorybookUiOptionContract::new("c", "0", "1"),'
                    'StorybookUiOptionContract::new("d", "0", "1"),];\n',
                    "",
                ),
                encoding="utf-8",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/storybook_ui_diagnostics_options.rs",
                "const BUTTON_OPTIONS: [StorybookUiOptionContract; 4] = ["
                'StorybookUiOptionContract::new("a", "0", "1"),'
                'StorybookUiOptionContract::new("b", "0", "1"),'
                'StorybookUiOptionContract::new("c", "0", "1"),'
                'StorybookUiOptionContract::new("d", "0", "1"),];\n',
            )

            self.assertEqual([], StorybookUiHarness(root).failures())
