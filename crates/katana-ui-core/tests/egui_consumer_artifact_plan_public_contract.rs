#![cfg(feature = "egui")]
#![cfg(feature = "storybook-artifacts")]

use katana_ui_core::egui::text_command_surface::{
    ConsumerArtifactLeafId, ConsumerArtifactPlanError, EguiTextCommandSurfaceFloatingPresentation,
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfacePresentationToken, TextCommandSurfaceStyle,
};
use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeDisplayMode, CommandChromeToolbarPresentation,
    FloatingCommandToolbarVisibility,
};
use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

fn host_projected_token(revision: u64) -> EguiTextCommandSurfacePresentationToken {
    let surface = TextSurface::new(TextSurfaceProps::new(
        katana_ui_core::atom::TextArea::new("consumer-artifact-plan")
            .value("consumer artifact plan"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    ));
    EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"host-owned-target",
        EguiTextCommandSurfacePresentation {
            text_state_id: None,
            text: TextSurfacePresentation::from_props(surface.props()),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("opaque token")
}

fn readonly_floating_host_projected_token(
    revision: u64,
) -> EguiTextCommandSurfacePresentationToken {
    let surface = TextSurface::new(TextSurfaceProps::new(
        katana_ui_core::atom::TextArea::new("readonly-clipboard-plan")
            .value("readonly consumer artifact plan")
            .readonly(true),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    ));
    let toolbar = CommandChromeToolbarPresentation {
        actions: vec![CommandChromeAction::new("readonly-floating", "Readonly")],
        groups: Vec::new(),
        display_mode: CommandChromeDisplayMode::IconOnly,
        density: Default::default(),
        overflow_strategy: Default::default(),
    };
    EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"readonly-host-owned-target",
        EguiTextCommandSurfacePresentation {
            text_state_id: None,
            text: TextSurfacePresentation::from_props(surface.props()),
            toolbar: None,
            floating: Some(EguiTextCommandSurfaceFloatingPresentation {
                toolbar,
                visibility: FloatingCommandToolbarVisibility::Visible,
            }),
            search: None,
            context_menu: None,
        },
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("readonly floating opaque token")
}

#[path = "egui_consumer_artifact_plan_public_contract/foreign_consumer.rs"]
mod foreign_consumer;

#[test]
fn foreign_consumer_is_rejected_before_opaque_forwarding_can_drop_events() {
    assert!(matches!(
        foreign_consumer::issue_stage_count(host_projected_token(1)),
        Err(ConsumerArtifactPlanError::UnsupportedEffectClass(
            katana_ui_core::egui::text_command_surface::GenericEffectClass::OpaqueForwarding
        ))
    ));
}

#[test]
fn consumer_plan_rejects_invalid_leaf_identifier() {
    assert!(matches!(
        ConsumerArtifactLeafId::new("\0"),
        Err(ConsumerArtifactPlanError::InvalidLeafId)
    ));
}

#[test]
fn foreign_consumer_can_match_typed_execution_error_through_public_facade() {
    use katana_ui_core::egui::text_command_surface::{
        ConsumerArtifactPlanExecutionError, KucUnicodeColorGlyphEvidenceError,
    };

    let error = ConsumerArtifactPlanExecutionError::UnicodeEvidence(
        KucUnicodeColorGlyphEvidenceError::InvalidCaret,
    );
    assert!(matches!(
        error,
        ConsumerArtifactPlanExecutionError::UnicodeEvidence(
            KucUnicodeColorGlyphEvidenceError::InvalidCaret
        )
    ));
}

#[test]
fn foreign_consumer_can_issue_full_plan_from_opaque_scenario_leases() {
    assert_eq!(
        foreign_consumer::issue_full_plan_from_opaque_scenario_leases()
            .expect("opaque leases must create the full consumer plan"),
        10
    );
}

#[test]
fn foreign_consumer_can_issue_more_than_ten_generic_stages() {
    assert_eq!(
        foreign_consumer::issue_variable_plan_from_opaque_scenario_leases()
            .expect("opaque leases must create the variable consumer plan"),
        11
    );
}

#[test]
fn foreign_consumer_can_issue_an_optional_v2_clipboard_stage() {
    assert_eq!(
        foreign_consumer::issue_clipboard_stage(host_projected_token(1))
            .expect("opaque token must create the optional clipboard stage"),
        1
    );
}

#[test]
fn foreign_consumer_executes_copy_cut_paste_from_real_artifact_stages() {
    foreign_consumer::execute_clipboard_stages()
        .expect("public clipboard artifact stages must execute against a retained KUC root");
}

#[test]
fn foreign_consumer_rejects_readonly_cut_without_a_typed_clipboard_request() {
    foreign_consumer::reject_readonly_cut_without_a_typed_clipboard_request()
        .expect("readonly Cut must leave the host clipboard and document unmodified");
}

#[test]
fn foreign_consumer_executes_search_navigation_stages_with_real_artifact_evidence() {
    use katana_ui_core::egui::text_command_surface::ConsumerArtifactSearchNavigationKey;

    for key in [
        ConsumerArtifactSearchNavigationKey::Enter,
        ConsumerArtifactSearchNavigationKey::ArrowDown,
        ConsumerArtifactSearchNavigationKey::ShiftEnter,
        ConsumerArtifactSearchNavigationKey::ArrowUp,
    ] {
        foreign_consumer::execute_search_artifact_stages(&["search-standalone"], &[key])
            .expect("each public search key route must produce real artifact evidence");
    }
    foreign_consumer::execute_search_artifact_stages(
        &["search-a", "search-b"],
        &[
            ConsumerArtifactSearchNavigationKey::Enter,
            ConsumerArtifactSearchNavigationKey::ArrowDown,
        ],
    )
    .expect("consecutive public search leaves must execute against one retained root");
    foreign_consumer::execute_search_artifact_stages(
        &["search-b", "search-a"],
        &[
            ConsumerArtifactSearchNavigationKey::ShiftEnter,
            ConsumerArtifactSearchNavigationKey::ArrowUp,
        ],
    )
    .expect("reversed public search leaves must execute against one retained root");
}

#[test]
fn foreign_consumer_executes_every_stage_from_opaque_scenario_leases() {
    foreign_consumer::execute_full_plan_from_opaque_scenario_leases()
        .expect("opaque leases must execute the complete consumer plan");
}
