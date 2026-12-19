

class TextCommandChecks:
    def text_command_surface_adapter_boundary_failures(self) -> list[str]:
        adapter = self.root / "crates/katana-ui-core/src/egui/text_command_surface.rs"
        adapter_artifact = self.root / "crates/katana-ui-core/src/egui/text_command_surface/artifact.rs"
        adapter_composition = self.root / "crates/katana-ui-core/src/egui/text_command_surface/composition.rs"
        adapter_model = self.root / "crates/katana-ui-core/src/egui/text_command_surface/model.rs"
        adapter_synchronization = self.root / "crates/katana-ui-core/src/egui/text_command_surface/synchronization.rs"
        adapter_types = self.root / "crates/katana-ui-core/src/egui/text_command_surface/types.rs"
        floating_adapter = self.root / "crates/katana-ui-core/src/egui/command_chrome_floating.rs"
        floating_interaction = self.root / "crates/katana-ui-core/src/egui/command_chrome_floating_interaction.rs"
        dropdown_adapter = self.root / "crates/katana-ui-core/src/egui/command_chrome_dropdown.rs"
        storybook = self.root / "crates/katana-ui-core-storybook/src/visual/text_command_surface_integration_tests.rs"
        storybook_facts = self.root / "crates/katana-ui-core-storybook/src/visual/text_command_surface_integration_tests/facts.rs"
        storybook_harness = self.root / "crates/katana-ui-core-storybook/src/visual/text_command_surface_integration_tests/harness.rs"
        storybook_assertions = self.root / "crates/katana-ui-core-storybook/src/visual/text_command_surface_integration_tests/assertions.rs"
        storybook_scenario = self.root / "crates/katana-ui-core-storybook/src/visual/text_command_surface_integration_tests/scenario.rs"
        if not adapter.exists() and not storybook.exists():
            return []
        failures: list[str] = []
        for path in (
            adapter,
            adapter_artifact,
            adapter_composition,
            adapter_model,
            adapter_synchronization,
            adapter_types,
            storybook,
            storybook_facts,
            storybook_harness,
            storybook_assertions,
            storybook_scenario,
        ):
            if not path.exists():
                failures.append(f"{self.relative(path)}: text-command surface path is incomplete")
        if not adapter.exists() or not storybook.exists():
            return failures
        adapter_modules = self.root / "crates/katana-ui-core/src/egui/text_command_surface"
        adapter_module_paths = (
            path
            for path in self.rust_files(adapter_modules)
            if not path.stem.endswith("_tests") and "tests" not in path.parts
        )
        adapter_source = "\n".join(
            self.production_source(self.read(path))
            for path in (adapter, *adapter_module_paths)
            if path.exists()
        )
        adapter_production_source = "\n".join(
            self.read(path).split("\n#[cfg(test)]\n", maxsplit=1)[0]
            for path in (adapter, *adapter_module_paths)
            if path.exists()
        )
        failures.extend(self.adapter_contract_failures(adapter, adapter_source, adapter_production_source))
        floating_source = "\n".join(
            self.read(path) for path in (floating_adapter, floating_interaction) if path.exists()
        )
        dropdown_source = self.read(dropdown_adapter) if dropdown_adapter.exists() else ""
        required_dropdown_precedence = (
            "outside_dismiss_events",
            "floating_interaction_contains",
            "!item.disabled && contains_ui_rect(item.bounds, point)",
        )
        failures.extend(
            f"{self.relative(floating_adapter)}: floating dropdown must resolve enabled item bounds before outside dismissal `{token}`"
            for token in required_dropdown_precedence
            if token not in floating_source
        )
        if "!item.disabled && contains(item.bounds, *pos)" not in dropdown_source:
            failures.append(
                f"{self.relative(dropdown_adapter)}: dropdown item hit resolution must precede outside dismissal"
            )
        storybook_source = "\n".join(
            self.read(path)
            for path in (
                storybook,
                storybook_facts,
                storybook_harness,
                storybook_assertions,
                storybook_scenario,
            )
        )
        required_storybook_tokens = (
            "EguiTextCommandSurfaceAdapter",
            "egui::RawInput",
            "actual_egui_text_command_surface_keeps_all_children_inside_root_repeatably",
            "⭐️",
            "assert_artifact_output_contract",
            "expected_artifact_order",
            "assert_inside",
        )
        failures.extend(
            f"{self.relative(storybook)}: text-command Storybook evidence missing `{token}`"
            for token in required_storybook_tokens
            if token not in storybook_source
        )
        forbidden_storybook_tokens = (
            "EguiTextSurfaceAdapter",
            "EguiCommandChromeAdapter",
            "new_child(",
            "available_height",
            "allocate_ui_with_layout",
            "FloatingCommandToolbarLayout",
            "previous TextSurface frame",
            "FloatingCommandToolbarPresentation",
            "text_mut()",
            "floating_dropdown_hit_test(",
            "retry_floating_dropdown_pointer(",
        )
        failures.extend(
            f"{self.relative(storybook)}: consumer layout bypass `{token}` is forbidden"
            for token in forbidden_storybook_tokens
            if token in storybook_source
        )
        return failures
