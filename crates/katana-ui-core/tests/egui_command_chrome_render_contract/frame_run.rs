use super::*;

#[test]
fn long_command_label_uploads_only_backend_sized_tiles() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut toolbar = CommandChromeToolbar::new().action(CommandChromeAction::new(
        "long-label",
        "長いコマンドラベル ".repeat(40),
    ));
    let mut output = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            max_texture_side: Some(1024),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            output = Some(adapter.show_toolbar(ui, &mut toolbar, &raster_style(), &paint_style()));
        },
    );
    let toolbar_result = output.expect("command chrome output");
    let uploaded = full_output
        .textures_delta
        .set
        .values()
        .flat_map(|deltas| deltas.iter().map(|delta| delta.image.resolution()))
        .collect::<Vec<_>>();
    full_output.textures_delta.clear();
    assert!(toolbar_result.is_ok());
    assert!(!uploaded.is_empty(), "command chrome emitted no textures");
    assert!(
        uploaded
            .iter()
            .all(|size| size.iter().all(|side| *side <= 1024)),
        "command chrome texture upload exceeded backend limit"
    );
}

#[test]
fn stale_open_dropdown_without_its_action_fails_closed_without_presentation() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let dropdown = CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary)
        .item(CommandChromeDropdownItem::new("item", "Item"));
    let mut toolbar = CommandChromeToolbar::new()
        .action(CommandChromeAction::new("menu", "Menu").dropdown(dropdown));
    let _ = toolbar.apply_action(CommandChromeToolbarAction::update_dropdown_layout(
        "menu",
        katana_ui_core::molecule::command_chrome::CommandChromeDropdownLayout::new(
            Rect::new(0, 0, 20, 20),
            Rect::new(0, 0, 200, 100),
            Size::new(80, 30),
        ),
    ));
    let _ = toolbar.apply_action(CommandChromeToolbarAction::activate("menu"));
    let mut value = serde_json::to_value(&toolbar).expect("toolbar serialization");
    value["actions"] = serde_json::json!([]);
    let mut toolbar: CommandChromeToolbar =
        serde_json::from_value(value).expect("stale open dropdown fixture");
    let mut output = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut toolbar,
        Vec::new(),
        &mut output,
    );
    let output = output
        .expect("toolbar output")
        .expect("stale dropdown fails closed");
    assert!(output.record.dropdown.is_none());
}

pub(super) fn paint_style() -> CommandChromePaintStyle {
    CommandChromePaintStyle {
        action_rgba: [32, 32, 32, 255],
        hovered_action_rgba: [56, 72, 96, 255],
        disabled_action_rgba: [24, 24, 24, 255],
    }
}

pub(super) fn run_frame(
    context: &egui::Context,
    adapter: &mut EguiCommandChromeAdapter,
    toolbar: &mut CommandChromeToolbar,
    events: Vec<egui::Event>,
    output: &mut Option<
        Result<
            katana_ui_core::egui::command_chrome::EguiCommandChromeOutput,
            katana_ui_core::egui::command_chrome::EguiCommandChromeError,
        >,
    >,
) -> egui::FullOutput {
    let mut full_output = run_frame_preserving_textures(context, adapter, toolbar, events, output);
    full_output.textures_delta.clear();
    full_output
}

pub(super) fn run_frame_preserving_textures(
    context: &egui::Context,
    adapter: &mut EguiCommandChromeAdapter,
    toolbar: &mut CommandChromeToolbar,
    events: Vec<egui::Event>,
    output: &mut Option<
        Result<
            katana_ui_core::egui::command_chrome::EguiCommandChromeOutput,
            katana_ui_core::egui::command_chrome::EguiCommandChromeError,
        >,
    >,
) -> egui::FullOutput {
    context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            *output = Some(adapter.show_toolbar(ui, toolbar, &raster_style(), &paint_style()));
        },
    )
}
