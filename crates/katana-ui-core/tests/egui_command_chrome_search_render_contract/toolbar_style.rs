use super::*;

#[test]
fn query_focus_prevents_toolbar_shortcuts_from_consuming_katana_search_keys() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut strip = strip(SearchControlCapabilities::all_available());
    let mut toolbar = CommandChromeToolbar::new()
        .display_mode(CommandChromeDisplayMode::LabelOnly)
        .action(CommandChromeAction::new("bold", "太字"));
    let (_, first_toolbar, first_search) =
        run_frame_with_toolbar(&context, &mut adapter, &mut toolbar, &mut strip, Vec::new());
    assert!(
        first_toolbar
            .expect("the toolbar did not render")
            .events
            .is_empty()
    );
    let query_point = center(
        expect_output(first_search)
            .record
            .query
            .frame
            .content_bounds,
    );
    let _ = run_frame_with_toolbar(
        &context,
        &mut adapter,
        &mut toolbar,
        &mut strip,
        vec![pointer_button(query_point, true)],
    );
    let (_, _, focused_search) = run_frame_with_toolbar(
        &context,
        &mut adapter,
        &mut toolbar,
        &mut strip,
        vec![pointer_button(query_point, false)],
    );
    let focused_search = expect_output(focused_search);
    assert!(
        focused_search.record.focused_target.is_some(),
        "query point {query_point:?} did not focus search bounds {:?}",
        focused_search.record.query.frame.content_bounds,
    );
    let (_, toolbar_output, search_output) = run_frame_with_toolbar(
        &context,
        &mut adapter,
        &mut toolbar,
        &mut strip,
        vec![key_event(egui::Key::Enter, egui::Modifiers::default())],
    );
    assert!(
        toolbar_output
            .expect("the toolbar did not render")
            .events
            .is_empty()
    );
    assert_navigation(search_output, SearchNavigationDirection::Next);
}

pub(super) fn raster_style() -> CommandChromeRasterStyle {
    CommandChromeRasterStyle {
        font: FontToken {
            name: "command".to_string(),
            family: FontFamily::Monospace,
            size: 16.0,
            weight: 400,
        },
        text_color_rgba: [235, 235, 235, 255],
        icon_color: RgbaColor::new(235, 235, 235, 255),
        line_height_px: 24.0,
        icon_size_px: 16,
    }
}

pub(super) fn paint_style() -> CommandChromePaintStyle {
    CommandChromePaintStyle {
        action_rgba: [32, 32, 32, 255],
        hovered_action_rgba: [56, 72, 96, 255],
        disabled_action_rgba: [24, 24, 24, 255],
    }
}

pub(super) fn run_frame_with_toolbar(
    context: &egui::Context,
    adapter: &mut EguiCommandChromeAdapter,
    toolbar: &mut CommandChromeToolbar,
    strip: &mut CommandChromeSearchStrip,
    events: Vec<egui::Event>,
) -> (
    egui::FullOutput,
    Result<
        katana_ui_core::egui::command_chrome::EguiCommandChromeOutput,
        katana_ui_core::egui::command_chrome::EguiCommandChromeError,
    >,
    Result<
        EguiCommandChromeSearchOutput,
        katana_ui_core::egui::command_chrome::EguiCommandChromeError,
    >,
) {
    let mut toolbar_output = None;
    let mut search_output = None;
    let mut frame = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            toolbar_output =
                Some(adapter.show_toolbar(ui, toolbar, &raster_style(), &paint_style()));
            search_output = Some(adapter.show_search_strip(
                ui,
                strip,
                &raster_style(),
                &paint_style(),
                &search_style(),
                false,
            ));
        },
    );
    let Some(toolbar_output) = toolbar_output else {
        frame.textures_delta.clear();
        panic!("the toolbar did not produce an egui frame");
    };
    let Some(search_output) = search_output else {
        frame.textures_delta.clear();
        panic!("the search strip did not produce an egui frame");
    };
    frame.textures_delta.clear();
    (frame, toolbar_output, search_output)
}

pub(super) fn expect_output(
    value: Result<
        EguiCommandChromeSearchOutput,
        katana_ui_core::egui::command_chrome::EguiCommandChromeError,
    >,
) -> EguiCommandChromeSearchOutput {
    value.expect("the search strip did not render")
}

pub(super) fn pointer_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    }
}
