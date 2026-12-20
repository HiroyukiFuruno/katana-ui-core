use super::*;
use katana_ui_core::egui::diagnostics_list::DiagnosticsTargetIdentity;
use katana_ui_core::egui::text_command_surface::{
    ConsumerArtifactLeafId, ConsumerArtifactPlanIssuer, ConsumerArtifactPlanV2,
    ConsumerArtifactStageBinding, GenericEffectClass, GenericInteractionClass,
};

fn stage(revision: u64, key: &str) -> ConsumerArtifactStageBinding {
    let list = diagnostics([
        item("first", "a", 1).scope("opaque-one"),
        item("second", "b", 2).scope("opaque-two"),
    ])
    .scope("opaque-one", "One", "First scope")
    .scope("opaque-two", "Two", "Second scope");
    ConsumerArtifactStageBinding::from_host_projection_lease(
        ConsumerArtifactLeafId::new(format!("scope-{revision}")).unwrap(),
        key,
        GenericInteractionClass::DiagnosticsScopeActivation,
        GenericEffectClass::NoHostEffect,
        lease(revision, list),
    )
}

#[test]
fn two_scope_stages_bind_real_accesskit_clicks_and_distinct_rendered_results() {
    let mut plan = ConsumerArtifactPlanIssuer::new()
        .issue_v2(ConsumerArtifactPlanV2::new(
            1,
            vec![stage(1, "opaque-two"), stage(2, "opaque-one")],
        ))
        .unwrap();
    let out = tempfile::tempdir().unwrap();
    let context = egui::Context::default();
    let second = plan.execute_next(&context, out.path()).unwrap();
    let first = plan.execute_next(&context, out.path()).unwrap();
    assert_ne!(first.pixel_hash(), second.pixel_hash());
    assert_ne!(
        first.accesskit_snapshot_hash(),
        second.accesskit_snapshot_hash()
    );
    for (index, (evidence, key)) in [(second, "opaque-two"), (first, "opaque-one")]
        .into_iter()
        .enumerate()
    {
        let name = format!("consumer-stage-{index:04}");
        let identity = DiagnosticsTargetIdentity::scope(key);
        assert_eq!(evidence.stage_id(), name);
        assert_eq!(
            evidence.diagnostics_scope_identity(),
            Some(identity.as_str())
        );
        let bytes =
            std::fs::read_to_string(out.path().join(format!("{name}.consumer-artifact.json")))
                .unwrap();
        assert!(!bytes.contains(key));
        let data: serde_json::Value = serde_json::from_str(&bytes).unwrap();
        assert_eq!(data["diagnostics_scope_identity"], identity);
        assert_eq!(data["stage_id"], name);
        assert_eq!(evidence.leaf().as_str(), format!("scope-{}", index + 1));
        assert_eq!(evidence.root_revision(), index as u64 + 1);
        assert_eq!(data["root_revision"], evidence.root_revision());
        assert_eq!(data["root_record_hash"], evidence.root_record_hash());
        assert_eq!(data["png_sha256"], evidence.png_sha256());
        assert_eq!(
            data["unicode_evidence_hash"],
            evidence.unicode_evidence_hash()
        );
        assert_eq!(
            data["accesskit_snapshot_hash"],
            evidence.accesskit_snapshot_hash()
        );
        assert_eq!(data["pixel_hash"], evidence.pixel_hash());
        plan.consume_forwarding_receipt_once(evidence.into_forwarding_receipt())
            .unwrap();
    }
    assert_eq!(plan.remaining_stage_count(), 0);
}

#[test]
fn missing_or_already_selected_scopes_cannot_issue_evidence() {
    for key in ["unknown", "opaque-one"] {
        let mut plan = ConsumerArtifactPlanIssuer::new()
            .issue_v2(ConsumerArtifactPlanV2::new(1, vec![stage(1, key)]))
            .unwrap();
        let out = tempfile::tempdir().unwrap();
        assert!(
            plan.execute_next(&egui::Context::default(), out.path())
                .is_err()
        );
        assert_eq!(out.path().read_dir().unwrap().count(), 0);
    }
}
