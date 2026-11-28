use super::super::command_chrome_fixture::{FRAME_HEIGHT, FRAME_WIDTH};
use super::super::text_surface_fixture::{
    paint_style as text_paint_style, raster_style as text_raster_style,
};
use super::{context_menu_paint_style, context_menu_raster_style};
use katana_ui_core::egui::context_menu::{EguiContextMenuAdapter, EguiContextMenuOutput};
use katana_ui_core::egui::text_surface::{
    EguiTextSurfaceAdapter, EguiTextSurfaceOutput, TextSurfaceContextTargetAnchor,
};
use katana_ui_core::render_model::UiRect;
use std::io;

const TEXT_TARGET_X: f32 = 940.0;
const TEXT_TARGET_Y: f32 = 260.0;

pub(super) fn pointer_anchor(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut katana_ui_core::text_surface::TextSurface,
) -> Result<TextSurfaceContextTargetAnchor, Box<dyn std::error::Error>> {
    let _ = run_text_frame(context, adapter, surface, Vec::new())?;
    for (button, pressed) in [
        (egui::PointerButton::Primary, true),
        (egui::PointerButton::Primary, false),
        (egui::PointerButton::Secondary, true),
    ] {
        discard_pointer_frame(context, adapter, surface, button, pressed)?;
    }
    let release_event = pointer_event(
        TEXT_TARGET_X,
        TEXT_TARGET_Y,
        egui::PointerButton::Secondary,
        false,
    );
    let output = run_text_frame(context, adapter, surface, vec![release_event])?;
    output.0.context_target.ok_or_else(|| {
        Box::new(io::Error::other(
            "actual secondary-click did not produce an anchor",
        )) as Box<dyn std::error::Error>
    })
}

fn discard_pointer_frame(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut katana_ui_core::text_surface::TextSurface,
    button: egui::PointerButton,
    pressed: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    run_text_frame(
        context,
        adapter,
        surface,
        vec![pointer_event(TEXT_TARGET_X, TEXT_TARGET_Y, button, pressed)],
    )
    .map(|_| ())
}

pub(super) fn run_text_frame(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut katana_ui_core::text_surface::TextSurface,
    events: Vec<egui::Event>,
) -> Result<(EguiTextSurfaceOutput, egui::FullOutput), Box<dyn std::error::Error>> {
    let mut output: Result<EguiTextSurfaceOutput, Box<dyn std::error::Error>> = Err(Box::new(
        io::Error::other("egui did not execute the TextSurface UI closure"),
    ));
    let mut full = context.run_ui(raw_input(events), |ui| {
        output = adapter
            .show(ui, surface, &text_raster_style(), &text_paint_style())
            .map_err(Into::into);
    });
    full.textures_delta.clear();
    Ok((output?, full))
}

pub(super) fn run_combined_frame(
    context: &egui::Context,
    text_adapter: &mut EguiTextSurfaceAdapter,
    text_surface: &mut katana_ui_core::text_surface::TextSurface,
    menu_adapter: &mut EguiContextMenuAdapter,
    events: Vec<egui::Event>,
) -> Result<
    (
        EguiTextSurfaceOutput,
        EguiContextMenuOutput,
        egui::FullOutput,
    ),
    Box<dyn std::error::Error>,
> {
    let mut output: Result<
        (EguiTextSurfaceOutput, EguiContextMenuOutput),
        Box<dyn std::error::Error>,
    > = Err(Box::new(io::Error::other(
        "egui did not execute the combined UI closure",
    )));
    let mut full = context.run_ui(raw_input(events), |ui| {
        let text = text_adapter.show(ui, text_surface, &text_raster_style(), &text_paint_style());
        let menu = menu_adapter.show(
            ui,
            &context_menu_raster_style(),
            &context_menu_paint_style(),
        );
        output = (|| -> Result<_, Box<dyn std::error::Error>> { Ok((text?, menu?)) })();
    });
    full.textures_delta.clear();
    let (text, menu) = output?;
    Ok((text, menu, full))
}

pub(super) fn pointer_from_bounds(bounds: UiRect, pressed: bool) -> egui::Event {
    pointer_event(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
        egui::PointerButton::Primary,
        pressed,
    )
}

pub(super) fn pointer_event(
    x: f32,
    y: f32,
    button: egui::PointerButton,
    pressed: bool,
) -> egui::Event {
    egui::Event::PointerButton {
        pos: egui::pos2(x, y),
        button,
        pressed,
        modifiers: egui::Modifiers::default(),
    }
}

pub(super) fn shift_f10_event() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::F10,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers {
            shift: true,
            ..egui::Modifiers::default()
        },
    }
}

pub(super) fn accesskit_context_event(root_id: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::ShowContextMenu,
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: root_id,
        data: None,
    })
}

#[cfg(test)]
#[path = "context_menu_surface_integration_events_tests.rs"]
mod context_menu_surface_integration_events_tests;

pub(super) fn escape_event() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::default(),
    }
}

fn raw_input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(FRAME_WIDTH, FRAME_HEIGHT),
        )),
        events,
        ..egui::RawInput::default()
    }
}
