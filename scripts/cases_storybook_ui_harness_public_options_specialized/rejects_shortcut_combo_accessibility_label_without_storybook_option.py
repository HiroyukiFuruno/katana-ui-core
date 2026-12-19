from cases_storybook_ui_harness.context import StorybookUiHarness
from cases_storybook_ui_harness.text import write_text
from cases_storybook_ui_harness_public_options.temporary_storybook_repo import (
    TemporaryStorybookRepo,
    add_option_page,
)


class RejectsShortcutComboAccessibilityLabelWithoutStorybookOptionMethods:
    def test_rejects_shortcut_combo_accessibility_label_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/shortcut_combo.rs",
                "impl ShortcutCombo { pub fn accessibility_label(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "shortcut-combo: public option `pub fn accessibility_label` "
                "missing Storybook Inspector option `shortcut_combo.a11y_label`",
                failures,
            )

    def test_rejects_status_bar_message_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/status_bar.rs",
                "impl StatusBar { pub fn message(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "status-bar: public option `pub fn message` "
                "missing Storybook Inspector option `status_bar.message`",
                failures,
            )

    def test_rejects_empty_state_content_options_without_storybook_options(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/empty_state/mod.rs",
                "impl EmptyState {\n"
                "pub fn new(heading: impl Into<String>) -> Self { todo!() }\n"
                "pub fn body(mut self) -> Self { self }\n"
                "pub fn icon(mut self) -> Self { self }\n"
                "pub fn illustration(mut self) -> Self { self }\n"
                "}\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "empty-state: public option `pub fn new` "
                "missing Storybook Inspector option `empty_state.heading`",
                failures,
            )
            self.assertIn(
                "empty-state: public option `pub fn body` "
                "missing Storybook Inspector option `empty_state.body`",
                failures,
            )
            self.assertIn(
                "empty-state: public option `pub fn icon` "
                "missing Storybook Inspector option `empty_state.icon`",
                failures,
            )
            self.assertIn(
                "empty-state: public option `pub fn illustration` "
                "missing Storybook Inspector option `empty_state.illustration`",
                failures,
            )

    def test_rejects_toolbar_nested_public_options_without_storybook_options(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/toolbar/action_model.rs",
                "impl ToolbarAction {\n"
                "pub fn tooltip(mut self) -> Self { self }\n"
                "pub fn accessibility_label(mut self) -> Self { self }\n"
                "}\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/molecule/toolbar/group_model.rs",
                "impl ToolbarGroup { pub fn label(mut self) -> Self { self } }\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/molecule/toolbar/split_model.rs",
                "impl SplitActionPart { pub fn disabled(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "toolbar: public option `pub fn tooltip` "
                "missing Storybook Inspector option `toolbar.action_tooltip`",
                failures,
            )
            self.assertIn(
                "toolbar: public option `pub fn accessibility_label` "
                "missing Storybook Inspector option `toolbar.action_a11y`",
                failures,
            )
            self.assertIn(
                "toolbar: public option `pub fn label` "
                "missing Storybook Inspector option `toolbar.group_label`",
                failures,
            )
            self.assertIn(
                "toolbar: public option `pub fn disabled` "
                "missing Storybook Inspector option `toolbar.split_disabled`",
                failures,
            )

    def test_rejects_diagnostics_bulk_action_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/structured/diagnostics_list/actions.rs",
                "enum DiagnosticsListAction { OpenBulkPreview }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "diagnostics-list: public option `OpenBulkPreview` "
                "missing Storybook Inspector option `diagnostics.bulk_action`",
                failures,
            )

    def test_rejects_diagnostics_fix_preview_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/structured/diagnostics_list/types.rs",
                "impl DiagnosticItem { pub fn fix_preview(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "diagnostics-list: public option `pub fn fix_preview` "
                "missing Storybook Inspector option `diagnostics.fix_preview`",
                failures,
            )
