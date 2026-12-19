#!/usr/bin/env python3
import sys
from pathlib import Path
from kuc_workspace_tab_guardrails import WorkspaceTabGuardrails
from guardrails.distribution import DistributionChecks
from guardrails.source import SourceChecks
from guardrails.public_api import PublicApiChecks
from guardrails.policy import PolicyChecks
from guardrails.generic_ui import GenericUiChecks
from guardrails.grid_rendering import GridRenderingChecks
from guardrails.adapter_plans import AdapterPlansChecks
from guardrails.storybook_components import StorybookComponentsChecks
from guardrails.controlled_presentation import ControlledPresentationChecks
from guardrails.text_artifacts import TextArtifactsChecks
from guardrails.compositor import CompositorChecks
from guardrails.context_menu import ContextMenuChecks
from guardrails.text_command import TextCommandChecks
from guardrails.menu_contracts import MenuContractsChecks
from guardrails.tabs import TabsChecks
from guardrails.navigation import NavigationChecks
from guardrails.choice import ChoiceChecks
from guardrails.release import ReleaseChecks
from guardrails.regression import RegressionChecks
from guardrails.handoff import HandoffChecks
from guardrails.live_harness import LiveHarnessChecks
from guardrails.state_ownership import StateOwnershipChecks
from guardrails.adapter_contract import AdapterContractChecks


class KucGuardrails(
    DistributionChecks,
    SourceChecks,
    PublicApiChecks,
    PolicyChecks,
    GenericUiChecks,
    GridRenderingChecks,
    AdapterPlansChecks,
    StorybookComponentsChecks,
    ControlledPresentationChecks,
    TextArtifactsChecks,
    CompositorChecks,
    ContextMenuChecks,
    TextCommandChecks,
    MenuContractsChecks,
    TabsChecks,
    NavigationChecks,
    ChoiceChecks,
    ReleaseChecks,
    RegressionChecks,
    HandoffChecks,
    LiveHarnessChecks,
    StateOwnershipChecks,
    AdapterContractChecks,
):
    def __init__(self, root: Path) -> None:
        self.root = root

    def run(self) -> list[str]:
        return self.with_snapshot(self._check_contracts)

    def _check_contracts(self) -> list[str]:
        failures: list[str] = []
        failures.extend(self.single_crate_distribution_failures())
        failures.extend(self.runtime_api_failures())
        failures.extend(self.callback_failures())
        failures.extend(self.storybook_leak_failures())
        failures.extend(self.helper_only_view_failures())
        failures.extend(self.component_state_ownership_failures())
        failures.extend(self.typed_action_model_failures())
        failures.extend(self.storybook_panel_evidence_failures())
        failures.extend(self.storybook_live_harness_dor_failures())
        failures.extend(self.storybook_next_change_scope_failures())
        failures.extend(self.storybook_remaining_handoff_failures())
        failures.extend(self.visual_fallback_policy_failures())
        failures.extend(self.storybook_reflection_audit_policy_failures())
        failures.extend(self.repo_local_guardrail_policy_failures())
        failures.extend(self.p2_disposition_failures())
        failures.extend(self.generic_rust_ui_boundary_failures())
        failures.extend(self.generic_grid_boundary_failures())
        failures.extend(self.adapter_svg_render_plan_failures())
        failures.extend(self.host_action_render_plan_failures())
        failures.extend(self.adapter_coverage_plan_failures())
        failures.extend(self.storybook_live_component_contract_failures())
        failures.extend(self.storybook_svg_runtime_boundary_failures())
        failures.extend(self.command_chrome_boundary_failures())
        failures.extend(self.controlled_presentation_boundary_failures())
        failures.extend(self.egui_text_surface_adapter_boundary_failures())
        failures.extend(self.text_surface_storybook_artifact_boundary_failures())
        failures.extend(self.artifact_compositor_boundary_failures())
        failures.extend(self.context_menu_adapter_boundary_failures())
        failures.extend(self.text_command_surface_artifact_order_ownership_failures())
        failures.extend(self.text_command_surface_adapter_boundary_failures())
        failures.extend(self.text_command_surface_context_menu_root_contract_failures())
        failures.extend(self.text_command_surface_context_menu_consumer_failures())
        failures.extend(self.egui_command_chrome_adapter_boundary_failures())
        failures.extend(self.choice_api_boundary_failures())
        failures.extend(WorkspaceTabGuardrails(self.root).failures())
        failures.extend(self.agent_stop_policy_failures())
        failures.extend(self.agent_hook_policy_failures())
        failures.extend(self.release_readiness_recipe_failures())
        failures.extend(self.storybook_regression_recipe_failures())
        failures.extend(self.public_app_shell_failures())
        failures.extend(self.openspec_evidence_failures())
        failures.extend(self.file_length_review_failures())
        return failures


def main() -> int:
    failures = KucGuardrails(Path.cwd()).run()
    if failures:
        print("katana-ui-core guardrails failed", file=sys.stderr)
        for failure in failures:
            print(f"- {failure}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
