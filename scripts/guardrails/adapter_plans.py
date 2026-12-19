

class AdapterPlansChecks:
    def host_action_render_plan_failures(self) -> list[str]:
        core_plan = self.root / "crates/katana-ui-core/src/render_model/host_action_plan.rs"
        core_types = self.root / "crates/katana-ui-core/src/render_model/host_action_types.rs"
        common = self.root / "crates/katana-ui-core/src/render_model/common.rs"
        render_model_mod = self.root / "crates/katana-ui-core/src/render_model/mod.rs"
        core_test = self.root / "crates/katana-ui-core/tests/host_action_plan_contract.rs"
        required_sources = (
            (
                core_types,
                (
                    "pub struct UiHostActionPlan",
                    "pub action_id: String",
                    "pub enabled: bool",
                    "ui.link.open",
                    "ui.disclosure.",
                    "ui.image.highlight",
                ),
            ),
            (core_plan, ("pub fn collect_from_tree", "push_context_menu_item_plans")),
            (common, ("pub host_actions: Vec<UiHostActionSpec>",)),
            (render_model_mod, ("UiHostActionPlan", "UiHostActionSpec")),
            (
                core_test,
                (
                    "generic_host_action_plan_collects_action_ids_and_enabled_state",
                    "app.toolbar.",
                    "ui.surface.",
                    "UI_IMAGE_HIGHLIGHT_ACTION_ID",
                ),
            ),
        )
        failures: list[str] = []
        for path, tokens in required_sources:
            if not path.exists():
                failures.append(f"{self.relative(path)}: host action render plan contract file is missing")
                continue
            source = self.read(path)
            failures.extend(
                f"{self.relative(path)}: host action render plan missing token: {token}"
                for token in tokens
                if token not in source
            )

        return failures

    def adapter_coverage_plan_failures(self) -> list[str]:
        core_plan = self.root / "crates/katana-ui-core/src/render_model/adapter_coverage_plan.rs"
        render_model_mod = self.root / "crates/katana-ui-core/src/render_model/mod.rs"
        action_bridge = self.root / "crates/katana-ui-core/src/adapter_contract/action_bridge.rs"
        host_action_bridge = (
            self.root / "crates/katana-ui-core/src/adapter_contract/host_action_bridge.rs"
        )
        adapter_contract_mod = self.root / "crates/katana-ui-core/src/adapter_contract/mod.rs"
        core_test = self.root / "crates/katana-ui-core/tests/adapter_coverage_plan_contract.rs"
        host_action_test = (
            self.root / "crates/katana-ui-core/tests/adapter_host_action_bridge_contract.rs"
        )
        docs = self.root / "docs/dependency-policy.md"
        required_sources = (
            (
                core_plan,
                (
                    "pub struct UiAdapterCoveragePlan",
                    "pub input_count: usize",
                    "pub text_area_count: usize",
                    "pub tab_container_count: usize",
                    "pub selection_count: usize",
                    "pub split_pane_count: usize",
                    "pub scroll_area_count: usize",
                    "pub modal_count: usize",
                    "pub required_consumer_node_kind_count: usize",
                    "pub missing_required_consumer_node_kinds: Vec<UiNodeKind>",
                    "pub unsupported_node_count: usize",
                    "pub fn collect_from_tree",
                    "pub fn consumer_shell_ready",
                    "UiNodeKind::ImageSurface",
                ),
            ),
            (render_model_mod, ("pub use adapter_coverage_plan::UiAdapterCoveragePlan",)),
            (
                action_bridge,
                (
                    "pub struct AdapterActionBridge",
                    "ComponentAction",
                    "UiActionResult",
                    "component.apply_action(action)",
                ),
            ),
            (
                host_action_bridge,
                (
                    "pub struct AdapterHostActionBridge",
                    "UiHostActionPlan::collect_from_root",
                    "action.enabled",
                    "action.action_id == action_id",
                ),
            ),
            (
                adapter_contract_mod,
                (
                    "pub use action_bridge::AdapterActionBridge",
                    "pub use host_action_bridge::AdapterHostActionBridge",
                ),
            ),
            (
                core_test,
                (
                    "adapter_coverage_plan_reports_consumer_shell_surfaces",
                    "adapter_coverage_plan_blocks_consumer_ready_when_unsupported_nodes_exist",
                    "adapter_coverage_plan_requires_image_surface_for_native_raster_parity",
                    "ImageSurface::from_rgba",
                    "modal_count",
                    "consumer_shell_ready",
                ),
            ),
            (
                host_action_test,
                (
                    "adapter_host_action_bridge_triggers_enabled_button_command",
                    "adapter_host_action_bridge_triggers_text_entry_icon_callback",
                    "adapter_host_action_bridge_triggers_text_area_icon_callback",
                    "adapter_host_action_bridge_rejects_disabled_action",
                ),
            ),
            (
                docs,
                (
                    "UiAdapterCoveragePlan",
                    "AdapterActionBridge",
                    "AdapterHostActionBridge",
                    "core crate",
                    "outside core",
                ),
            ),
        )
        failures: list[str] = []
        for path, tokens in required_sources:
            if not path.exists():
                failures.append(f"{self.relative(path)}: adapter coverage plan contract file is missing")
                continue
            source = self.read(path)
            failures.extend(
                f"{self.relative(path)}: adapter coverage plan contract missing token: {token}"
                for token in tokens
                if token not in source
            )

        return failures
