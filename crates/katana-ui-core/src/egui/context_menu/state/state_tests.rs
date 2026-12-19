use crate::molecule::selection::{
    ContextMenuAction, ContextMenuAnchor, ContextMenuSize, ContextMenuViewport,
};
use crate::render_model::UiRect;

#[test]
fn wheel_scroll_only_changes_offset_when_hovered_inside_bounds() {
    let context = egui::Context::default();
    let mut adapter = opened_adapter();
    let no_hover = wheel_scroll_offset(&context, &mut adapter, Vec::new());
    assert_eq!(0.0, no_hover);

    let with_hover = wheel_scroll_offset(
        &context,
        &mut adapter,
        vec![egui::Event::PointerMoved(egui::pos2(10.0, 10.0))],
    );
    assert!(with_hover > 0.0);
}

fn opened_adapter() -> super::EguiContextMenuAdapter {
    let mut adapter = crate::egui::context_menu::EguiContextMenuAdapter::new(
        crate::text_raster::PlatformTextRasterConfig::default(),
    )
    .expect("context menu adapter should initialize");
    adapter.apply_actions([ContextMenuAction::OpenWithLayout {
        anchor: ContextMenuAnchor::Pointer { x: 0, y: 0 },
        menu_size: ContextMenuSize::new(MENU_EXTENT, MENU_EXTENT),
        viewport: ContextMenuViewport::new(100, VIEWPORT_HEIGHT),
    }]);
    adapter
}

fn wheel_scroll_offset(
    context: &egui::Context,
    adapter: &mut super::EguiContextMenuAdapter,
    mut events: Vec<egui::Event>,
) -> f32 {
    events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, WHEEL_DELTA),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    let mut output = context.run_ui(
        egui::RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(100.0, VIEWPORT_HEIGHT_PX),
            )),
            ..Default::default()
        },
        |ui| {
            adapter.apply_wheel_scroll(
                ui,
                UiRect::new(0, 0, MENU_EXTENT, VIEWPORT_HEIGHT),
                CONTENT_HEIGHT,
            )
        },
    );
    output.textures_delta.clear();
    adapter.vertical_scroll_offset
}

#[test]
fn reveal_keyboard_highlight_keeps_offset_when_highlight_missing() {
    let mut adapter = crate::egui::context_menu::EguiContextMenuAdapter::new(
        crate::text_raster::PlatformTextRasterConfig::default(),
    )
    .expect("context menu adapter should initialize");
    adapter.reveal_keyboard_highlight(UiRect::new(0, 0, 100, 40), 120, 0);
    assert_eq!(0.0, adapter.vertical_scroll_offset);
}

const MENU_EXTENT: u32 = 80;
const VIEWPORT_HEIGHT: u32 = 40;
const WHEEL_DELTA: f32 = 20.0;
const VIEWPORT_HEIGHT_PX: f32 = 40.0;
const CONTENT_HEIGHT: u32 = 300;
