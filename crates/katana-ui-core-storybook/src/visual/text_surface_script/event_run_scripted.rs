use super::{
    EXPECTED_SCRIPT_NAMES, EguiTextSurfaceAdapter, EguiTextSurfaceError, RGBA_CHANNELS,
    SURFACE_HEIGHT, SURFACE_WIDTH, ScriptedEguiFrame, TextSurface, TextSurfaceArtifactError,
    TextSurfaceArtifactStep, TextSurfaceClipboardOperation, TextSurfaceEvent,
    TextSurfaceHistoryOperation, TextSurfaceScriptResult, UiRect, paint_style, raster_style,
    render_artifact_frame, require_event, scripted_steps, text_surface_fixture, verify_ime,
    verify_scrolled,
};

pub(in super::super) fn run_scripted_sequence()
-> Result<TextSurfaceScriptResult, TextSurfaceArtifactError> {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = text_surface_fixture();
    let mut steps = Vec::new();
    for (index, step) in scripted_steps().into_iter().enumerate() {
        let frame = run_scripted_frame(&context, &mut adapter, &mut surface, step.events)?;
        let pixels = render_artifact_frame(&frame.output.artifact, actual_root_canvas())
            .map_err(TextSurfaceArtifactError::Contract)?;
        steps.push(TextSurfaceArtifactStep {
            index,
            name: step.name,
            artifact: frame.output.artifact,
            pixels,
            events: frame.output.events,
            surface_focused: surface.state().text_area.focused,
            raw_events: frame.raw_events,
        });
    }
    Ok(TextSurfaceScriptResult { steps })
}

pub(super) fn actual_root_canvas() -> UiRect {
    UiRect::new(0, 0, SURFACE_WIDTH as u32, SURFACE_HEIGHT as u32)
}

pub(in super::super) fn assert_sequence_contract(
    sequence: &TextSurfaceScriptResult,
) -> Result<(), TextSurfaceArtifactError> {
    let Some(first) = sequence.steps.first() else {
        return Err(TextSurfaceArtifactError::Contract(
            "the scripted sequence produced no frames".to_string(),
        ));
    };
    let names = sequence
        .steps
        .iter()
        .map(|step| step.name)
        .collect::<Vec<_>>();
    if names != EXPECTED_SCRIPT_NAMES {
        return Err(TextSurfaceArtifactError::Contract(
            "the scripted actual-egui steps changed".to_string(),
        ));
    }
    for step in &sequence.steps {
        verify_stable_frame(first, step)?;
    }
    require_event(sequence, "focus-release", is_focus_release_event)?;
    require_event(sequence, "select-all", is_select_all_event)?;
    verify_scrolled(sequence)?;
    verify_ime(sequence)?;
    require_event(sequence, "copy", is_copy_event)?;
    require_event(sequence, "history-undo", is_undo_event)?;
    require_event(sequence, "context-target", is_context_target_event)
}

pub(super) fn is_focus_release_event(event: &TextSurfaceEvent) -> bool {
    *event == TextSurfaceEvent::FocusChanged(true)
}

pub(super) fn is_select_all_event(event: &TextSurfaceEvent) -> bool {
    matches!(event, TextSurfaceEvent::SelectionChanged { selection_start: 0, selection_end } if *selection_end > 0)
}

pub(super) fn is_copy_event(event: &TextSurfaceEvent) -> bool {
    matches!(
        event,
        TextSurfaceEvent::ClipboardRequested {
            operation: TextSurfaceClipboardOperation::Copy,
            ..
        }
    )
}

pub(super) fn is_undo_event(event: &TextSurfaceEvent) -> bool {
    *event == TextSurfaceEvent::HistoryRequested(TextSurfaceHistoryOperation::Undo)
}

pub(super) fn is_context_target_event(event: &TextSurfaceEvent) -> bool {
    matches!(event, TextSurfaceEvent::ContextTargetRequested { .. })
}

pub(super) fn run_scripted_frame(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    events: Vec<egui::Event>,
) -> Result<ScriptedEguiFrame, EguiTextSurfaceError> {
    let mut output = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SURFACE_WIDTH, SURFACE_HEIGHT),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            let raw_events = ui.input(|input| input.events.clone());
            output = Some(
                adapter
                    .show(ui, surface, &raster_style(), &paint_style())
                    .map(|output| ScriptedEguiFrame { output, raw_events }),
            );
        },
    );
    full_output.textures_delta.clear();
    output.ok_or(EguiTextSurfaceError::FrameNotProduced)?
}

pub(super) fn verify_stable_frame(
    first: &TextSurfaceArtifactStep,
    step: &TextSurfaceArtifactStep,
) -> Result<(), TextSurfaceArtifactError> {
    let frame = &step.artifact.record.frame;
    if frame.surface_bounds != first.artifact.record.frame.surface_bounds
        || frame.viewport_bounds != first.artifact.record.frame.viewport_bounds
    {
        return Err(TextSurfaceArtifactError::Contract(format!(
            "{} changed stable surface or viewport bounds",
            step.name
        )));
    }
    let pixel_length = usize::try_from(step.pixels.width)
        .unwrap_or_default()
        .saturating_mul(usize::try_from(step.pixels.height).unwrap_or_default())
        .saturating_mul(RGBA_CHANNELS);
    if step.artifact.paint_plan_hash != step.pixels.paint_plan_hash
        || step.pixels.rgba.len() != pixel_length
    {
        return Err(TextSurfaceArtifactError::Contract(format!(
            "{} does not preserve the adapter paint plan pixels",
            step.name
        )));
    }
    Ok(())
}

pub(super) fn step<'a>(
    sequence: &'a TextSurfaceScriptResult,
    name: &str,
) -> Result<&'a TextSurfaceArtifactStep, TextSurfaceArtifactError> {
    match sequence.steps.iter().find(|step| step.name == name) {
        Some(step) => Ok(step),
        None => Err(TextSurfaceArtifactError::Contract(format!(
            "missing {name} scripted frame"
        ))),
    }
}
