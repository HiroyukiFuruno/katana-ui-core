from pathlib import Path


class NavigationChecks:
    def storybook_tabs_layout_order_failures(self, storybook_src: Path) -> list[str]:
        layout = storybook_src / "visual/dedicated_tabs_layout.rs"
        core_bar = (
            self.root
            / "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar/bar.rs"
        )
        if not layout.exists() and not core_bar.exists():
            return []

        failures: list[str] = []
        order_contract_active = False
        if layout.exists():
            source = self.read(layout)
            group_index = source.find("push_grouped_tabs(&mut items")
            pinned_index = source.find("push_pinned_tabs(&mut items")
            order_contract_active = group_index >= 0 or pinned_index >= 0
            if order_contract_active and (
                group_index < 0 or pinned_index < 0 or pinned_index > group_index
            ):
                failures.append(
                    f"{self.relative(layout)}: Storybook tabs must render pinned tabs before group blocks"
                )

        if core_bar.exists():
            bar_modules = core_bar.parent / "bar"
            source = "\n".join(
                self.read(path)
                for path in (core_bar, *self.rust_files(bar_modules))
                if path.exists()
            )
            group_index = source.find("for group in &options.groups")
            if group_index < 0:
                group_index = source.find("for group in root_groups(&options.groups)")
            pinned_index = source.find("for tab in options.tabs.iter().filter(|tab| tab.pinned)")
            order_contract_active = order_contract_active or group_index >= 0 or pinned_index >= 0
            if group_index < 0 or pinned_index < 0 or pinned_index > group_index:
                failures.append(
                    f"{self.relative(core_bar)}: CloseableTabStrip render tree must expose pinned tabs before group blocks"
                )

        if not order_contract_active:
            return failures

        storybook_tests = (
            storybook_src / "visual/visual_interaction_tabs_tests.rs",
            storybook_src / "visual/visual_interaction_tabs_parity_tests.rs",
        )
        if any(path.exists() for path in storybook_tests) and not any(
            "tabs_pinned_tabs_render_before_group_block" in self.read(path)
            for path in storybook_tests
            if path.exists()
        ):
            failures.append(
                "crates/katana-ui-core-storybook/src/visual: Storybook tabs pinned-before-group interaction test is missing"
            )

        core_tests = self.root / "crates/katana-ui-core/tests/closeable_tab_strip_rendering_contract.rs"
        if core_tests.exists() and (
            "closeable_tab_strip_renders_pinned_tabs_before_group_blocks"
            not in self.read(core_tests)
        ):
            failures.append(
                f"{self.relative(core_tests)}: CloseableTabStrip pinned-before-group render contract test is missing"
            )
        return failures

    def storybook_input_core_bridge_failures(self, storybook_src: Path) -> list[str]:
        failures: list[str] = []
        text_input = storybook_src / "visual/screen_state_text_input.rs"
        if text_input.exists():
            source = self.read(text_input)
            required_tokens = (
                "Input::new",
                "UiAction::input_value",
                "ComponentAction",
                "apply_core_text_input_value",
            )
            failures.extend(
                f"{self.relative(text_input)}: Storybook text-input core bridge missing token `{token}`"
                for token in required_tokens
                if token not in source
            )
        text_area = storybook_src / "visual/screen_state_text_area_core.rs"
        text_area_state = storybook_src / "visual/screen_state_text_area.rs"
        if text_area_state.exists() and not text_area.exists():
            failures.append(
                "crates/katana-ui-core-storybook/src/visual/screen_state_text_area_core.rs: Storybook text-area must route through core TextAreaAction"
            )
        if text_area.exists():
            source = self.read(text_area)
            required_tokens = (
                "TextArea::new",
                "TextAreaAction",
                "TextAreaActionOutcome",
                "apply_text_area_action",
            )
            failures.extend(
                f"{self.relative(text_area)}: Storybook text-area core bridge missing token `{token}`"
                for token in required_tokens
                if token not in source
            )
        return failures

    def storybook_search_core_bridge_failures(self, storybook_src: Path) -> list[str]:
        search_box = storybook_src / "visual/search_box_screen_state.rs"
        if not search_box.exists():
            return []
        source = self.read(search_box)
        required_tokens = (
            "SearchBox::new",
            "UiAction::input_value",
            "UiAction::search_submitted",
            "UiAction::clear_value",
            "ComponentAction",
        )
        return [
            f"{self.relative(search_box)}: Storybook search-box core bridge missing token `{token}`"
            for token in required_tokens
            if token not in source
        ]

    def storybook_selection_core_bridge_failures(
        self, storybook_src: Path
    ) -> list[str]:
        selection_state = storybook_src / "visual/selection_screen_state.rs"
        selection_core = storybook_src / "visual/selection_screen_state_core.rs"
        if not selection_state.exists():
            return []
        if not selection_core.exists():
            return [
                "crates/katana-ui-core-storybook/src/visual/selection_screen_state_core.rs: Storybook selection controls must route through core select actions"
            ]
        source = self.read(selection_core)
        required_tokens = (
            "SelectBox::new",
            "ComboBox::new",
            "SelectionList::new",
            "UiAction::select_box_selected",
            "UiAction::set_selected_index",
            "ComponentAction",
        )
        return [
            f"{self.relative(selection_core)}: Storybook selection core bridge missing token `{token}`"
            for token in required_tokens
            if token not in source
        ]
