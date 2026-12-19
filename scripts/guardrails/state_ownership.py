import re


class StateOwnershipChecks:
    def typed_action_model_failures(self) -> list[str]:
        required_files = (
            self.root / "crates/katana-ui-core/src/interaction/mod.rs",
            self.root / "crates/katana-ui-core/src/component.rs",
            self.root / "crates/katana-ui-core/tests/interaction_contract.rs",
            self.root
            / "crates/katana-ui-core/tests/interaction_contract/callback_action_contract.rs",
        )
        missing_files = [path for path in required_files if not path.exists()]
        if missing_files:
            return [
                f"{self.relative(path)}: typed action model file is missing"
                for path in missing_files
            ]

        combined = "\n".join(
            (
                self.read_rust_dir(self.root / "crates/katana-ui-core/src/interaction"),
                self.read(self.root / "crates/katana-ui-core/src/component.rs"),
                self.read(self.root / "crates/katana-ui-core/tests/interaction_contract.rs"),
                self.read(
                    self.root
                    / "crates/katana-ui-core/tests/interaction_contract/callback_action_contract.rs"
                ),
            )
        )
        required_tokens = (
            "pub enum UiAction",
            "pub struct UiActionResult",
            "pub struct UiCallbackLog",
            "pub trait ComponentAction",
            "apply_action",
            "action_targets_only_the_matching_component_state",
            "action_result_is_serializable_snapshot",
            "callback_action_invokes_named_callback_without_mutating_value",
        )
        failures = [
            f"typed action model missing token: {token}"
            for token in required_tokens
            if token not in combined
        ]
        forbidden_tokens = (
            "ExternalStore",
            "GlobalStore",
            "external_store",
            "OnceLock",
            "static mut",
            "lazy_static",
        )
        failures.extend(
            f"typed action model must not require external store: {token}"
            for token in forbidden_tokens
            if token in combined
        )
        return failures

    def component_state_ownership_failures(self) -> list[str]:
        required_files = (
            self.root / "crates/katana-ui-core/src/state.rs",
            self.root / "crates/katana-ui-core/src/component.rs",
            self.root / "crates/katana-ui-core/src/atom/mod.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/window_interaction/state_store.rs",
            self.root / "crates/katana-ui-core-storybook/src/visual/window_interaction.rs",
            self.root
            / "crates/katana-ui-core-storybook/src/visual/window_interaction/tests/navigation_tests.rs",
            self.root / "crates/katana-ui-core/tests/interaction_contract.rs",
            self.root
            / "openspec/changes/establish-kuc-atoms-molecules-catalog/core-foundation-contract.md",
        )
        missing_files = [path for path in required_files if not path.exists()]
        if missing_files:
            return [
                f"{self.relative(path)}: component state ownership file is missing"
                for path in missing_files
            ]

        state_model = self.read(required_files[0])
        component_model = self.read(required_files[1])
        atom_model = self.read(required_files[2])
        state_store = self.read(required_files[3])
        window_state = self.read(required_files[4])
        navigation_tests = self.read(required_files[5])
        core_contract = "\n".join(
            (
                self.read(required_files[6]),
                self.read_rust_dir(self.root / "crates/katana-ui-core/tests/interaction_contract"),
                self.read_rust_dir(self.root / "crates/katana-ui-core/tests/core_contract"),
            )
        )
        foundation_contract = self.read(required_files[7])
        combined = "\n".join(
            (
                state_model,
                component_model,
                atom_model,
                state_store,
                window_state,
                navigation_tests,
                core_contract,
                foundation_contract,
            )
        )
        required_tokens = (
            "UiStateHandle",
            "UiComponentState",
            "ComponentStateBinding",
            "state_snapshot",
            "sync_state",
            "set/update",
            "component_id",
            "selected_component_presets",
            "preset_tab_selection_is_owned_by_component",
            "action_targets_only_the_matching_component_state",
            "complex_ui_state_is_owned_by_the_component_model",
            "app_global_state_updates_component_owned_state_via_handle",
            "state_handle_supports_react_like_get_set_and_update_without_global_store",
        )
        failures = [
            f"component state ownership missing token: {token}"
            for token in required_tokens
            if token not in combined
        ]
        forbidden_patterns = (
            (state_store, r"\bpage\s*:\s*&'static str", "storybook state key must not be page-owned"),
            (
                window_state,
                r"\bselected_presets\b",
                "storybook preset state must be component-owned",
            ),
            (
                window_state,
                r"\bglobal_(state|store)\b",
                "component state must not use global state/store",
            ),
        )
        for source, pattern, message in forbidden_patterns:
            if re.search(pattern, source):
                failures.append(message)
        return failures

    def public_app_shell_failures(self) -> list[str]:
        checked_paths = (
            self.root / "crates/katana-ui-core/src/molecule/mod.rs",
            self.root / "crates/katana-ui-core/src/widget/molecules.rs",
            self.root / "crates/katana-ui-core/src/render_model/kind.rs",
            self.root / "crates/katana-ui-core-storybook/src/catalog/preset_labels.rs",
        )
        failures: list[str] = []
        for path in checked_paths:
            if not path.exists():
                continue
            source = self.read(path)
            if "AppShell" in source or "app-shell" in source:
                failures.append(
                    f"{self.relative(path)}: AppShell is outside the public KUC molecule scope"
                )
        return failures
