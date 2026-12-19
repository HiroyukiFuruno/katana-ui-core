from __future__ import annotations
from pathlib import Path
import re
from guardrails.rust_source import read_module
from .layout_contracts import LAYOUT_CONTRACTS
from .navigation_contracts import NAVIGATION_CONTRACTS
from .page_token import CONTROL_CONTRACTS
from .runtime_contracts import RUNTIME_CONTRACTS


class PanelInstanceInteractionContractFailuresMethods:
    def panel_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "panel",
            "panel_in_panel_state_tests.rs",
            (
                "panel_window_interaction_keeps_instance_scroll_and_nested_state_isolated",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "PanelChildKey::Details",
                "component_body_pixel_diff",
            ),
        )

    def option_semantic_state_contract_failures(self) -> list[str]:
        semantic_source = self.semantic_state_sources()
        screen_state_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/screen_state.rs"
        ) + self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/screen_state_settings_contract.rs"
        )
        visual_mod = self.visual_module_graph()
        contracts = (CONTROL_CONTRACTS + LAYOUT_CONTRACTS + NAVIGATION_CONTRACTS + RUNTIME_CONTRACTS)
        failures: list[str] = []
        if not semantic_source:
            failures.append("Storybook option semantic state mapper is missing")
        else:
            for token in self.required_option_semantic_tokens():
                if token not in semantic_source:
                    failures.append(
                        f"Storybook option semantic state mapper missing token: {token}"
                    )
        if "semantic_setting_state(page, option)" not in screen_state_source:
            failures.append("Storybook settings registration must use semantic option state")
        for label, file_name, tokens in contracts:
            source = self.wired_module_source(
                f"crates/katana-ui-core-storybook/src/visual/{file_name}"
            )
            if file_name == "visual_interaction_runtime_structured_options_tests.rs":
                source = (
                    f"{source}\n"
                    f"{self.read_optional('crates/katana-ui-core-storybook/src/visual/visual_interaction_runtime_structured_assertions.rs')}"
                )
            if not source:
                failures.append(f"{label} test is missing")
                continue
            failures.extend(
                f"{label} test missing token: {token}"
                for token in tokens
                if token not in source
            )
            module = file_name.removesuffix(".rs")
            if module not in visual_mod:
                failures.append(f"{label} test is not wired into visual/mod.rs")
        return failures

    def semantic_state_sources(self) -> str:
        visual_root = self.root / "crates/katana-ui-core-storybook/src/visual"
        sources: list[str] = []
        for path in sorted(visual_root.glob("screen_state_setting_semantics*.rs")):
            sources.append(read_module(path))
        return "\n".join(sources)

    def visual_module_graph(self) -> str:
        visual_root = self.root / "crates/katana-ui-core-storybook/src/visual"
        pending = [visual_root / "mod.rs"]
        seen: set[Path] = set()
        sources: list[str] = []
        include_pattern = re.compile(r'include!\("([^"/]+\.rs)"\);')
        while pending:
            path = pending.pop()
            if path in seen or not path.is_file():
                continue
            seen.add(path)
            source = read_module(path)
            sources.append(source)
            pending.extend(
                path.parent / include_name
                for include_name in include_pattern.findall(source)
            )
        return "\n".join(sources)
