use super::*;

pub(in super::super) fn issue_full_plan_from_opaque_scenario_leases()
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

pub(in super::super) fn issue_variable_plan_from_opaque_scenario_leases()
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

pub(in super::super) fn execute_full_plan_from_opaque_scenario_leases()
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

pub(in super::super) fn reject_readonly_cut_without_a_typed_clipboard_request()
-> Result<(), Box<dyn std::error::Error>> {
    let binding = ConsumerArtifactStageBinding::clipboard(
        ConsumerArtifactLeafId::new("readonly-cut")?,
        ConsumerArtifactClipboardOperation::Cut,
        GenericEffectClass::NoHostEffect,
        super::super::readonly_floating_host_projected_token(1),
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

pub(super) fn search_bindings(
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
