from cases_storybook_ui_harness.context import StorybookUiHarness
from cases_storybook_ui_harness.text import write_text
from cases_storybook_ui_harness_public_options.temporary_storybook_repo import (
    TemporaryStorybookRepo,
    add_option_page,
)


class RejectsCloseableTabActiveOptionWithoutStorybookOptionMethods:
    def test_rejects_closeable_tab_active_option_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar/bar.rs",
                "impl WorkspaceTabBar { pub fn active_tab_id(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "closeable-tab-strip: public option `pub fn active_tab_id` "
                "missing Storybook Inspector option `active_tab_id`",
                failures,
            )

    def test_rejects_color_picker_public_option_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/color/picker.rs",
                "impl ColorPicker {\n"
                "pub fn panel_scale_percent(mut self) -> Self { self }\n"
                "pub fn trigger_size(mut self) -> Self { self }\n"
                "pub fn readonly(mut self) -> Self { self }\n"
                "}\n",
            )

            failures = StorybookUiHarness(root).failures()

            for public_option, inspector_option in [
                ("pub fn panel_scale_percent", "color_picker.panel_scale_percent"),
                ("pub fn trigger_size", "color_picker.trigger_size"),
                ("pub fn readonly", "color_picker.readonly"),
            ]:
                self.assertIn(
                    f"color-picker-rgba: public option `{public_option}` "
                    f"missing Storybook Inspector option `{inspector_option}`",
                    failures,
                )

    def test_accepts_color_picker_public_option_when_storybook_option_exists(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/color/picker.rs",
                "impl ColorPicker { pub fn panel_scale_percent(mut self) -> Self { self } }\n",
            )
            add_option_page(
                root,
                "color-picker-rgba",
                "COLOR_PICKER_OPTIONS",
                'StorybookUiOptionContract::new("color_picker.panel_scale_percent", "75", "100"),',
            )

            failures = StorybookUiHarness(root).failures()

            self.assertNotIn(
                "color-picker-rgba: public option `pub fn panel_scale_percent` "
                "missing Storybook Inspector option `color_picker.panel_scale_percent`",
                failures,
            )

    def test_rejects_hover_card_public_option_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/disclosure/hover_card.rs",
                "impl HoverCard { pub fn close_delay_ms(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "hover-card: public option `pub fn close_delay_ms` "
                "missing Storybook Inspector option `hover_card.close_delay_ms`",
                failures,
            )

    def test_rejects_motion_public_field_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/interaction/motion_tokens.rs",
                "pub struct MotionSpec { pub policy: ReducedMotionPolicy }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "motion: public option `pub policy:` "
                "missing Storybook Inspector option `motion.reduced_policy`",
                failures,
            )

    def test_rejects_loading_speed_option_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/typed.rs",
                "impl LoadingDots { pub fn speed_ms(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "loading-dots: public option `pub fn speed_ms` "
                "missing Storybook Inspector option `loading.speed_ms`",
                failures,
            )

    def test_rejects_layout_axis_and_overflow_without_storybook_options(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/layout/containers.rs",
                "impl Row { pub fn axis(mut self) -> Self { self }\n"
                "pub fn overflow(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "row: public option `pub fn axis` "
                "missing Storybook Inspector option `axis`",
                failures,
            )
            self.assertIn(
                "row: public option `pub fn overflow` "
                "missing Storybook Inspector option `overflow`",
                failures,
            )
