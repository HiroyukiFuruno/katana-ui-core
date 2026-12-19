from cases_storybook_ui_harness.context import StorybookUiHarness
from cases_storybook_ui_harness.text import write_text
from cases_storybook_ui_harness_public_options.temporary_storybook_repo import (
    TemporaryStorybookRepo,
    add_option_page,
)


class RejectsChipGroupLayoutOptionsWithoutStorybookOptionsMethods:
    def test_rejects_chip_group_layout_options_without_storybook_options(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/chip_group/model.rs",
                "impl ChipGroup {\n"
                "pub fn new(label: impl Into<String>) -> Self { todo!() }\n"
                "pub fn chip(mut self) -> Self { self }\n"
                "pub const fn gap(mut self, value: u16) -> Self { self }\n"
                "pub const fn available_width(mut self, value: u16) -> Self { self }\n"
                "pub const fn overflow_trigger_width(mut self, value: u16) -> Self { self }\n"
                "}\n",
            )

            failures = StorybookUiHarness(root).failures()

            for public_option, inspector_option in [
                ("pub fn new", "chip_group.label"),
                ("pub fn chip", "chip_group.chip_count"),
                ("pub const fn gap", "chip_group.gap"),
                ("pub const fn available_width", "chip_group.available_width"),
                (
                    "pub const fn overflow_trigger_width",
                    "chip_group.overflow_trigger_width",
                ),
            ]:
                self.assertIn(
                    f"chip-group: public option `{public_option}` "
                    f"missing Storybook Inspector option `{inspector_option}`",
                    failures,
                )

    def test_rejects_notification_toast_action_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/disclosure/model.rs",
                "impl NotificationToast { pub fn child(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "notification-toast: public option `pub fn child` "
                "missing Storybook Inspector option `action`",
                failures,
            )

    def test_rejects_drag_drop_indicator_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/interaction/drag_and_drop/drop_target.rs",
                "impl DropAcceptance { pub fn indicator_kind(&self) -> Option<()> { None } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "drag-and-drop: public option `pub fn indicator_kind` "
                "missing Storybook Inspector option `drag.drop_indicator`",
                failures,
            )

    def test_rejects_code_diff_language_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/diff/model.rs",
                "impl CodeDiff { pub fn language(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "code-diff: public option `pub fn language` "
                "missing Storybook Inspector option `code_diff.language`",
                failures,
            )

    def test_rejects_text_area_leading_icon_slot_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/text_area/builders.rs",
                "impl TextArea { pub fn leading_icon_slot(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "text-area: public option `pub fn leading_icon_slot` "
                "missing Storybook Inspector option `text_area.leading_slot.icon`",
                failures,
            )

    def test_rejects_text_input_background_token_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/typed.rs",
                "impl Input { pub fn input_background_token(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "text-input: public option `pub fn input_background_token` "
                "missing Storybook Inspector option `theme.input_bg`",
                failures,
            )

    def test_rejects_theme_token_public_field_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/theme/mod.rs",
                "pub struct ThemeSnapshot { pub id: ThemeId }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "theme-tokens: public option `pub id:` "
                "missing Storybook Inspector option `theme.id`",
                failures,
            )
