use super::*;

#[test]
fn actual_egui_integrated_artifact_composition_is_repeatable()
-> Result<(), Box<dyn std::error::Error>> {
    let first = run_actual_integrated_frame()?;
    let second = run_actual_integrated_frame()?;
    assert_eq!(first, second);
    assert_eq!(
        first.canvas,
        UiRect::new(0, 0, FRAME_WIDTH as u32, FRAME_HEIGHT as u32)
    );
    assert!(first.selection_anchor.width > 0);
    assert!(first.selection_anchor.height > 0);
    assert!(first.floating_panel_bounds.x >= first.selection_anchor.x);
    assert!(first.floating_panel_bounds.y >= first.selection_anchor.y);
    assert!(first.colored_star_texture);
    assert!(
        first
            .accesskit_labels
            .iter()
            .any(|label| label.contains("太字"))
    );
    assert!(
        first
            .accesskit_labels
            .iter()
            .any(|label| label.contains("検索"))
    );
    assert!(
        first
            .accesskit_labels
            .iter()
            .any(|label| label.contains(STAR))
    );
    Ok(())
}

pub(super) fn run_actual_integrated_frame()
-> Result<IntegratedArtifactFacts, Box<dyn std::error::Error>> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let raw_screen_rect =
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(FRAME_WIDTH, FRAME_HEIGHT));
    let actual_canvas = ui_rect(raw_screen_rect);
    let raw_input = egui::RawInput {
        screen_rect: Some(raw_screen_rect),
        ..egui::RawInput::default()
    };

    let mut text_adapter = EguiTextSurfaceAdapter::default();
    let mut text_surface = text_surface_fixture();
    let mut text_presentation = TextSurfacePresentation::from_props(text_surface.props());
    text_presentation.selection_start = 0;
    text_presentation.selection_end = TEXT_SELECTION_END;
    assert!(text_surface.synchronize_presentation(text_presentation));

    let mut chrome = command_chrome_surface_fixture(false);
    let mut result = None;
    let mut full_output = context.run_ui(raw_input, |ui| {
        result = Some((|| -> Result<IntegratedArtifactFacts, io::Error> {
            let (text, command_chrome, selection_anchor) = render_integrated_surface(
                ui,
                &mut text_adapter,
                &mut text_surface,
                &mut chrome,
                actual_canvas,
            )?;
            collect_integrated_facts(text, command_chrome, selection_anchor, actual_canvas)
        })());
    });
    full_output.textures_delta.clear();
    let mut facts =
        result.ok_or_else(|| io::Error::other("actual egui frame was not produced"))??;
    facts.accesskit_labels = accesskit_labels(full_output);
    Ok(facts)
}

pub(super) fn render_integrated_surface(
    ui: &mut egui::Ui,
    text_adapter: &mut EguiTextSurfaceAdapter,
    text_surface: &mut TextSurface,
    chrome: &mut CommandChromeSurfaceFixture,
    actual_canvas: UiRect,
) -> Result<(EguiTextSurfaceOutput, CommandChromeSurfaceFrame, UiRect), io::Error> {
    let text = text_adapter
        .show(ui, text_surface, &text_raster_style(), &text_paint_style())
        .map_err(adapter_error)?;
    let selection_anchor = text
        .record
        .frame
        .selection
        .rects
        .first()
        .copied()
        .ok_or_else(|| io::Error::other("TextSurface selection did not produce an anchor rect"))?;
    assert!(
        chrome
            .floating
            .synchronize_presentation(FloatingCommandToolbarPresentation::new(
                placement_rect(selection_anchor),
                placement_rect(actual_canvas),
                FloatingCommandToolbarVisibility::Visible,
            ))
    );
    let command_chrome = show_command_chrome(
        ui,
        &mut chrome.adapter,
        &mut chrome.toolbar,
        &mut chrome.floating,
        &mut chrome.search,
    )
    .map_err(adapter_error)?;
    Ok((text, command_chrome, selection_anchor))
}

pub(super) fn ui_rect(rect: egui::Rect) -> UiRect {
    UiRect::new(
        rect.min.x as i32,
        rect.min.y as i32,
        rect.width() as u32,
        rect.height() as u32,
    )
}

pub(super) fn placement_rect(rect: UiRect) -> Rect {
    Rect::new(rect.x, rect.y, rect.width, rect.height)
}

pub(super) fn adapter_error(error: impl std::fmt::Display) -> io::Error {
    io::Error::other(error.to_string())
}

pub(super) fn accesskit_labels(output: egui::FullOutput) -> Vec<String> {
    let mut labels = output
        .platform_output
        .accesskit_update
        .into_iter()
        .flat_map(|update| update.nodes)
        .flat_map(|(_, node)| {
            [node.label(), node.placeholder()]
                .into_iter()
                .flatten()
                .map(ToOwned::to_owned)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    labels.sort();
    labels.dedup();
    labels
}
