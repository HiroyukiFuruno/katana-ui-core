use super::*;

pub(in super::super) fn token(revision: u64) -> EguiTextCommandSurfacePresentationToken {
    EguiTextCommandSurfacePresentationToken::from_opaque_bytes(
        revision,
        EguiTextCommandSurfaceHostTargetToken::from_opaque_bytes("opaque-target"),
        "opaque-presentation",
    )
}

pub(in super::super) fn binding(leaf: &str, revision: u64) -> ConsumerArtifactStageBinding {
    ConsumerArtifactStageBinding::new(
        ConsumerArtifactLeafId::new(leaf).expect("leaf"),
        GenericInteractionClass::ImeCommit,
        GenericEffectClass::NoHostEffect,
        token(revision),
    )
}

#[test]
fn lease_binding_retains_the_complete_host_projection_lease() {
    let token = token(1);
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(token, |_context| Ok(None));
    let binding = ConsumerArtifactStageBinding::from_host_projection_lease(
        ConsumerArtifactLeafId::new("lease-binding").expect("leaf"),
        "host-action",
        GenericInteractionClass::TextInput,
        GenericEffectClass::NoHostEffect,
        lease,
    );

    assert!(binding.token.is_none());
    assert!(binding.lease.is_some());
    assert_eq!(binding.token().expect("lease token").revision(), 1);
}

#[cfg(target_os = "linux")]
pub(in super::super) fn binding_from_encoder(
    leaf: &str,
    revision: u64,
    target: impl Into<Vec<u8>>,
) -> ConsumerArtifactStageBinding {
    binding_from_encoder_with_interaction(
        leaf,
        revision,
        target,
        GenericInteractionClass::ImeCommit,
    )
}

pub(in super::super) fn binding_from_encoder_with_interaction(
    leaf: &str,
    revision: u64,
    target: impl Into<Vec<u8>>,
    interaction: GenericInteractionClass,
) -> ConsumerArtifactStageBinding {
    ConsumerArtifactStageBinding::new(
        ConsumerArtifactLeafId::new(leaf).expect("leaf"),
        interaction,
        GenericEffectClass::NoHostEffect,
        EguiTextCommandSurfaceHostProjectionEncoder::token(
            revision,
            target,
            presentation(),
            TextCommandSurfaceStyle::standard().expect("standard style"),
        )
        .expect("token should encode"),
    )
}

pub(in super::super) fn complete_bindings(
    initial_revision: u64,
    target: &[u8],
) -> Vec<ConsumerArtifactStageBinding> {
    GenericInteractionClass::FULL_EDITOR_SEQUENCE
        .into_iter()
        .enumerate()
        .map(|(index, interaction)| {
            binding_from_encoder_with_interaction(
                &format!("full-editor-stage-{index}"),
                initial_revision + index as u64,
                target.to_vec(),
                interaction,
            )
        })
        .collect()
}

#[cfg(target_os = "linux")]
pub(in super::super) fn complete_semantic_bindings(
    initial_revision: u64,
    target: &[u8],
) -> Vec<ConsumerArtifactStageBinding> {
    GenericInteractionClass::FULL_EDITOR_SEQUENCE
        .into_iter()
        .enumerate()
        .map(|(index, interaction)| {
            let leaf = match interaction {
                GenericInteractionClass::AccessibilityActivation => {
                    "kuc.consumer-artifact.activate".to_owned()
                }
                _ => format!("semantic-stage-{index}"),
            };
            let mut presentation = semantic_presentation();
            if interaction == GenericInteractionClass::ContextMenu {
                presentation
                    .context_menu
                    .as_mut()
                    .expect("semantic context menu")
                    .visible = true;
            }
            let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
                initial_revision + index as u64,
                target.to_vec(),
                presentation,
                TextCommandSurfaceStyle::standard().expect("standard style"),
            )
            .expect("token should encode");
            match interaction {
                GenericInteractionClass::ToolbarActivation
                | GenericInteractionClass::FloatingToolbar => {
                    ConsumerArtifactStageBinding::new_with_action_target(
                        ConsumerArtifactLeafId::new(leaf).expect("leaf"),
                        "kuc.consumer-artifact.activate",
                        interaction,
                        GenericEffectClass::NoHostEffect,
                        token,
                    )
                }
                _ => ConsumerArtifactStageBinding::new(
                    ConsumerArtifactLeafId::new(leaf).expect("leaf"),
                    interaction,
                    GenericEffectClass::NoHostEffect,
                    token,
                ),
            }
        })
        .collect()
}
