use katana_ui_core::egui::text_command_surface::{
    ConsumerArtifactClipboardOperation, ConsumerArtifactLeafId, ConsumerArtifactPlanError,
    ConsumerArtifactPlanIssuer, ConsumerArtifactPlanV1, ConsumerArtifactPlanV2,
    ConsumerArtifactSearchNavigationKey, ConsumerArtifactStageBinding,
    EguiTextCommandSurfacePresentationToken, FullTextCommandSurfaceScenarioSession,
    GenericEffectClass, GenericInteractionClass,
};

use katana_ui_core::egui::text_command_surface::{
    ConsumerArtifactClipboardPort, ConsumerArtifactClipboardPortError,
    ConsumerArtifactClipboardRequest, ConsumerArtifactClipboardResponse,
};

const KUC_CONSUMER_ARTIFACT_ACTION_TARGET: &str = "kuc.rich.inline-strong";

#[derive(Default)]
struct HostClipboard {
    operations: Vec<ConsumerArtifactClipboardOperation>,
    writes: usize,
}

#[path = "foreign_consumer/clipboard_issue_stage.rs"]
mod clipboard_issue_stage;
pub(super) use clipboard_issue_stage::{
    execute_clipboard_stages, execute_search_artifact_stages, issue_clipboard_stage,
    issue_stage_count,
};

#[path = "foreign_consumer/leases_opaque_plan.rs"]
mod leases_opaque_plan;
use leases_opaque_plan::search_bindings;
pub(super) use leases_opaque_plan::{
    execute_full_plan_from_opaque_scenario_leases, issue_full_plan_from_opaque_scenario_leases,
    issue_variable_plan_from_opaque_scenario_leases,
    reject_readonly_cut_without_a_typed_clipboard_request,
};
