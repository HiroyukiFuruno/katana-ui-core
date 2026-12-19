import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class AdapterCoverageTest(unittest.TestCase):
    def test_rejects_missing_adapter_coverage_plan_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/render_model/adapter_coverage_plan.rs",
                "pub struct UiAdapterCoveragePlan { pub input_count: usize }\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/render_model/mod.rs",
                "mod adapter_coverage_plan;\n",
            )

            failures = KucGuardrails(root).adapter_coverage_plan_failures()

            self.assertGreaterEqual(len(failures), 3)
            self.assertTrue(
                any("adapter_coverage_plan_contract.rs" in it for it in failures),
                failures,
            )

    def test_accepts_adapter_coverage_plan_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/render_model/adapter_coverage_plan.rs",
                "pub struct UiAdapterCoveragePlan {\n"
                "    pub input_count: usize,\n"
                "    pub text_area_count: usize,\n"
                "    pub tab_container_count: usize,\n"
                "    pub selection_count: usize,\n"
                "    pub split_pane_count: usize,\n"
                "    pub scroll_area_count: usize,\n"
                "    pub modal_count: usize,\n"
                "    pub required_consumer_node_kind_count: usize,\n"
                "    pub missing_required_consumer_node_kinds: Vec<UiNodeKind>,\n"
                "    pub unsupported_node_count: usize,\n"
                "}\n"
                "impl UiAdapterCoveragePlan {\n"
                "    pub fn collect_from_tree() {}\n"
                "    pub fn consumer_shell_ready(&self) -> bool { true }\n"
                "}\n"
                "fn required() { UiNodeKind::ImageSurface; }\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/render_model/mod.rs",
                "pub use adapter_coverage_plan::UiAdapterCoveragePlan;\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/adapter_contract/action_bridge.rs",
                "pub struct AdapterActionBridge;\n"
                "impl AdapterActionBridge {\n"
                "    pub fn dispatch<ComponentAction>(\n"
                "        component: &mut ComponentAction,\n"
                "        action: &UiAction,\n"
                "    ) -> UiActionResult {\n"
                "        component.apply_action(action)\n"
                "    }\n"
                "}\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/adapter_contract/host_action_bridge.rs",
                "pub struct AdapterHostActionBridge;\n"
                "fn trigger() {\n"
                "    UiHostActionPlan::collect_from_root();\n"
                "    action.enabled;\n"
                "    action.action_id == action_id;\n"
                "}\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/adapter_contract/mod.rs",
                "pub use action_bridge::AdapterActionBridge;\n"
                "pub use host_action_bridge::AdapterHostActionBridge;\n",
            )
            write_text(
                root / "crates/katana-ui-core/tests/adapter_coverage_plan_contract.rs",
                "adapter_coverage_plan_reports_consumer_shell_surfaces\n"
                "adapter_coverage_plan_blocks_consumer_ready_when_unsupported_nodes_exist\n"
                "adapter_coverage_plan_requires_image_surface_for_native_raster_parity\n"
                "ImageSurface::from_rgba\n"
                "modal_count\n"
                "consumer_shell_ready\n",
            )
            write_text(
                root / "crates/katana-ui-core/tests/adapter_host_action_bridge_contract.rs",
                "adapter_host_action_bridge_triggers_enabled_button_command\n"
                "adapter_host_action_bridge_triggers_text_entry_icon_callback\n"
                "adapter_host_action_bridge_triggers_text_area_icon_callback\n"
                "adapter_host_action_bridge_rejects_disabled_action\n",
            )
            write_text(
                root / "docs/dependency-policy.md",
                "UiAdapterCoveragePlan AdapterActionBridge AdapterHostActionBridge "
                "core crate outside core\n",
            )

            failures = KucGuardrails(root).adapter_coverage_plan_failures()

            self.assertEqual([], failures)
