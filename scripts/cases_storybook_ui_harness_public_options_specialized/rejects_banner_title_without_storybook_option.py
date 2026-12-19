from cases_storybook_ui_harness.context import StorybookUiHarness
from cases_storybook_ui_harness.text import write_text
from cases_storybook_ui_harness_public_options.temporary_storybook_repo import (
    TemporaryStorybookRepo,
    add_option_page,
)


class RejectsBannerTitleWithoutStorybookOptionMethods:
    def test_rejects_banner_title_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/disclosure/banner.rs",
                "impl Banner { pub fn title(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "banner: public option `pub fn title` "
                "missing Storybook Inspector option `banner.title`",
                failures,
            )

    def test_rejects_button_label_constructor_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/mod.rs",
                "impl Button { pub fn new(label: impl Into<String>) -> Self { todo!() } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "button: public option `pub fn new` "
                "missing Storybook Inspector option `label`",
                failures,
            )

    def test_rejects_button_border_common_option_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/render_model/common.rs",
                "impl UiCommonProps { pub fn border(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "button: public option `pub fn border` "
                "missing Storybook Inspector option `border`",
                failures,
            )

    def test_rejects_selection_focus_action_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/interaction/action_builders.rs",
                "impl UiAction { pub fn focus(target: UiStateId) -> Self { todo!() } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "checkbox: public option `pub fn focus` "
                "missing Storybook Inspector option `focus`",
                failures,
            )

    def test_rejects_command_palette_provider_group_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root
                / "crates/katana-ui-core/src/molecule/structured/command_launcher_results/row.rs",
                "impl CommandResultRow { pub fn provider_id(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "command-palette: public option `pub fn provider_id` "
                "missing Storybook Inspector option `command_palette.provider_group`",
                failures,
            )

    def test_rejects_settings_control_kind_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/app_primitives/settings/control.rs",
                "impl SettingsControl { pub const fn kind(&self) -> SettingsControlKind { todo!() } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "settings-list: public option `pub const fn kind` "
                "missing Storybook Inspector option `settings_list.control_kind`",
                failures,
            )

    def test_rejects_settings_reset_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/app_primitives/settings/field.rs",
                "impl SettingsField { pub fn reset_to_default(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "settings-list: public option `pub fn reset_to_default` "
                "missing Storybook Inspector option `settings_list.reset`",
                failures,
            )
