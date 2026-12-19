from cases_storybook_ui_harness.minimal_repo import write_minimal_repo
from cases_storybook_ui_harness.context import StorybookUiHarness
from cases_storybook_ui_harness.text import write_text
from .temporary_storybook_repo import TemporaryStorybookRepo, add_option_page


class AcceptsToolbarPublicOptionWhenStorybookInspectorOptionExistsMethods:
    def test_accepts_toolbar_public_option_when_storybook_inspector_option_exists(self) -> None:
        with self.temporary_repo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/toolbar/options.rs",
                "impl ToolbarOptions { pub fn display_mode(mut self) -> Self { self } }\n",
            )
            add_option_page(
                root,
                "toolbar",
                "TOOLBAR_OPTIONS",
                'StorybookUiOptionContract::new("toolbar.display_mode", "IconLeading", "IconOnly"),',
            )

            failures = StorybookUiHarness(root).failures()

            self.assertNotIn(
                "toolbar: public option `pub fn display_mode` "
                "missing Storybook Inspector option `toolbar.display_mode`",
                failures,
            )

    def test_rejects_window_control_public_field_without_storybook_option(self) -> None:
        with self.temporary_repo() as root:
            write_text(
                root
                / "crates/katana-ui-core/src/molecule/selection/window_control_button_group/options.rs",
                "pub struct WindowControlButtonGroupOptions { pub controls: Vec<String> }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "window-control-button-group: public option `pub controls:` "
                "missing Storybook Inspector option `window_control.controls`",
                failures,
            )

    def test_accepts_multiline_window_control_storybook_option(self) -> None:
        with self.temporary_repo() as root:
            write_text(
                root
                / "crates/katana-ui-core/src/molecule/selection/window_control_button_group/options.rs",
                "pub struct WindowControlButtonGroupOptions { pub controls: Vec<String> }\n",
            )
            add_option_page(
                root,
                "window-control-button-group",
                "WINDOW_CONTROL_OPTIONS",
                "StorybookUiOptionContract::new(\n"
                '    "window_control.controls",\n'
                '    "Close+Minimize+Maximize",\n'
                '    "Close",\n'
                "),",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertNotIn(
                "window-control-button-group: public option `pub controls:` "
                "missing Storybook Inspector option `window_control.controls`",
                failures,
            )

    def test_rejects_context_menu_public_option_without_storybook_option(self) -> None:
        with self.temporary_repo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/selection/context_menu/options.rs",
                "impl ContextMenu { pub fn placement_used(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "context-menu: public option `pub fn placement_used` "
                "missing Storybook Inspector option `context_menu.placement_used`",
                failures,
            )

    def test_rejects_accordion_public_option_without_storybook_option(self) -> None:
        with self.temporary_repo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/disclosure/model.rs",
                "impl Accordion { pub fn trigger_area(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "accordion: public option `pub fn trigger_area` "
                "missing Storybook Inspector option `accordion.trigger_area`",
                failures,
            )

    def test_rejects_shortcut_cheatsheet_public_option_without_storybook_option(self) -> None:
        with self.temporary_repo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/shortcut_cheatsheet.rs",
                "impl ShortcutCheatsheet { pub fn group_layout(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "shortcut-cheatsheet: public option `pub fn group_layout` "
                "missing Storybook Inspector option `shortcut_cheatsheet.group_layout`",
                failures,
            )

    def test_accepts_context_menu_public_option_when_storybook_option_exists(self) -> None:
        with self.temporary_repo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/selection/context_menu/options.rs",
                "impl ContextMenu { pub fn placement_used(mut self) -> Self { self } }\n",
            )
            add_option_page(
                root,
                "context-menu",
                "CONTEXT_MENU_OPTIONS",
                'StorybookUiOptionContract::new("context_menu.placement_used", "BelowStart", "AboveEnd"),',
            )

            failures = StorybookUiHarness(root).failures()

            self.assertNotIn(
                "context-menu: public option `pub fn placement_used` "
                "missing Storybook Inspector option `context_menu.placement_used`",
                failures,
            )

    def temporary_repo(self):
        return TemporaryStorybookRepo()
