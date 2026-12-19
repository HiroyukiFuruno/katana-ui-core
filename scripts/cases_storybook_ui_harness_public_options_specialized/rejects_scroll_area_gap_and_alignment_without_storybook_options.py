from cases_storybook_ui_harness.context import StorybookUiHarness
from cases_storybook_ui_harness.text import write_text
from cases_storybook_ui_harness_public_options.temporary_storybook_repo import (
    TemporaryStorybookRepo,
    add_option_page,
)


class RejectsScrollAreaGapAndAlignmentWithoutStorybookOptionsMethods:
    def test_rejects_scroll_area_gap_and_alignment_without_storybook_options(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/layout/scroll_area.rs",
                "impl ScrollArea { pub fn gap(mut self) -> Self { self }\n"
                "pub fn align(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "scroll-area: public option `pub fn gap` "
                "missing Storybook Inspector option `gap`",
                failures,
            )
            self.assertIn(
                "scroll-area: public option `pub fn align` "
                "missing Storybook Inspector option `alignment`",
                failures,
            )

    def test_rejects_split_pane_overflow_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/layout/split_pane.rs",
                "impl SplitPane { pub fn overflow(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "split-pane: public option `pub fn overflow` "
                "missing Storybook Inspector option `overflow`",
                failures,
            )

    def test_rejects_text_wrap_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/options.rs",
                "impl Text { pub fn wrap(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "text: public option `pub fn wrap` "
                "missing Storybook Inspector option `text.wrap`",
                failures,
            )

    def test_rejects_primitive_theme_slot_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/mod.rs",
                "impl Divider { pub fn theme_slot(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "divider: public option `pub fn theme_slot` "
                "missing Storybook Inspector option `theme.slot`",
                failures,
            )

    def test_rejects_combo_box_validation_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/selection/choice.rs",
                "impl ComboBox { pub fn invalid(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "combo-box: public option `pub fn invalid` "
                "missing Storybook Inspector option `validation`",
                failures,
            )

    def test_rejects_combo_box_choice_options_without_storybook_options(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/selection/choice.rs",
                "impl ComboBox {\n"
                "pub fn disabled(mut self) -> Self { self }\n"
                "pub fn open(mut self) -> Self { self }\n"
                "pub fn long_list(mut self) -> Self { self }\n"
                "pub fn select_action(mut self) -> Self { self }\n"
                "}\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "combo-box: public option `pub fn disabled` "
                "missing Storybook Inspector option `disabled`",
                failures,
            )
            self.assertIn(
                "combo-box: public option `pub fn open` "
                "missing Storybook Inspector option `interaction.open`",
                failures,
            )
            self.assertIn(
                "combo-box: public option `pub fn long_list` "
                "missing Storybook Inspector option `combo.long_list`",
                failures,
            )
            self.assertIn(
                "combo-box: public option `pub fn select_action` "
                "missing Storybook Inspector option `combo.select_action`",
                failures,
            )

    def test_rejects_tree_view_line_display_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/structured/options.rs",
                "impl TreeView { pub fn line_display(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "tree-view: public option `pub fn line_display` "
                "missing Storybook Inspector option `line`",
                failures,
            )
