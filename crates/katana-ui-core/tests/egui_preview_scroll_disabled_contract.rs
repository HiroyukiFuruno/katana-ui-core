#![cfg(feature = "egui")]

use katana_ui_core::atom::TextArea;
use katana_ui_core::egui::text_command_surface::{
    EditorViewportProjectionLease, EguiTextCommandSurfaceHostProjectionEncoder,
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootFactory, TextCommandSurfaceStyle,
};
use katana_ui_core::render_model::{UiImageSurfaceProps, UiTextSpan};
use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

const ACCESSIBLE_SCROLL_STEP: f32 = 100.0;
const VIEWPORT: egui::Vec2 = egui::vec2(900.0, 600.0);

fn root() -> EguiTextCommandSurfaceHostRoot {
    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("preview-scroll-disabled").value("scroll contract"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    ));
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: None,
        text: TextSurfacePresentation::from_props(text.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(
        EguiTextCommandSurfaceHostProjectionEncoder::token(
            1,
            b"preview-scroll-disabled-contract",
            presentation,
            TextCommandSurfaceStyle::standard().expect("style"),
        )
        .expect("token"),
        |_| Ok(None),
    )
    .with_editor_viewport(
        EditorViewportProjectionLease::new(
            UiImageSurfaceProps::new("preview", 100, 1800, vec![255; 100 * 1800 * 4])
                .expect("image")
                .accessibility_label("scrollable preview"),
        )
        .with_scrollable_preview(50),
    );
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .expect("retained root")
}

fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    enabled: bool,
    events: Vec<egui::Event>,
) -> (
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    egui::FullOutput,
) {
    context.enable_accesskit();
    let mut record = None;
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
            events,
            ..Default::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    record = Some(root.show(ui).expect("root frame"));
                });
            });
        },
    );
    full.textures_delta.clear();
    (record.expect("frame"), full)
}

fn node(full: &egui::FullOutput, label: &str) -> egui::accesskit::NodeId {
    full.platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.label() == Some(label)).then_some(*id))
        })
        .expect("current preview node")
}

fn accesskit(node: egui::accesskit::NodeId, action: egui::accesskit::Action) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action,
        target_node: node,
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    })
}

fn wheel() -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(egui::pos2(700.0, 300.0)),
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            delta: egui::vec2(0.0, -160.0),
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

#[test]
fn disabled_parent_rejects_preview_scroll_and_back_to_top_accesskit_clicks() {
    let mut root = root();
    let context = egui::Context::default();
    let (initial, initial_full) = frame(&context, &mut root, true, Vec::new());
    assert_eq!(initial.preview_scroll_offset(), Some(0.0));
    let scroll = node(&initial_full, "Preview scroll");

    let (disabled_scroll, disabled_full) = frame(
        &context,
        &mut root,
        false,
        vec![accesskit(scroll, egui::accesskit::Action::ScrollDown)],
    );
    assert_eq!(disabled_scroll.preview_scroll_offset(), Some(0.0));
    let disabled_node = disabled_full
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(_, node)| (node.label() == Some("Preview scroll")).then_some(node))
        })
        .expect("disabled preview scroll node");
    assert!(disabled_node.is_disabled());
    assert!(!disabled_node.supports_action(egui::accesskit::Action::ScrollDown));
    let (disabled_wheel, _) = frame(&context, &mut root, false, wheel());
    assert_eq!(disabled_wheel.preview_scroll_offset(), Some(0.0));

    let (_, reenabled_full) = frame(&context, &mut root, true, Vec::new());
    let (scrolled, _) = frame(
        &context,
        &mut root,
        true,
        vec![accesskit(
            node(&reenabled_full, "Preview scroll"),
            egui::accesskit::Action::ScrollDown,
        )],
    );
    assert_eq!(
        scrolled.preview_scroll_offset(),
        Some(ACCESSIBLE_SCROLL_STEP)
    );

    let (at_top, top_full) = frame(&context, &mut root, true, wheel());
    assert_eq!(at_top.preview_scroll_offset(), Some(260.0));
    let top = node(&top_full, "先頭へ戻る");
    let (disabled_top, _) = frame(
        &context,
        &mut root,
        false,
        vec![accesskit(top, egui::accesskit::Action::Click)],
    );
    assert_eq!(disabled_top.preview_scroll_offset(), Some(260.0));

    let (_, reenabled_full) = frame(&context, &mut root, true, Vec::new());
    let (reset, _) = frame(
        &context,
        &mut root,
        true,
        vec![accesskit(
            node(&reenabled_full, "先頭へ戻る"),
            egui::accesskit::Action::Click,
        )],
    );
    assert_eq!(reset.preview_scroll_offset(), Some(0.0));
}
