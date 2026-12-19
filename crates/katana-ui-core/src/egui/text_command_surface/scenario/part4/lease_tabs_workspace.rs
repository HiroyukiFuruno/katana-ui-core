use super::{
    DEFAULT_SCENARIO_REVISION, DIAGNOSTIC_COLUMN, DIAGNOSTIC_LINE, DiagnosticLocation,
    DiagnosticSeverity, DiagnosticsList, EguiTextCommandSurfaceCommandFamilyProjection,
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfacePresentation, FullTextCommandSurfaceScenarioError,
    FullTextCommandSurfaceScenarioId, NavigationInputAcknowledgementPort,
    SourceAddressPresentation, SourceAddressProjectionLease, SourceAddressStrip,
    SourceAddressSubmission, SourceAddressSubmissionPort, SourceAddressSubmissionPortError,
    StatusBar, StatusBarDensity, StatusBarMode, StatusBarSegment, StatusDiagnosticsProjectionLease,
    TabStripCorrelation, TabStripGroupCapabilities, TabStripGroupDescriptor, TabStripGroupTarget,
    TabStripProjection, TabStripProjectionLease, TabStripProposal, TabStripProposalPort,
    TabStripProposalPortError, TabStripSurfaceCapabilities, TabStripTabCapabilities,
    TabStripTabDescriptor, TabStripTabTarget, TabStripText, WorkspaceTabsAcknowledgementPort,
    scenario_style, workspace_tabs_editor_viewport_lease,
};

pub(in super::super) fn issue_lease<R>(
    id: FullTextCommandSurfaceScenarioId,
    presentation: EguiTextCommandSurfacePresentation,
    router: R,
) -> Result<EguiTextCommandSurfaceHostProjectionLease, FullTextCommandSurfaceScenarioError>
where
    R: super::super::KucRootEffectRouter + 'static,
{
    issue_lease_at_revision(id, presentation, DEFAULT_SCENARIO_REVISION, router)
}

pub(in super::super) fn issue_lease_at_revision<R>(
    id: FullTextCommandSurfaceScenarioId,
    presentation: EguiTextCommandSurfacePresentation,
    revision: u64,
    router: R,
) -> Result<EguiTextCommandSurfaceHostProjectionLease, FullTextCommandSurfaceScenarioError>
where
    R: super::super::KucRootEffectRouter + 'static,
{
    let families = EguiTextCommandSurfaceCommandFamilyProjection::new(
        Some(crate::molecule::command_chrome::CommandChromeFamilyId::new(
            "kuc-scenario-primary",
        )),
        Some(crate::molecule::command_chrome::CommandChromeFamilyId::new(
            "kuc-scenario-floating",
        )),
    );
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token_with_command_families(
        revision,
        format!("kuc-scenario-{id:?}"),
        presentation,
        scenario_style()?,
        families,
    )
    .map_err(|_| FullTextCommandSurfaceScenarioError::InvalidProjection)?;
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(token, router);
    let lease = match id {
        FullTextCommandSurfaceScenarioId::NavigationInput => {
            lease.with_source_address(navigation_input_lease())
        }
        FullTextCommandSurfaceScenarioId::WorkspaceTabs => lease
            .with_tab_strip(workspace_tabs_lease())
            .with_status_diagnostics(workspace_tabs_status_diagnostics_lease())
            .with_editor_viewport(workspace_tabs_editor_viewport_lease()),
        _ => lease,
    };
    Ok(lease)
}

impl SourceAddressSubmissionPort for NavigationInputAcknowledgementPort {
    fn forward_submission(
        &mut self,
        _submission: SourceAddressSubmission,
    ) -> Result<(), SourceAddressSubmissionPortError> {
        Ok(())
    }
}

pub(super) fn navigation_input_lease() -> SourceAddressProjectionLease {
    SourceAddressProjectionLease::new(SourceAddressStrip::new(SourceAddressPresentation::new(
        "Navigation input",
        "Enter navigation text",
        "Navigation input",
    )))
    .with_submission_port(NavigationInputAcknowledgementPort)
}

impl TabStripProposalPort for WorkspaceTabsAcknowledgementPort {
    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        proposal.consume_for_port();
        Ok(())
    }
}

pub(super) fn workspace_tabs_lease() -> TabStripProjectionLease {
    let selectable_drag_source = TabStripTabCapabilities::new()
        .selectable(true)
        .draggable(true);
    let accepting_tab = TabStripTabCapabilities::new()
        .selectable(true)
        .accepts_tab_drop(true);
    let projection = TabStripProjection::new(
        DEFAULT_SCENARIO_REVISION,
        TabStripCorrelation::from_opaque_bytes(b"kuc-scenario-workspace-tabs"),
    )
    .capabilities(TabStripSurfaceCapabilities::new().tab_drop_at_end_available(true))
    .tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"kuc-scenario-workspace-source"),
            TabStripText::new("Guide ⭐️"),
        )
        .capabilities(selectable_drag_source),
    )
    .tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"kuc-scenario-workspace-target"),
            TabStripText::new("Notes"),
        )
        .capabilities(accepting_tab),
    )
    .group(
        TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(b"kuc-scenario-workspace-group"),
            TabStripText::new("Drafts"),
        )
        .capabilities(
            TabStripGroupCapabilities::new()
                .collapsible(true)
                .accepts_tab_drop(true),
        )
        .tab(
            TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(b"kuc-scenario-workspace-group-tab"),
                TabStripText::new("Outline"),
            )
            .capabilities(accepting_tab),
        ),
    );
    TabStripProjectionLease::new(projection).with_proposal_port(WorkspaceTabsAcknowledgementPort)
}

pub(super) fn workspace_tabs_status_diagnostics_lease() -> StatusDiagnosticsProjectionLease {
    let status_bar = StatusBar::new("Workspace status")
        .mode(StatusBarMode::MultiSegment)
        .density(StatusBarDensity::Compact)
        .segment(StatusBarSegment::new("branch", "main"))
        .segment(StatusBarSegment::new("encoding", "UTF-8"));
    let diagnostics = DiagnosticsList::new("Diagnostics")
        .scope("all", "全件 ⭐️", "全件の診断 ⭐️")
        .scope("current", "現在の範囲", "現在の診断範囲")
        .item(
            crate::molecule::DiagnosticItem::new(
                "workspace-warning",
                DiagnosticSeverity::Warning,
                "日本語の診断 ⭐️",
                DiagnosticLocation::new("src/lib.rs", DIAGNOSTIC_LINE, DIAGNOSTIC_COLUMN),
            )
            .scopes(["all", "current"]),
        );
    StatusDiagnosticsProjectionLease::new()
        .with_status_bar(status_bar)
        .with_diagnostics_list(diagnostics)
}
