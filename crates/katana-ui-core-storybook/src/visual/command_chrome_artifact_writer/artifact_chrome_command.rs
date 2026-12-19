use super::{
    ARTIFACT_GIF_FILE, ARTIFACT_MANIFEST_FILE, CommandChromeArtifactError,
    CommandChromeArtifactFrame, CommandChromeArtifactSequence, FRAME_HEIGHT, FRAME_WIDTH, Path,
    StorybookCommandChromeManifest, UiRect, assert_command_chrome_paint_hashes,
    assert_command_chrome_pixel_payload, composite, fs, io, render_command_chrome_plan,
    run_scripted_sequence,
};

pub(in super::super) fn write_scripted_artifact(
    output_dir: &Path,
) -> Result<(), CommandChromeArtifactError> {
    let sequence = run_command_chrome_artifact_sequence()?;
    assert_command_chrome_sequence_contract(&sequence)?;

    fs::create_dir_all(output_dir).map_err(CommandChromeArtifactError::Io)?;
    io::clear_previous_artifact_files(output_dir)?;

    for frame in &sequence.frames {
        let manifest_entry = frame.manifest_entry();
        io::write_png(
            &frame.composite_pixels,
            &output_dir.join(manifest_entry.png),
        )
        .map_err(CommandChromeArtifactError::Image)?;
    }

    io::write_gif(
        &sequence
            .frames
            .iter()
            .map(|frame| frame.composite_pixels.clone())
            .collect::<Vec<_>>(),
        &output_dir.join(ARTIFACT_GIF_FILE),
    )
    .map_err(CommandChromeArtifactError::Image)?;

    let manifest = StorybookCommandChromeManifest::from_frames(
        sequence
            .frames
            .iter()
            .map(|frame| frame.manifest_entry())
            .collect(),
    );
    let json = serde_json::to_vec_pretty(&manifest).map_err(CommandChromeArtifactError::Json)?;
    fs::write(output_dir.join(ARTIFACT_MANIFEST_FILE), json)
        .map_err(CommandChromeArtifactError::Io)?;

    Ok(())
}

pub(in super::super) fn run_command_chrome_artifact_sequence()
-> Result<CommandChromeArtifactSequence, CommandChromeArtifactError> {
    let source = run_scripted_sequence().map_err(CommandChromeArtifactError::from)?;
    let mut frames = Vec::with_capacity(source.frames.len());

    for (index, frame) in source.frames.into_iter().enumerate() {
        frames.push(render_artifact_frame(index, frame)?);
    }

    finish_artifact_sequence(frames)
}

pub(super) fn render_artifact_frame(
    index: usize,
    frame: super::super::command_chrome_script::CommandChromeScriptFrame,
) -> Result<CommandChromeArtifactFrame, CommandChromeArtifactError> {
    let toolbar_plan = &frame.toolbar.artifact.paint_plan;
    let floating_plan = frame
        .floating
        .artifact
        .as_ref()
        .map(|artifact| &artifact.paint_plan);
    let search_plan = &frame.search.artifact.paint_plan;
    let canvas = actual_root_canvas();
    let toolbar_pixels = render_command_chrome_plan(toolbar_plan, canvas)
        .map_err(CommandChromeArtifactError::Contract)?;
    let floating_pixels = floating_plan
        .map(|plan| render_command_chrome_plan(plan, canvas))
        .transpose()
        .map_err(CommandChromeArtifactError::Contract)?;
    let search_pixels = render_command_chrome_plan(search_plan, canvas)
        .map_err(CommandChromeArtifactError::Contract)?;
    let composite_pixels =
        composite::render_composite_pixels(canvas, toolbar_plan, floating_plan, search_plan)?;
    Ok(CommandChromeArtifactFrame {
        name: frame_name(index),
        index,
        toolbar: frame.toolbar,
        floating: (frame.floating.record.is_some()
            || frame.floating.artifact.is_some()
            || !frame.floating.events.is_empty())
        .then_some(frame.floating),
        search: frame.search,
        accesskit_labels: frame.accesskit_labels,
        toolbar_pixels,
        floating_pixels,
        search_pixels,
        composite_pixels,
        frame_width: canvas.width,
        frame_height: canvas.height,
    })
}

pub(super) fn finish_artifact_sequence(
    frames: Vec<CommandChromeArtifactFrame>,
) -> Result<CommandChromeArtifactSequence, CommandChromeArtifactError> {
    if frames.is_empty() {
        return Err(CommandChromeArtifactError::Contract(
            "command-chrome artifact sequence was empty".to_string(),
        ));
    }

    Ok(CommandChromeArtifactSequence { frames })
}

pub(super) fn actual_root_canvas() -> UiRect {
    UiRect::new(0, 0, FRAME_WIDTH as u32, FRAME_HEIGHT as u32)
}

pub(super) fn frame_name(index: usize) -> String {
    format!("frame-{index:02}")
}

pub(super) fn assert_command_chrome_sequence_contract(
    sequence: &CommandChromeArtifactSequence,
) -> Result<(), CommandChromeArtifactError> {
    for frame in &sequence.frames {
        assert_command_chrome_frame_contract(frame)?;
    }

    Ok(())
}

pub(super) fn assert_command_chrome_frame_contract(
    frame: &CommandChromeArtifactFrame,
) -> Result<(), CommandChromeArtifactError> {
    frame
        .manifest_entry()
        .validate_contract()
        .map_err(CommandChromeArtifactError::Contract)?;
    assert_command_chrome_paint_hashes(frame)?;
    assert_command_chrome_pixel_payload(frame)?;

    if frame.search.record.bounds.width == 0 || frame.search.record.bounds.height == 0 {
        return Err(CommandChromeArtifactError::Contract(format!(
            "search bounds invalid on frame {}",
            frame.index
        )));
    }
    if !composite::has_non_zero_pixel(&frame.composite_pixels.rgba) {
        return Err(CommandChromeArtifactError::Contract(format!(
            "frame {} is fully blank",
            frame.index
        )));
    }
    Ok(())
}
