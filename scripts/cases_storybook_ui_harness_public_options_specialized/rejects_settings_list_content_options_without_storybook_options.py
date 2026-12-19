from cases_storybook_ui_harness.context import StorybookUiHarness
from cases_storybook_ui_harness.text import write_text
from cases_storybook_ui_harness_public_options.temporary_storybook_repo import (
    TemporaryStorybookRepo,
    add_option_page,
)


class RejectsSettingsListContentOptionsWithoutStorybookOptionsMethods:
    def test_rejects_settings_list_content_options_without_storybook_options(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/app_primitives/settings/mod.rs",
                "impl SettingsList {\n"
                "pub fn new(label: impl Into<String>) -> Self { todo!() }\n"
                "pub fn section(mut self) -> Self { self }\n"
                "}\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/molecule/app_primitives/settings/field.rs",
                "impl SettingsSection {\n"
                "pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self { todo!() }\n"
                "pub fn description(mut self) -> Self { self }\n"
                "pub fn icon(mut self) -> Self { self }\n"
                "pub fn field(mut self) -> Self { self }\n"
                "pub fn footer(mut self) -> Self { self }\n"
                "pub const fn collapsible(mut self) -> Self { self }\n"
                "pub const fn default_collapsed(mut self) -> Self { self }\n"
                "}\n"
                "impl SettingsField {\n"
                "pub fn new(id: impl Into<String>, label: impl Into<String>, control: SettingsControl) -> Self { todo!() }\n"
                "pub fn description(mut self) -> Self { self }\n"
                "}\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/molecule/app_primitives/settings/control.rs",
                "impl SettingsControlOption {\n"
                "pub fn new(label: impl Into<String>, value: SettingsValue) -> Self { todo!() }\n"
                "}\n"
                "impl SettingsControl {\n"
                "pub fn custom(node: UiNode) -> Self { todo!() }\n"
                "pub fn set_value(mut self) -> Self { self }\n"
                "}\n",
            )

            failures = StorybookUiHarness(root).failures()

            for public_option, inspector_option in [
                ("pub fn new", "settings_list.label"),
                ("pub fn section", "settings_list.sections"),
                ("pub fn new", "settings_list.section_label"),
                ("pub fn description", "settings_list.section_description"),
                ("pub fn icon", "settings_list.section_icon"),
                ("pub fn field", "settings_list.field_count"),
                ("pub fn footer", "settings_list.section_footer"),
                ("pub const fn collapsible", "settings_list.section_collapsible"),
                ("pub const fn default_collapsed", "settings_list.default_collapsed"),
                ("pub fn new", "settings_list.field_label"),
                ("pub fn description", "settings_list.field_description"),
                ("pub fn new", "settings_list.control_options"),
                ("pub fn custom", "settings_list.custom_control"),
                ("pub fn set_value", "settings_list.set_value"),
            ]:
                self.assertIn(
                    f"settings-list: public option `{public_option}` "
                    f"missing Storybook Inspector option `{inspector_option}`",
                    failures,
                )

    def test_rejects_shortcut_cheatsheet_selected_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/shortcut_cheatsheet.rs",
                "enum ShortcutCheatsheetAction { SelectShortcut(String) }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "shortcut-cheatsheet: public option `SelectShortcut` "
                "missing Storybook Inspector option `shortcut_cheatsheet.selected`",
                failures,
            )

    def test_rejects_shortcut_cheatsheet_result_count_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/shortcut_cheatsheet.rs",
                "impl ShortcutCheatsheet { pub fn visible_items(&self) -> Vec<()> { Vec::new() } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "shortcut-cheatsheet: public option `pub fn visible_items` "
                "missing Storybook Inspector option `shortcut_cheatsheet.result_count`",
                failures,
            )

    def test_rejects_shortcut_cheatsheet_content_options_without_storybook_options(
        self,
    ) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/shortcut_cheatsheet.rs",
                "impl ShortcutCheatsheet {\n"
                "pub fn new(label: impl Into<String>) -> Self { todo!() }\n"
                "pub fn group(mut self) -> Self { self }\n"
                "}\n"
                "impl ShortcutCheatsheetGroup {\n"
                "pub fn new(title: impl Into<String>) -> Self { todo!() }\n"
                "pub fn item(mut self) -> Self { self }\n"
                "}\n"
                "impl ShortcutCheatsheetItem {\n"
                "pub fn new(id: impl Into<String>, label: impl Into<String>, combo: KeyCombo) -> Self { todo!() }\n"
                "}\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "shortcut-cheatsheet: public option `pub fn new(label: impl Into<String>)` "
                "missing Storybook Inspector option `shortcut_cheatsheet.label`",
                failures,
            )
            self.assertIn(
                "shortcut-cheatsheet: public option `pub fn group` "
                "missing Storybook Inspector option `shortcut_cheatsheet.groups`",
                failures,
            )
            self.assertIn(
                "shortcut-cheatsheet: public option `pub fn new(title: impl Into<String>)` "
                "missing Storybook Inspector option `shortcut_cheatsheet.group_title`",
                failures,
            )
            self.assertIn(
                "shortcut-cheatsheet: public option `pub fn item` "
                "missing Storybook Inspector option `shortcut_cheatsheet.items`",
                failures,
            )
            self.assertIn(
                "shortcut-cheatsheet: public option `pub fn new(id: impl Into<String>, label: impl Into<String>, combo: KeyCombo)` "
                "missing Storybook Inspector option `shortcut_cheatsheet.item_combo`",
                failures,
            )
