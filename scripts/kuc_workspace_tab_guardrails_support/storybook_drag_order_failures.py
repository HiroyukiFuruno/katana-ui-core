from pathlib import Path


class StorybookDragOrderFailuresMethods:
    def storybook_drag_order_failures(self, paths: tuple[Path, Path, Path]) -> list[str]:
        drag_path, interaction_path, state_path = paths
        failures: list[str] = []
        failures.extend(
            self.missing_token_failures(
                drag_path,
                (
                    "dedicated_tabs::tab_hit_at",
                    "drop_visual_index",
                    "register_tabs_drag_start",
                    "register_tabs_drag_move",
                    "register_tabs_drag_end",
                ),
                "Storybook tab drag must use hit-tested visual order and core drag actions",
            )
        )
        failures.extend(
            self.missing_token_failures_in_sources(
                (
                    interaction_path,
                    interaction_path.with_name("window_interaction_1.rs"),
                    interaction_path.with_name("window_interaction_2.rs"),
                ),
                (
                    "tabs_drag::start_at",
                    "tabs_drag::apply_drag_at",
                    "tabs_drag::release",
                ),
                "Storybook window interaction must route tab drag lifecycle",
            )
        )
        failures.extend(
            self.missing_token_failures(
                state_path,
                (
                    "CloseableTabStripAction::StartDrag",
                    "CloseableTabStripAction::MoveTab",
                    "apply_core_tab_drag_end",
                ),
                "Storybook tab drag state must bridge to core tab actions",
            )
        )
        return failures

    def storybook_keyboard_failures(self, paths: tuple[Path, ...]) -> list[str]:
        core, core_tests, window_keyboard, route, state, bridge, tests, closeable_tests = paths
        failures: list[str] = []
        failures.extend(
            self.missing_token_failures(
                core,
                (
                    "WorkspaceTabKeyboardInput::NextTab",
                    "WorkspaceTabKeyboardInput::PreviousTab",
                    "WorkspaceTabKeyboardInput::SelectLastVisible",
                ),
                "core workspace tab keyboard contract must expose relative and last-visible inputs",
            )
        )
        failures.extend(
            self.missing_token_failures(
                core_tests,
                (
                    "keyboard_ctrl_tab_cycles_visible_tabs",
                    "keyboard_shift_ctrl_tab_cycles_backwards",
                    "keyboard_digit_zero_selects_last_visible_tab",
                ),
                "core workspace tab keyboard tests must cover relative and last-visible selection",
            )
        )
        failures.extend(
            self.missing_token_failures(
                window_keyboard,
                (
                    "tabs_keyboard_shortcut",
                    "apply_tabs_keyboard_shortcut",
                    "command_or_control",
                    "Key::LeftSuper",
                ),
                "Storybook tabs keyboard route must map window shortcuts",
            )
        )
        failures.extend(
            self.missing_token_failures(
                route,
                (
                    "is_tab_story_page",
                    "page == \"closeable-tab-strip\"",
                    "CloseableTabKeyboardInput::from_shortcut",
                    "register_tabs_keyboard_input",
                    "tabs_drag_target.take()",
                    "register_tabs_drag_end(&target.tab_id, false)",
                ),
                "Storybook tabs keyboard route must bridge shortcuts to real tab state",
            )
        )
        failures.extend(
            self.missing_token_failures(
                state,
                (
                    "apply_core_tab_keyboard_input",
                    "CloseableTabKeyboardInput::CloseActiveTab",
                    "tab_keyboard_select_visible",
                    "tab_keyboard_close",
                ),
                "Storybook tabs keyboard state must use core tab keyboard input",
            )
        )
        failures.extend(
            self.missing_token_failures(
                bridge,
                ("register_tabs_keyboard_input", "apply_keyboard_input(input)"),
                "Storybook screen state must expose tabs keyboard input registration",
            )
        )
        failures.extend(
            self.missing_token_failures(
                tests,
                (
                    "tabs_keyboard_shortcuts_route_through_storybook_window_interaction",
                    "CloseableTabKeyboardShortcut",
                    "CloseableTabKey::Digit(2)",
                    "closeable_tab_close_requested",
                    "CloseableTabKey::Escape",
                ),
                "Storybook tests must cover tabs keyboard shortcut routing",
            )
        )
        failures.extend(
            self.missing_token_failures(
                closeable_tests,
                (
                    "closeable_tab_strip_keyboard_shortcuts_route_through_storybook_window_interaction",
                    "CloseableTabKeyboardShortcut",
                    "CloseableTabKey::Digit(2)",
                    "CloseableTabKey::Tab",
                    "closeable_tab_close_requested",
                ),
                "Storybook tests must cover closeable-tab-strip keyboard shortcut routing",
            )
        )
        return failures
