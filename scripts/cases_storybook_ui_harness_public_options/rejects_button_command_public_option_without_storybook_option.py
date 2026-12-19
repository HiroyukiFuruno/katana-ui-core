from cases_storybook_ui_harness.minimal_repo import write_minimal_repo
from cases_storybook_ui_harness.context import StorybookUiHarness
from cases_storybook_ui_harness.text import write_text
from .temporary_storybook_repo import add_button_options, add_option_page


class RejectsButtonCommandPublicOptionWithoutStorybookOptionMethods:
    def test_rejects_button_command_public_option_without_storybook_option(self) -> None:
        with self.temporary_repo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/options.rs",
                "impl Button { pub fn command(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "button: public option `pub fn command` "
                "missing Storybook Inspector option `button.command`",
                failures,
            )

    def test_accepts_button_public_options_when_storybook_options_exist(self) -> None:
        with self.temporary_repo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/options.rs",
                "impl Button {\n"
                "    pub fn command(mut self) -> Self { self }\n"
                "    pub fn keyboard_activation(mut self) -> Self { self }\n"
                "    pub fn icon_position(mut self) -> Self { self }\n"
                "    pub fn layout_preset(mut self) -> Self { self }\n"
                "}\n",
            )
            add_button_options(
                root,
                (
                    'StorybookUiOptionContract::new("button.command", "save", "open"),',
                    'StorybookUiOptionContract::new("button.keyboard_activation", "true", "false"),',
                    'StorybookUiOptionContract::new("button.icon_position", "leading", "trailing"),',
                    'StorybookUiOptionContract::new("button.layout_preset", "page", "dense"),',
                ),
            )

            failures = StorybookUiHarness(root).failures()

            self.assertFalse(
                any("button: public option" in failure for failure in failures),
                failures,
            )

    def test_rejects_icon_svg_public_option_without_storybook_option(self) -> None:
        with self.temporary_repo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/typed.rs",
                "impl Icon { pub fn icon_view_box(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "icon: public option `pub fn icon_view_box` "
                "missing Storybook Inspector option `icon.view_box`",
                failures,
            )

    def test_accepts_icon_svg_public_option_when_storybook_option_exists(self) -> None:
        with self.temporary_repo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/typed.rs",
                "impl Icon { pub fn icon_view_box(mut self) -> Self { self } }\n",
            )
            add_option_page(
                root,
                "icon",
                "ICON_OPTIONS",
                'StorybookUiOptionContract::new("icon.view_box", "16", "24"),',
            )

            failures = StorybookUiHarness(root).failures()

            self.assertNotIn(
                "icon: public option `pub fn icon_view_box` "
                "missing Storybook Inspector option `icon.view_box`",
                failures,
            )

    def test_rejects_text_line_metrics_without_storybook_option(self) -> None:
        with self.temporary_repo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/options.rs",
                "impl Text { pub fn line_metrics(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "text: public option `pub fn line_metrics` "
                "missing Storybook Inspector option `text.line_metrics`",
                failures,
            )

    def test_accepts_text_line_metrics_when_storybook_option_exists(self) -> None:
        with self.temporary_repo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/options.rs",
                "impl Text { pub fn line_metrics(mut self) -> Self { self } }\n",
            )
            add_option_page(
                root,
                "text",
                "TEXT_OPTIONS",
                'StorybookUiOptionContract::new("text.line_metrics", "default", "compact"),',
            )

            failures = StorybookUiHarness(root).failures()

            self.assertNotIn(
                "text: public option `pub fn line_metrics` "
                "missing Storybook Inspector option `text.line_metrics`",
                failures,
            )

    def test_rejects_toolbar_public_option_without_storybook_inspector_option(self) -> None:
        with self.temporary_repo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/toolbar/options.rs",
                "impl ToolbarOptions { pub fn display_mode(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "toolbar: public option `pub fn display_mode` "
                "missing Storybook Inspector option `toolbar.display_mode`",
                failures,
            )
