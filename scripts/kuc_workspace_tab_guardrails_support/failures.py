class FailuresMethods:
    def failures(self) -> list[str]:
        core_targets = (
            self.base / "ordering.rs",
            self.base / "bulk_close.rs",
            self.base / "actions.rs",
            self.base / "tests/state_action_contract.rs",
            self.base / "tests/api_contract.rs",
        )
        storybook_context = (
            self.root
            / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_context_close.rs"
        )
        storybook_context_id_targets = (
            self.root
            / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_context_menu_types.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/dedicated_tabs_context_menu.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tabs_context_tests.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tabs_context_group_tests.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/visual_interaction_closeable_tab_strip_context_tests.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/visual_interaction_closeable_tab_strip_context_no_group_tests.rs",
        )
        storybook_tabs = (
            self.root / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs.rs"
        )
        group_move_targets = (
            self.base / "actions.rs",
            self.base / "bar.rs",
            self.base / "apply_action.rs",
            self.base / "context_commands.rs",
            self.base / "events.rs",
            self.base / "group_mutations.rs",
            self.base / "tests/state_action_contract.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_group_context.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tabs_group_move_tests.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tabs_context_group_tests.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/visual_interaction_closeable_tab_strip_group_context_tests.rs",
        )
        storybook_drag_targets = (
            self.root
            / "crates/katana-ui-core-storybook/src/visual/window_interaction/tabs_drag.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/window_interaction.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_drag.rs",
        )
        storybook_keyboard_targets = (
            self.base / "keyboard.rs",
            self.base / "tests/keyboard_contract.rs",
            self.root / "crates/katana-ui-core-storybook/src/visual/window_keyboard.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/window_interaction/tabs_keyboard.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_keyboard.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_bridge.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tabs_keyboard_tests.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/visual_interaction_closeable_tab_strip_keyboard_tests.rs",
        )
        storybook_order_targets = (
            self.base / "scroll.rs",
            self.base / "tests/overflow_contract.rs",
            self.root / "crates/katana-ui-core-storybook/src/visual/dedicated_tabs.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/dedicated_closeable_tab_strip.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/dedicated_tabs_scroll.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tabs_order_tests.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tabs_scroll_tests.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/visual_interaction_closeable_tab_strip_scroll_tests.rs",
        )
        storybook_option_targets = (
            self.root
            / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tabs_options_tests.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tabs_state_tests.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_bridge.rs",
        )

        failures: list[str] = []
        if any(path.exists() for path in core_targets):
            failures.extend(self.ordering_failures(core_targets[0]))
            failures.extend(self.bulk_close_failures(core_targets[1]))
            failures.extend(self.drop_rule_failures(core_targets[2]))
            failures.extend(self.state_action_test_failures(core_targets[3]))
            failures.extend(self.api_contract_test_failures(core_targets[4]))
        failures.extend(self.storybook_context_order_failures(storybook_context))
        context_bridge_trigger_paths = (
            storybook_context_id_targets[0],
            storybook_context_id_targets[1],
            storybook_context_id_targets[2],
            storybook_context_id_targets[4],
            storybook_context_id_targets[5],
        )
        if any(path.exists() for path in context_bridge_trigger_paths):
            failures.extend(
                self.storybook_context_item_id_bridge_failures(storybook_context_id_targets)
            )
        failures.extend(self.storybook_move_order_failures(storybook_tabs))
        if any(path.exists() for path in group_move_targets[:-2]):
            failures.extend(self.group_move_failures(group_move_targets))
        if any(path.exists() for path in storybook_drag_targets):
            failures.extend(self.storybook_drag_order_failures(storybook_drag_targets))
        keyboard_trigger_paths = (
            storybook_keyboard_targets[0],
            storybook_keyboard_targets[1],
            storybook_keyboard_targets[2],
            storybook_keyboard_targets[3],
            storybook_keyboard_targets[4],
            storybook_keyboard_targets[6],
            storybook_keyboard_targets[7],
        )
        if any(path.exists() for path in keyboard_trigger_paths):
            failures.extend(self.storybook_keyboard_failures(storybook_keyboard_targets))
        if any(path.exists() for path in storybook_order_targets):
            failures.extend(self.storybook_order_contract_failures(storybook_order_targets))
        if any(path.exists() for path in storybook_option_targets[:2]):
            failures.extend(self.storybook_option_regression_failures(storybook_option_targets))
        return failures
