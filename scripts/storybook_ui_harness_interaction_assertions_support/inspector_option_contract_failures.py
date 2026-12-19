from __future__ import annotations
from guardrails.rust_source import read_module
from storybook_ui_harness_sources import StorybookUiHarnessSources


class InspectorOptionContractFailuresMethods:
    def inspector_option_contract_failures(self) -> list[str]:
        source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_inspector_option_contract_tests.rs"
        )
        if not source:
            return ["Inspector option contract test is missing"]
        text_entry_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_inspector_text_entry_preset_tests.rs"
        )
        button_preset_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_inspector_button_preset_tests.rs"
        )
        preset_follow_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_inspector_preset_follow_tests.rs"
        )
        fallback_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_inspector_fallback_status_tests.rs"
        )
        combined_source = (
            f"{source}\n{text_entry_source}\n{button_preset_source}\n"
            f"{preset_follow_source}\n{fallback_source}"
        )
        failures: list[str] = []
        for token in self.required_inspector_option_contract_tokens():
            if token not in combined_source:
                failures.append(
                    f"Inspector option contract test missing token: {token}"
                )
        visual_mod = self.visual_module_graph()
        if "visual_inspector_option_contract_tests" not in visual_mod:
            failures.append("Inspector option contract test is not wired into visual/mod.rs")
        if "visual_inspector_button_preset_tests" not in visual_mod:
            failures.append("Inspector button preset test is not wired into visual/mod.rs")
        if "visual_inspector_preset_follow_tests" not in visual_mod:
            failures.append("Inspector preset follow test is not wired into visual/mod.rs")
        if "visual_inspector_text_entry_preset_tests" not in visual_mod:
            failures.append("Inspector text-entry preset test is not wired into visual/mod.rs")
        if not fallback_source:
            failures.append("Inspector fallback status test is missing")
        elif "visual_inspector_fallback_status_tests" not in visual_mod:
            failures.append("Inspector fallback status test is not wired into visual/mod.rs")
        return failures

    def preset_distinct_contract_failures(self) -> list[str]:
        files = sorted(
            (
                self.root
                / "crates/katana-ui-core-storybook/src/visual"
            ).glob("visual_*_tests.rs")
        )
        sources = [(path.name, read_module(path)) for path in files]
        if not sources:
            return ["Storybook visual preset distinct tests are missing"]
        failures: list[str] = []
        for page in self.required_pages():
            if not self.page_has_preset_distinct_test(page, sources):
                failures.append(
                    f"{page}: preset tabs must have a distinct rendering contract test"
                )
        return failures

    def required_pages(self) -> list[str]:
        return StorybookUiHarnessSources(self.root).required_pages()

    @staticmethod
    def page_has_preset_distinct_test(
        page: str, sources: list[tuple[str, str]]
    ) -> bool:
        for file_name, source in sources:
            if "presets_render_distinct" not in source:
                continue
            if f'"{page}"' in source:
                return True
            if page.replace("-", "_") in file_name:
                return True
        return False

    def screen_state_store_contract_failures(self) -> list[str]:
        source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/window_interaction/state_store.rs"
        )
        test_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/window_interaction/state_store_tests.rs"
        )
        if not source:
            return ["Storybook screen state store is missing"]
        failures: list[str] = []
        if not test_source:
            failures.append("Storybook screen state store instance contract tests are missing")
        required = (
            "StorybookScreenStateKey",
            "component_id: &'static str",
            "preset_index: usize",
            "instance_id: &'static str",
            "save_instance",
            "restore_instance",
            "screen_state_store_keeps_page_and_preset_state_separate",
            "screen_state_store_removes_default_state_for_page_preset_key_only",
            "screen_state_store_keeps_non_input_component_instances_separate",
            "screen_state_store_keeps_selection_component_instances_separate",
            "TabsScreenAction::AddTab",
            "SelectionScreenAction::ComboFilter",
        )
        failures.extend(
            f"Storybook screen state store contract missing token: {token}"
            for token in required
            if token not in source
        )
        required_tests = (
            "every_required_page_keeps_screen_state_instances_separate",
            "screen_state_store_removes_default_instance_key_only_for_required_pages",
            "StoryRequirements::required_pages",
            'store.save_instance(page, 0, "primary"',
            'store.restore_instance(page, 0, "secondary")',
        )
        failures.extend(
            f"Storybook screen state store instance test missing token: {token}"
            for token in required_tests
            if token not in test_source
        )
        return failures
