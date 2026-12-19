use super::*;

#[test]
fn command_chrome_artifact_sequence_rejects_empty_input() {
    assert!(finish_artifact_sequence(Vec::new()).is_err());
}

#[test]
fn command_chrome_artifact_sequence_rejects_missing_composite_payload() -> Result<(), Box<dyn Error>>
{
    let mut sequence = run_command_chrome_artifact_sequence()?;
    sequence.frames[0].composite_pixels.pixel_hash.clear();
    assert!(assert_command_chrome_sequence_contract(&sequence).is_err());

    let mut sequence = run_command_chrome_artifact_sequence()?;
    sequence.frames[0].composite_pixels.rgba.clear();
    assert!(assert_command_chrome_sequence_contract(&sequence).is_err());

    let mut sequence = run_command_chrome_artifact_sequence()?;
    sequence.frames[0].composite_pixels.rgba = vec![1];
    assert!(assert_command_chrome_sequence_contract(&sequence).is_err());
    Ok(())
}

#[test]
fn command_chrome_manifest_frame_rejects_missing_required_identity_fields()
-> Result<(), Box<dyn Error>> {
    let sequence = run_command_chrome_artifact_sequence()?;
    let valid = sequence.frames[0].manifest_entry();

    let mut missing_name = valid.clone();
    missing_name.name.clear();
    assert!(missing_name.validate_contract().is_err());

    let mut missing_toolbar_hash = valid.clone();
    missing_toolbar_hash.toolbar_pixel_hash.clear();
    assert!(missing_toolbar_hash.validate_contract().is_err());

    let mut missing_search_hash = valid.clone();
    missing_search_hash.search_pixel_hash.clear();
    assert!(missing_search_hash.validate_contract().is_err());

    let mut missing_composite_hash = valid;
    missing_composite_hash.composite_pixel_hash.clear();
    assert!(missing_composite_hash.validate_contract().is_err());
    Ok(())
}

#[test]
fn command_chrome_artifact_sequence_has_full_length_and_visible_frames()
-> Result<(), Box<dyn Error>> {
    let output_dir = test_temp_dir("command_chrome_artifact_sequence")?;
    write_scripted_artifact(&output_dir)?;

    let manifest = read_manifest(&output_dir)?;
    let frames = &manifest.frames;
    assert_eq!(EXPECTED_FRAME_COUNT, frames.len());

    let frame_png_count = fs::read_dir(&output_dir)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|extension| extension == "png")
        })
        .count();
    assert_eq!(EXPECTED_FRAME_COUNT, frame_png_count);

    for frame in frames {
        let image = image::open(output_dir.join(&frame.png))?;
        assert!(
            image.to_rgba8().pixels().any(|pixel| pixel[3] > 0),
            "composed frame pixels should be non-blank",
        );
        assert!(frame.frame_bounds.width > 0);
        assert!(frame.frame_bounds.height > 0);
    }
    Ok(())
}

#[test]
fn command_chrome_artifact_output_is_deterministic() -> Result<(), Box<dyn Error>> {
    let first = test_temp_dir("command_chrome_artifact_deterministic_first")?;
    let second = test_temp_dir("command_chrome_artifact_deterministic_second")?;

    write_scripted_artifact(&first)?;
    write_scripted_artifact(&second)?;

    let first_gif = fs::read(first.join(ARTIFACT_GIF_FILE))?;
    let second_gif = fs::read(second.join(ARTIFACT_GIF_FILE))?;
    assert_eq!(Sha256::digest(&first_gif), Sha256::digest(&second_gif));

    let first_manifest = fs::read(first.join(ARTIFACT_MANIFEST_FILE))?;
    let second_manifest = fs::read(second.join(ARTIFACT_MANIFEST_FILE))?;
    assert_eq!(
        Sha256::digest(&first_manifest),
        Sha256::digest(&second_manifest)
    );
    Ok(())
}

#[test]
fn command_chrome_sequence_contract_rejects_corrupted_render_evidence() -> Result<(), Box<dyn Error>>
{
    let sequence = run_command_chrome_artifact_sequence()?;
    assert_corrupted_hashes_are_rejected(&sequence);
    assert_corrupted_floating_evidence_is_rejected(&sequence);
    assert_corrupted_payloads_are_rejected(sequence);
    Ok(())
}

pub(super) fn assert_corrupted_hashes_are_rejected(sequence: &CommandChromeArtifactSequence) {
    let mut corrupted = sequence.clone();
    corrupted.frames[0].toolbar_pixels.paint_plan_hash = "mismatch".to_owned();
    assert!(assert_command_chrome_sequence_contract(&corrupted).is_err());
    let mut corrupted = sequence.clone();
    corrupted.frames[0].search_pixels.paint_plan_hash = "mismatch".to_owned();
    assert!(assert_command_chrome_sequence_contract(&corrupted).is_err());
}

pub(super) fn read_manifest(path: &Path) -> Result<TestManifest, Box<dyn Error>> {
    let manifest_file = std::fs::File::open(path.join(ARTIFACT_MANIFEST_FILE))?;
    Ok(serde_json::from_reader(manifest_file)?)
}

pub(super) fn test_temp_dir(prefix: &str) -> Result<PathBuf, Box<dyn Error>> {
    let mut path = std::env::temp_dir();
    path.push("katana-storybook-command-chrome-artifact-tests");
    path.push(format!(
        "{prefix}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    fs::create_dir_all(&path)?;
    let mut file = std::fs::File::create(path.join("lock"))?;
    file.write_all(b"command-chrome")?;
    Ok(path)
}
