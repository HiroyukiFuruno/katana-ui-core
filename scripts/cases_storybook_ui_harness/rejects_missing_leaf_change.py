import tempfile
from pathlib import Path
from storybook_ui_harness_interaction_assertions import StorybookUiInteractionHarness
from storybook_ui_harness_sources import StorybookUiHarnessSources
from .context import StorybookUiHarness
from .minimal_repo import write_minimal_repo
from .text import write_text


class RejectsMissingLeafChangeMethods:
    def test_rejects_missing_leaf_change(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            leaf = root / "openspec/changes/storybook-page-text/proposal.md"
            leaf.unlink()

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "text: leaf change `storybook-page-text` missing openspec/changes/storybook-page-text/proposal.md",
                failures,
            )

    def test_rejects_missing_priority_number(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_text(
                root
                / "openspec/changes/establish-kuc-atoms-molecules-catalog/storybook-menu-priority-order.md",
                "| priority | menu page | leaf change | reason |\n"
                "| --- | --- | --- | --- |\n"
                "| SB-001 | `text` | `storybook-page-text` | test |\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn("button: Storybook menu page missing priority number", failures)

    def test_rejects_missing_dedicated_draw_branch(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/dedicated.rs",
                'fn draw_page(page: &str) { match page { "text" => text(), _ => draw() } }\n',
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "button: split table says page-specific rendering exists, but draw_page has no branch",
                failures,
            )

    def test_reads_dedicated_dispatch_module_only_when_wired_from_draw_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            dedicated = root / "crates/katana-ui-core-storybook/src/visual/dedicated.rs"
            write_text(
                dedicated,
                '#[path = "dedicated_dispatch.rs"]\n'
                "mod dedicated_dispatch;\n"
                "fn draw_page(page: &str) { dedicated_dispatch::draw(page); }\n",
            )
            write_text(
                dedicated.with_name("dedicated_dispatch.rs"),
                "fn draw(page: &str) { match page {\n"
                '    "text" | "button" => render(),\n'
                "    _ => fallback(),\n"
                "} }\n",
            )

            sources = StorybookUiHarnessSources(root)
            self.assertEqual({"text", "button"}, sources.dedicated_pages())

            write_text(
                dedicated,
                '#[path = "dedicated_dispatch.rs"]\n'
                "mod dedicated_dispatch;\n"
                "fn draw_page(page: &str) { fallback(page); }\n",
            )
            failures = StorybookUiHarness.dedicated_page_failures(
                {"button": "page別描画あり"}, sources.dedicated_pages()
            )

            self.assertEqual(
                ["button: split table says page-specific rendering exists, but draw_page has no branch"],
                failures,
            )

    def test_reads_diagnostics_runtime_child_only_when_wired(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            relative = (
                "crates/katana-ui-core-storybook/src/visual/"
                "visual_interaction_diagnostics_list_options_tests.rs"
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/mod.rs",
                "mod visual_interaction_diagnostics_list_options_tests;\n",
            )
            write_text(
                root / relative,
                '#[path = "visual_interaction_diagnostics_list_options_tests/runtime.rs"]\n'
                "mod runtime;\n"
                "use runtime::assert_diagnostics_list_runtime;\n"
                "fn diagnostics_list_window_interaction_keeps_filter_bulk_fix_preview_instance_isolated() {\n"
                " state.select_instance(PRIMARY_INSTANCE); state.select_instance(SECONDARY_INSTANCE);\n"
                " diagnostic_fix_preview; diagnostic_fix_preview_toggled; diagnostic_bulk_apply;\n"
                " has_error_filter; has_bulk_applied; has_fix_preview;\n"
                " assert_diagnostics_list_runtime(); settings_diagnostics_option; molecule_settings_changed;\n"
                " state.screen_state.last_setting_value; component_body_pixel_diff;\n"
                "}\n",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/"
                "visual_interaction_diagnostics_list_options_tests/runtime.rs",
                "fn assert_diagnostics_list_runtime() { option_state();\n"
                " options.group_by_source; options.sort_by_location;\n"
                " options.virtualization_windowed; options.fix_preview_collapsed;\n"
                "}\n",
            )

            interaction = StorybookUiInteractionHarness(root)
            self.assertEqual([], interaction.diagnostics_list_instance_interaction_contract_failures())

            write_text(
                root / relative,
                '#[path = "visual_interaction_diagnostics_list_options_tests/runtime.rs"]\n'
                "mod runtime;\n"
                "fn diagnostics_list_window_interaction_keeps_filter_bulk_fix_preview_instance_isolated() {}\n",
            )
            failures = interaction.diagnostics_list_instance_interaction_contract_failures()

            self.assertIn(
                "diagnostics-list instance interaction test missing token: option_state()",
                failures,
            )
