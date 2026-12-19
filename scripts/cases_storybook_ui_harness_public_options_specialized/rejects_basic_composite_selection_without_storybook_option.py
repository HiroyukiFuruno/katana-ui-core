from cases_storybook_ui_harness.context import StorybookUiHarness
from cases_storybook_ui_harness.text import write_text
from cases_storybook_ui_harness_public_options.temporary_storybook_repo import (
    TemporaryStorybookRepo,
    add_option_page,
)


class RejectsBasicCompositeSelectionWithoutStorybookOptionMethods:
    def test_rejects_basic_composite_selection_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/basic.rs",
                "impl Menu { pub fn selected_index(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "menu: public option `pub fn selected_index` "
                "missing Storybook Inspector option `interaction.selected_index`",
                failures,
            )

    def test_rejects_list_empty_selection_and_theme_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/basic_list.rs",
                "impl List {\n"
                "pub fn selected_index(mut self) -> Self { self }\n"
                "pub fn empty_state(mut self) -> Self { self }\n"
                "pub fn row_theme_slot(mut self) -> Self { self }\n"
                "}\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "list: public option `pub fn selected_index` "
                "missing Storybook Inspector option `list.selection`",
                failures,
            )
            self.assertIn(
                "list: public option `pub fn empty_state` "
                "missing Storybook Inspector option `list.empty_state`",
                failures,
            )
            self.assertIn(
                "list: public option `pub fn row_theme_slot` "
                "missing Storybook Inspector option `list.theme_row`",
                failures,
            )

    def test_rejects_card_content_options_without_storybook_options(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/card.rs",
                "impl Card {\n"
                "pub fn new(label: impl Into<String>) -> Self { todo!() }\n"
                "pub fn header(mut self) -> Self { self }\n"
                "pub fn footer(mut self) -> Self { self }\n"
                "pub fn padding(mut self) -> Self { self }\n"
                "}\n",
            )

            failures = StorybookUiHarness(root).failures()

            for public_option, inspector_option in [
                ("pub fn new", "card.label"),
                ("pub fn header", "card.header"),
                ("pub fn footer", "card.footer"),
                ("pub fn padding", "card.padding"),
            ]:
                self.assertIn(
                    f"card: public option `{public_option}` "
                    f"missing Storybook Inspector option `{inspector_option}`",
                    failures,
                )

    def test_rejects_panel_active_panel_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/panel/mod.rs",
                "impl Panel { pub fn active_panel(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "panel: public option `pub fn active_panel` "
                "missing Storybook Inspector option `active_panel`",
                failures,
            )

    def test_rejects_badge_leading_icon_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/typed.rs",
                "impl Badge { pub fn leading_icon(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "badge: public option `pub fn leading_icon` "
                "missing Storybook Inspector option `badge.leading_icon`",
                failures,
            )

    def test_rejects_badge_passive_policy_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/action_policy.rs",
                "impl AtomActionPolicy { fn is_passive_status_action() -> bool { true } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "badge: public option `fn is_passive_status_action` "
                "missing Storybook Inspector option `badge.passive`",
                failures,
            )

    def test_rejects_banner_density_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/disclosure/banner.rs",
                "impl Banner { pub fn density(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "banner: public option `pub fn density` "
                "missing Storybook Inspector option `density`",
                failures,
            )
