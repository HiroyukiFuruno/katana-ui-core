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

mod foreign_consumer {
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

    pub(super) fn issue_stage_count(
        token: EguiTextCommandSurfacePresentationToken,
    ) -> Result<usize, ConsumerArtifactPlanError> {
        let plan = ConsumerArtifactPlanV1::new(
            1,
            vec![ConsumerArtifactStageBinding::new(
                ConsumerArtifactLeafId::new("source-derived-leaf")?,
                GenericInteractionClass::ImeCommit,
                GenericEffectClass::OpaqueForwarding,
                token,
            )],
        );
        ConsumerArtifactPlanIssuer::new()
            .issue(plan)
            .map(|issued| issued.remaining_stage_count())
    }

    pub(super) fn issue_full_plan_from_opaque_scenario_leases()
    -> Result<usize, Box<dyn std::error::Error>> {
        let session = FullTextCommandSurfaceScenarioSession::new_consumer_artifact();
        let mut leases = Vec::with_capacity(GenericInteractionClass::FULL_EDITOR_SEQUENCE.len());
        leases.push(session.retain_lease()?);
        for _ in 1..GenericInteractionClass::FULL_EDITOR_SEQUENCE.len() {
            leases.push(session.synchronize_lease()?);
        }
        let bindings = GenericInteractionClass::FULL_EDITOR_SEQUENCE
            .into_iter()
            .zip(leases)
            .enumerate()
            .map(|(index, (interaction, lease))| {
                Ok(ConsumerArtifactStageBinding::from_host_projection_lease(
                    ConsumerArtifactLeafId::new(format!("foreign-stage-{index}"))?,
                    KUC_CONSUMER_ARTIFACT_ACTION_TARGET,
                    interaction,
                    GenericEffectClass::NoHostEffect,
                    lease,
                ))
            })
            .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
        ConsumerArtifactPlanIssuer::new()
            .issue(ConsumerArtifactPlanV1::new(1, bindings))
            .map(|issued| issued.remaining_stage_count())
            .map_err(Into::into)
    }

    pub(super) fn issue_variable_plan_from_opaque_scenario_leases()
    -> Result<usize, Box<dyn std::error::Error>> {
        let session = FullTextCommandSurfaceScenarioSession::new_consumer_artifact();
        let mut bindings = Vec::with_capacity(11);
        bindings.push(ConsumerArtifactStageBinding::from_host_projection_lease(
            ConsumerArtifactLeafId::new("variable-stage-0")?,
            KUC_CONSUMER_ARTIFACT_ACTION_TARGET,
            GenericInteractionClass::TextInput,
            GenericEffectClass::NoHostEffect,
            session.retain_lease()?,
        ));
        for index in 1..11 {
            bindings.push(ConsumerArtifactStageBinding::from_host_projection_lease(
                ConsumerArtifactLeafId::new(format!("variable-stage-{index}"))?,
                KUC_CONSUMER_ARTIFACT_ACTION_TARGET,
                GenericInteractionClass::ImeCommit,
                GenericEffectClass::NoHostEffect,
                session.synchronize_lease()?,
            ));
        }
        ConsumerArtifactPlanIssuer::new()
            .issue_v2(ConsumerArtifactPlanV2::new(1, bindings))
            .map(|issued| issued.remaining_stage_count())
            .map_err(Into::into)
    }

    pub(super) fn issue_clipboard_stage(
        token: EguiTextCommandSurfacePresentationToken,
    ) -> Result<usize, ConsumerArtifactPlanError> {
        ConsumerArtifactPlanIssuer::new()
            .issue_v2(ConsumerArtifactPlanV2::new(
                1,
                vec![ConsumerArtifactStageBinding::clipboard(
                    ConsumerArtifactLeafId::new("foreign-clipboard-stage")?,
                    ConsumerArtifactClipboardOperation::Copy,
                    GenericEffectClass::NoHostEffect,
                    token,
                )],
            ))
            .map(|issued| issued.remaining_stage_count())
    }

