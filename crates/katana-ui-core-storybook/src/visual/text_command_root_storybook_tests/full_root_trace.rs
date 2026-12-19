use super::*;

#[test]
fn full_root_storybook_uses_only_the_public_facade_root() {
    let source = include_str!("../text_command_root_storybook.rs");
    for forbidden in [
        "EguiTextCommandSurfaceRoot,",
        "EguiTextCommandSurfaceRootOutput",
        "EguiTextCommandSurfaceAdapter",
        "EguiTextCommandSurface,",
        "ArtifactCompositor",
        "PaintPlan",
        "TextureId",
        "egui::Id",
    ] {
        assert!(
            !source.contains(forbidden),
            "full-root Storybook leaked `{forbidden}`"
        );
    }
    assert!(source.contains("EguiTextCommandSurfaceHostRoot"));
    assert!(source.contains("EguiTextCommandSurfaceRootFactory"));
    assert!(source.contains("root.show(ui)"));
}

#[test]
fn full_root_trace_repeats_closed_evidence() -> Result<(), FullRootArtifactError> {
    let first = run_scripted_sequence()?;
    let second = run_scripted_sequence()?;
    validate_sequence(&first)?;
    validate_sequence(&second)?;
    assert_eq!(
        first
            .steps
            .iter()
            .map(|step| &step.evidence)
            .collect::<Vec<_>>(),
        second
            .steps
            .iter()
            .map(|step| &step.evidence)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        first
            .steps
            .iter()
            .map(|step| step.frame.record().rgba_hash())
            .collect::<Vec<_>>(),
        second
            .steps
            .iter()
            .map(|step| step.frame.record().rgba_hash())
            .collect::<Vec<_>>()
    );
    Ok(())
}

#[test]
fn full_root_trace_contains_expected_contract_steps_in_order() -> Result<(), FullRootArtifactError>
{
    let sequence = run_scripted_sequence()?;
    validate_sequence(&sequence)?;

    let step_names: Vec<_> = sequence.steps.iter().map(|step| step.name).collect();
    assert_eq!("initial-root", step_names[0]);

    let required = [
        "focus-and-multiline-input",
        "ime-preedit",
        "ime-commit",
        "selection-anchored-floating-toolbar",
        "heading-and-dropdown",
        "context-menu-open-and-dismiss",
        "search-query-next-previous",
        "replace-and-replace-all",
    ];
    let mut cursor = 1;
    for required_step in required {
        let position = step_names
            .iter()
            .position(|name| *name == required_step)
            .ok_or_else(|| FullRootArtifactError::Contract(format!("missing {required_step}")))?;
        assert!(
            position >= cursor,
            "required step {required_step} appeared out of sequence"
        );
        cursor = position + 1;
    }
    assert_eq!(sequence.steps.len(), 9);
    Ok(())
}

pub(super) fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

#[test]
fn full_root_artifact_generates_decodes_and_records_mp4() -> Result<(), FullRootArtifactError> {
    let temporary_directory = tempfile::tempdir().map_err(FullRootArtifactError::Io)?;
    let output = temporary_directory
        .path()
        .join("text-command-root-storybook-test-artifact");
    write_artifact(&output)?;
    let output = fs::canonicalize(output)?;
    let manifest_path = output.join(FULL_ROOT_MANIFEST_FILE_NAME);
    let manifest: serde_json::Value = serde_json::from_str(&fs::read_to_string(manifest_path)?)?;
    let sequence = run_scripted_sequence()?;
    assert_mp4_paths_and_hashes(&output, &manifest, &sequence)?;
    assert_mp4_format_and_decoder(&manifest, sequence.steps.len());
    assert_mp4_bundle(&output, &manifest, sequence.steps.len());
    Ok(())
}

pub(super) fn assert_mp4_paths_and_hashes(
    output: &Path,
    manifest: &serde_json::Value,
    sequence: &super::super::model::FullRootSequence,
) -> Result<(), FullRootArtifactError> {
    let mp4_path = PathBuf::from(
        manifest["mp4"]["path"]
            .as_str()
            .ok_or_else(|| FullRootArtifactError::Contract("manifest mp4 path missing".into()))?,
    );
    assert!(mp4_path.is_absolute());
    assert!(mp4_path.is_file());
    assert_eq!(
        sha(&fs::read(&mp4_path)?),
        manifest["mp4"]["sha256"]
            .as_str()
            .ok_or_else(|| FullRootArtifactError::Contract("manifest mp4 SHA missing".into()))?
    );
    let frame_paths = sequence
        .steps
        .iter()
        .enumerate()
        .map(|(index, _)| output.join(format!("frame-{index:03}.png")))
        .collect::<Vec<_>>();
    assert_eq!(
        frame_sequence_sha256(&frame_paths)?,
        manifest["mp4"]["frame_sequence_sha256"]
            .as_str()
            .ok_or_else(|| {
                FullRootArtifactError::Contract("manifest frame sequence SHA missing".into())
            })?
    );
    assert_eq!(
        sequence.steps.len(),
        manifest["mp4"]["frame_count"]
            .as_u64()
            .ok_or_else(|| FullRootArtifactError::Contract("manifest frame count missing".into()))?
            as usize
    );
    Ok(())
}
