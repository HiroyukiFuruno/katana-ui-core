use super::*;

#[test]
fn floating_toolbar_fails_closed_when_a_dropdown_item_icon_is_invalid() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let toolbar = CommandChromeToolbar::new().action(
        CommandChromeAction::new("menu", "Menu").dropdown(
            CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary).item(
                CommandChromeDropdownItem::new("invalid", "Invalid")
                    .icon(UiIconProps::new("not-an-svg")),
            ),
        ),
    );
    let mut floating = FloatingCommandToolbar::new(
        toolbar,
        FloatingCommandToolbarLayout::new(
            Rect::new(32, 32, 8, 8),
            Size::new(160, 48),
            Rect::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
        ),
    );
    let _ = floating.apply_action(FloatingCommandToolbarAction::Open);
    let mut output = None;

    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        Vec::new(),
        &mut output,
    );

    assert!(output.is_some_and(|result| result.is_err()));
}

#[test]
fn inconsistent_open_projection_without_bounds_fails_closed() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut floating = floating(false);
    let _ = floating.apply_action(FloatingCommandToolbarAction::Open);
    let mut measured = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        Vec::new(),
        &mut measured,
    );
    assert!(expect_output(measured).record.is_some());

    let mut serialized = serde_json::to_value(&floating).expect("serialize floating projection");
    serialized["bounds"] = serde_json::Value::Null;
    let mut inconsistent: FloatingCommandToolbar =
        serde_json::from_value(serialized).expect("deserialize inconsistent projection fixture");
    let mut output = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut inconsistent,
        Vec::new(),
        &mut output,
    );
    let output = expect_output(output);
    assert!(output.record.is_none());
    assert!(output.events.is_empty());
    assert!(output.artifact.is_none());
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
    floating: &mut FloatingCommandToolbar,
    events: Vec<egui::Event>,
    output: &mut Option<
        Result<
            EguiCommandChromeFloatingOutput,
            katana_ui_core::egui::command_chrome::EguiCommandChromeError,
        >,
    >,
) -> egui::FullOutput {
    let mut full_output = run_frame_preserving_textures(context, adapter, floating, events, output);
    full_output.textures_delta.clear();
    full_output
}

pub(super) fn run_frame_preserving_textures(
    context: &egui::Context,
    adapter: &mut EguiCommandChromeAdapter,
    floating: &mut FloatingCommandToolbar,
    events: Vec<egui::Event>,
    output: &mut Option<
        Result<
            EguiCommandChromeFloatingOutput,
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
            *output =
                Some(adapter.show_floating_toolbar(ui, floating, &raster_style(), &paint_style()));
        },
    )
}

pub(super) fn plan_has_fill(
    artifact: &EguiCommandChromeFloatingArtifactFrame,
    layer: EguiCommandChromeDrawLayer,
    bounds: katana_ui_core::render_model::UiRect,
) -> bool {
    artifact.paint_plan.operations.iter().any(|operation| {
        operation.layer == layer && plan_operation_fill_bounds(&operation.kind) == Some(bounds)
    })
}

pub(super) fn plan_fill_bounds(
    artifact: &EguiCommandChromeFloatingArtifactFrame,
    layer: EguiCommandChromeDrawLayer,
) -> Option<katana_ui_core::render_model::UiRect> {
    artifact
        .paint_plan
        .operations
        .iter()
        .find(|operation| operation.layer == layer)
        .and_then(|operation| plan_operation_fill_bounds(&operation.kind))
}

pub(super) fn plan_operation_fill_bounds(
    kind: &CommandChromePaintOperationKind,
) -> Option<katana_ui_core::render_model::UiRect> {
    match kind {
        CommandChromePaintOperationKind::Fill { bounds, .. }
        | CommandChromePaintOperationKind::RoundedFill { bounds, .. } => Some(*bounds),
        CommandChromePaintOperationKind::Texture { .. } => None,
    }
}