    pub(super) fn execute_full_plan_from_opaque_scenario_leases()
    -> Result<(), Box<dyn std::error::Error>> {
        let session = FullTextCommandSurfaceScenarioSession::new_consumer_artifact();
        let mut leases = Vec::with_capacity(GenericInteractionClass::FULL_EDITOR_SEQUENCE.len());
        leases.push(session.retain_lease()?);
        for _ in 1..GenericInteractionClass::FULL_EDITOR_SEQUENCE.len() {
            leases.push(session.synchronize_lease()?);
        }
        let bindings = GenericInteractionClass::FULL_EDITOR_SEQUENCE
            .into_iter()
            .zip(leases)
            .enumerate()
            .map(|(index, (interaction, lease))| {
                Ok(ConsumerArtifactStageBinding::from_host_projection_lease(
                    ConsumerArtifactLeafId::new(format!("foreign-stage-{index}"))?,
                    KUC_CONSUMER_ARTIFACT_ACTION_TARGET,
                    interaction,
                    GenericEffectClass::NoHostEffect,
                    lease,
                ))
            })
            .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
        let mut plan =
            ConsumerArtifactPlanIssuer::new().issue(ConsumerArtifactPlanV1::new(1, bindings))?;
        let output = tempfile::tempdir()?;
        let context = egui::Context::default();

        for _ in GenericInteractionClass::FULL_EDITOR_SEQUENCE {
            plan.execute_next(&context, output.path())?;
        }

        assert_eq!(0, plan.remaining_stage_count());
        Ok(())
    }

    #[derive(Default)]
    struct HostClipboard {
        operations: Vec<ConsumerArtifactClipboardOperation>,
        writes: usize,
    }

    impl ConsumerArtifactClipboardPort for HostClipboard {
        fn deliver(
            &mut self,
            request: ConsumerArtifactClipboardRequest,
        ) -> Result<ConsumerArtifactClipboardResponse, ConsumerArtifactClipboardPortError> {
            self.operations.push(request.operation());
            match request.operation() {
                ConsumerArtifactClipboardOperation::Copy
                | ConsumerArtifactClipboardOperation::Cut => {
                    self.writes += 1;
                    Ok(ConsumerArtifactClipboardResponse::acknowledged(&request))
                }
                ConsumerArtifactClipboardOperation::Paste => Ok(
                    ConsumerArtifactClipboardResponse::paste(&request, "host-owned paste"),
                ),
            }
        }
    }

    fn assert_clipboard_receipt(
        evidence: &katana_ui_core::egui::text_command_surface::ConsumerArtifactEvidence,
        operation: ConsumerArtifactClipboardOperation,
        document_changed: bool,
    ) {
        assert!(evidence.clipboard_receipt().is_some_and(|receipt| {
            receipt.operation() == operation && receipt.document_changed() == document_changed
        }));
    }

    fn assert_clipboard_manifests(output: &std::path::Path) -> Result<(), serde_json::Error> {
        for (stage, operation, changed) in [
            ("consumer-stage-0000", "copy", false),
            ("consumer-stage-0001", "cut", true),
            ("consumer-stage-0002", "paste", true),
        ] {
            let bytes = std::fs::read(output.join(format!("{stage}.consumer-artifact.json")))
                .expect("clipboard artifact manifest");
            let manifest: serde_json::Value = serde_json::from_slice(&bytes)?;
            assert_eq!(manifest["clipboard_operation"], operation);
            assert_eq!(manifest["clipboard_document_changed"], changed);
            assert!(!manifest.to_string().contains("host-owned paste"));
        }
        Ok(())
    }

    pub(super) fn execute_clipboard_stages() -> Result<(), Box<dyn std::error::Error>> {
        let operations = [
            ConsumerArtifactClipboardOperation::Copy,
            ConsumerArtifactClipboardOperation::Cut,
            ConsumerArtifactClipboardOperation::Paste,
        ];
        let session = FullTextCommandSurfaceScenarioSession::new_consumer_artifact();
        let leases = [
            session.retain_lease()?,
            session.synchronize_lease()?,
            session.synchronize_lease()?,
        ];
        let bindings = operations
            .into_iter()
            .zip(leases)
            .enumerate()
            .map(|(index, (operation, lease))| {
                Ok(
                    ConsumerArtifactStageBinding::clipboard_from_host_projection_lease(
                        ConsumerArtifactLeafId::new(format!("foreign-clipboard-{index}"))?,
                        operation,
                        GenericEffectClass::NoHostEffect,
                        lease,
                    ),
                )
            })
            .collect::<Result<Vec<_>, ConsumerArtifactPlanError>>()?;
        let mut plan =
            ConsumerArtifactPlanIssuer::new().issue_v2(ConsumerArtifactPlanV2::new(1, bindings))?;
        let context = egui::Context::default();
        let output = tempfile::tempdir()?;
        let mut host = HostClipboard::default();
        let copy = plan.execute_next_with_clipboard_port(&context, output.path(), &mut host)?;
        let cut = plan.execute_next_with_clipboard_port(&context, output.path(), &mut host)?;
        let paste = plan.execute_next_with_clipboard_port(&context, output.path(), &mut host)?;

        assert_clipboard_receipt(&copy, ConsumerArtifactClipboardOperation::Copy, false);
        assert_clipboard_receipt(&cut, ConsumerArtifactClipboardOperation::Cut, true);
        assert_clipboard_receipt(&paste, ConsumerArtifactClipboardOperation::Paste, true);
        assert_eq!(host.operations, operations);
        assert_eq!(host.writes, 2);
        assert_eq!(plan.remaining_stage_count(), 0);
        assert_clipboard_manifests(output.path())?;
        Ok(())
    }

