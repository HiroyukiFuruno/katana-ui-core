from pathlib import Path


class StorybookOrderContractFailuresMethods:
    def storybook_order_contract_failures(self, paths: tuple[Path, ...]) -> list[str]:
        core_scroll, core_scroll_tests, dedicated, closeable, scroll, order_tests, scroll_tests, closeable_tests = paths
        failures: list[str] = []
        failures.extend(
            self.missing_token_failures(
                core_scroll,
                ("impl WorkspaceTabScrollPlanner", "pub fn follow_active"),
                "core workspace tab scroll planner must expose active follow",
            )
        )
        failures.extend(
            self.missing_token_failures(
                core_scroll_tests,
                (
                    "scroll_planner_follows_active_tab_when_external_selection_moves_right",
                    "scroll_planner_follows_active_tab_when_external_selection_moves_left",
                    "WorkspaceTabScrollPlanner::follow_active",
                ),
                "core workspace tab scroll tests must cover external active follow",
            )
        )
        failures.extend(
            self.missing_token_failures(
                dedicated,
                ("layout_item_ids_for_test", "format!(\"group:{}\", group.id)"),
                "Storybook tabs layout order must be test-addressable",
            )
        )
        failures.extend(
            self.missing_token_failures(
                closeable,
                ("scroll_x_for_test", "strip_rect_for_test"),
                "Storybook closeable-tab-strip scroll follow must be test-addressable",
            )
        )
        failures.extend(
            self.missing_token_failures(
                scroll,
                ("measured_item_ids_for_test", "measured_items(state)"),
                "Storybook tabs scroll measurements must be test-addressable",
            )
        )
        failures.extend(
            self.missing_token_failures(
                order_tests,
                (
                    "tabs_storybook_layout_order_matches_core_visual_order_for_declared_unknown_pinned_ungrouped",
                    "core_visual_tab_ids()",
                    "dedicated_tabs::tab_ids_for_test",
                ),
                "Storybook tabs render order must match core visual order",
            )
        )
        failures.extend(
            self.missing_token_failures(
                scroll_tests,
                (
                    "tabs_scroll_measured_order_matches_render_layout_order",
                    "layout_item_ids_for_test",
                    "measured_item_ids_for_test",
                    "tabs_active_follow_preset_scrolls_current_tab_into_strip",
                ),
                "Storybook tabs scroll measured order must match render layout order",
            )
        )
        failures.extend(
            self.missing_token_failures(
                closeable_tests,
                (
                    "closeable_tab_strip_active_follow_preset_scrolls_current_tab_into_strip",
                    "dedicated_closeable_tab_strip::scroll_x_for_test",
                    "dedicated_closeable_tab_strip::strip_rect_for_test",
                ),
                "Storybook closeable-tab-strip tests must cover active follow scroll",
            )
        )
        return failures

    def storybook_option_regression_failures(self, paths: tuple[Path, ...]) -> list[str]:
        options, state, bridge = paths
        failures: list[str] = []
        failures.extend(
            self.missing_token_failures(
                options,
                (
                    "tabs_inspector_options_mutate_tab_model_state",
                    "tabs.overflow_width",
                    "overflow_trigger_width",
                    "tabs.group_auto_expand",
                    "collapsed_group_auto_expand_ms",
                ),
                "Storybook tabs Inspector options must mutate semantic tab model state",
            )
        )
        failures.extend(
            self.missing_token_failures(
                state,
                ("tabs_window_interaction_keeps_instance_state_isolated",),
                "Storybook tabs instances must keep local state isolated",
            )
        )
        failures.extend(
            self.missing_token_failures(
                bridge,
                (
                    "option.setting != \"active_tab_id\"",
                    "CloseableTabStripAction::SelectTab",
                    "tabs.active_scroll",
                ),
                "Storybook tabs options must route active tab changes through core actions",
            )
        )
        return failures