    pub(super) fn reject_readonly_cut_without_a_typed_clipboard_request()
    -> Result<(), Box<dyn std::error::Error>> {
        let binding = ConsumerArtifactStageBinding::clipboard(
            ConsumerArtifactLeafId::new("readonly-cut")?,
            ConsumerArtifactClipboardOperation::Cut,
            GenericEffectClass::NoHostEffect,
            super::readonly_floating_host_projected_token(1),
        );
        let mut plan = ConsumerArtifactPlanIssuer::new()
            .issue_v2(ConsumerArtifactPlanV2::new(1, vec![binding]))?;
        let output = tempfile::tempdir()?;
        let mut host = HostClipboard::default();

        let error = match plan.execute_next_with_clipboard_port(
            &egui::Context::default(),
            output.path(),
            &mut host,
        ) {
            Ok(_) => panic!("readonly cut must not emit a typed clipboard request"),
            Err(error) => error,
        };

        assert_eq!(
            error,
            ConsumerArtifactPlanError::Artifact(
                "KUC interaction protocol failed: clipboard input did not emit a typed request"
                    .to_owned()
            )
        );
        assert!(host.operations.is_empty());
        assert_eq!(host.writes, 0);
        assert_eq!(plan.remaining_stage_count(), 1);
        assert!(
            !output
                .path()
                .join("consumer-stage-0000.consumer-artifact.json")
                .exists()
        );
        Ok(())
    }

    fn search_bindings(
        leaves: &[&str],
        keys: &[ConsumerArtifactSearchNavigationKey],
    ) -> Result<Vec<ConsumerArtifactStageBinding>, Box<dyn std::error::Error>> {
        let session = FullTextCommandSurfaceScenarioSession::new_consumer_artifact();
        let mut leases = Vec::with_capacity(leaves.len());
        leases.push(session.retain_lease()?);
        for _ in 1..leaves.len() {
            leases.push(session.synchronize_lease()?);
        }
        leaves
            .iter()
            .zip(keys)
            .zip(leases)
            .map(|((leaf, key), lease)| {
                Ok(ConsumerArtifactStageBinding::from_host_projection_lease(
                    ConsumerArtifactLeafId::new(*leaf)?,
                    "search",
                    GenericInteractionClass::Search,
                    GenericEffectClass::NoHostEffect,
                    lease,
                )
                .search_navigation_key(*key))
            })
            .collect()
    }

    pub(super) fn execute_search_artifact_stages(
        leaves: &[&str],
        keys: &[ConsumerArtifactSearchNavigationKey],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let bindings = search_bindings(leaves, keys)?;
        let mut plan =
            ConsumerArtifactPlanIssuer::new().issue_v2(ConsumerArtifactPlanV2::new(1, bindings))?;
        let output = tempfile::tempdir()?;
        let context = egui::Context::default();
        for (index, leaf) in leaves.iter().enumerate() {
            let evidence = plan.execute_next(&context, output.path())?;
            assert_eq!(evidence.leaf().as_str(), *leaf);
            assert_eq!(evidence.root_revision(), index as u64 + 1);
            assert_eq!(evidence.accesskit_snapshot_hash().len(), 64);
            assert_eq!(evidence.unicode_evidence_hash().len(), 64);
            assert!(
                output
                    .path()
                    .join(format!("consumer-stage-{index:04}.png"))
                    .is_file()
            );
            let receipt = evidence.into_forwarding_receipt();
            assert_eq!(plan.consume_forwarding_receipt_once(receipt), Ok(()));
        }
        assert_eq!(plan.remaining_stage_count(), 0);
        Ok(())
    }
}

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
