#![cfg(feature = "egui")]
use katana_ui_core::egui::text_command_surface::{
    EditorViewportProjectionLease, EguiTextCommandSurfaceHostProjectionEncoder,
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfaceHostRootFrame, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootEventTransport, EguiTextCommandSurfaceRootFactory,
    KucRootEventBatchContext, KucRootEventBatchForwarder, NavigationActionPort, NavigationEntry,
    NavigationPortError, NavigationTarget, PreviewControlsProjectionLease, PreviewOperation,
    TextCommandSurfaceStyle,
};
use katana_ui_core::{
    atom::TextArea,
    render_model::{UiImageSurfaceProps, UiTextSpan},
    text_surface::{
        TextSurface, TextSurfaceEvent, TextSurfaceFocusRequest, TextSurfaceFocusRequestToken,
        TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
    },
};
use std::{cell::RefCell, rc::Rc};

fn projection(revision: u64) -> EguiTextCommandSurfaceHostProjectionLease {
    projection_with_controls(revision, false)
}

fn projection_with_controls(
    revision: u64,
    include_outline: bool,
) -> EguiTextCommandSurfaceHostProjectionLease {
    projection_with_input_observation(revision, include_outline, false, None)
}

fn projection_with_input_observation(
    revision: u64,
    include_outline: bool,
    request_document_focus: bool,
    text_events: Option<Rc<RefCell<Vec<TextSurfaceEvent>>>>,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("editor").value(if request_document_focus {
            (0..64)
                .map(|line| format!("document line {line}"))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            "日本語 body".to_owned()
        }),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    ));
    let mut text = TextSurfacePresentation::from_props(text.props());
    if request_document_focus {
        text.focus_request = Some(TextSurfaceFocusRequest::new(
            TextSurfaceFocusRequestToken::new("preview-wheel-document-focus"),
            true,
        ));
    }
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: None,
        text,
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    let viewport = EditorViewportProjectionLease::new(
        UiImageSurfaceProps::new("preview", 100, 1800, vec![255; 100 * 1800 * 4])
            .expect("image")
            .accessibility_label("scrollable preview"),
    )
    .with_scrollable_preview(50);
    let viewport = if include_outline {
        viewport.with_controls(PreviewControlsProjectionLease::new(
            outline_operations(),
            OutlinePort,
        ))
    } else {
        viewport
    };
    EguiTextCommandSurfaceHostProjectionLease::new(
        EguiTextCommandSurfaceHostProjectionEncoder::token(
            revision,
            b"preview-root",
            presentation,
            TextCommandSurfaceStyle::standard().expect("style"),
        )
        .expect("token"),
        move |batch: KucRootEventBatchContext| {
            if let Some(text_events) = &text_events {
                text_events
                    .borrow_mut()
                    .extend_from_slice(batch.text_events());
            }
            Ok(None)
        },
    )
    .with_editor_viewport(viewport)
}

struct Forwarder;

impl KucRootEventBatchForwarder for Forwarder {
    type Error = ();

    fn forward_root_event_batch(
        &mut self,
        _: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
}

struct OutlinePort;

impl NavigationActionPort for OutlinePort {
    fn activate(&mut self, _: NavigationTarget) -> Result<(), NavigationPortError> {
        Ok(())
    }
}

fn outline_operations() -> Vec<PreviewOperation> {
    let outline = (0..40)
        .map(|index| {
            NavigationEntry::new(
                format!("entry-{index}"),
                format!("entry {index}"),
                format!("outline entry {index}"),
            )
            .target(NavigationTarget::new(format!("target-{index}")))
        })
        .collect();
    vec![PreviewOperation::new("outline", "Outline", "show outline").outline(outline)]
}
fn frame(
    ctx: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> (EguiTextCommandSurfaceHostRootFrame, egui::FullOutput) {
    ctx.enable_accesskit();
    let mut output = None;
    let mut full = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 600.0),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            output = Some(root.show(ui).expect("root render"));
        },
    );
    full.textures_delta.clear();
    (output.expect("frame"), full)
}
fn wheel_at(point: egui::Pos2, delta: f32) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(point),
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            delta: egui::vec2(0.0, delta),
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn wheel(delta: f32) -> Vec<egui::Event> {
    wheel_at(egui::pos2(700.0, 300.0), delta)
}

fn forward(frame: &EguiTextCommandSurfaceHostRootFrame) {
    frame
        .forward_events_once(&mut Forwarder)
        .expect("forward root events once");
}

fn contains_document_scroll(events: &[TextSurfaceEvent]) -> bool {
    events
        .iter()
        .any(|event| matches!(event, TextSurfaceEvent::Scrolled { .. }))
}
fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

#[test]
fn published_root_preview_wheel_and_each_back_to_top_input_preserve_once_semantics() {
    for mode in ["pointer", "keyboard", "accesskit"] {
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(projection(1))
            .expect("root");
        let ctx = egui::Context::default();
        frame(&ctx, &mut root, vec![]);
        let (scrolled, full) = frame(&ctx, &mut root, wheel(-160.0));
        assert_eq!(scrolled.preview_scroll_offset(), Some(160.0));
        assert!(scrolled.preview_back_to_top_visible());
        let (node_id, node) = full
            .platform_output
            .accesskit_update
            .as_ref()
            .expect("AX")
            .nodes
            .iter()
            .find(|(_, node)| node.label() == Some("先頭へ戻る"))
            .expect("top action");
        let id = *node_id;
        let bounds = node.bounds().expect("bounds");
        root.synchronize_with_lease(projection(2))
            .expect("same image reproject");
        assert_eq!(
            frame(&ctx, &mut root, vec![]).0.preview_scroll_offset(),
            Some(160.0)
        );
        let events = match mode {
            "pointer" => {
                let point = egui::pos2(
                    (bounds.x0 + bounds.x1) as f32 / 2.0,
                    (bounds.y0 + bounds.y1) as f32 / 2.0,
                );
                frame(&ctx, &mut root, vec![egui::Event::PointerMoved(point)]);
                [true, false]
                    .map(|pressed| egui::Event::PointerButton {
                        pos: point,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    })
                    .to_vec()
            }
            "keyboard" => {
                for _ in 0..16 {
                    if ctx.memory(|memory| {
                        memory
                            .focused()
                            .is_some_and(|focused| focused.accesskit_id() == id)
                    }) {
                        break;
                    }
                    frame(&ctx, &mut root, vec![key(egui::Key::Tab)]);
                }
                assert!(ctx.memory(|memory| {
                    memory
                        .focused()
                        .is_some_and(|focused| focused.accesskit_id() == id)
                }));
                vec![key(egui::Key::Enter)]
            }
            _ => vec![egui::Event::AccessKitActionRequest(
                egui::accesskit::ActionRequest {
                    action: egui::accesskit::Action::Click,
                    target_node: id,
                    target_tree: egui::accesskit::TreeId::ROOT,
                    data: None,
                },
            )],
        };
        let result = frame(&ctx, &mut root, events).0;
        assert_eq!(result.preview_scroll_offset(), Some(0.0), "{mode}");
        assert!(!result.preview_back_to_top_visible());
        assert_eq!(
            frame(&ctx, &mut root, wheel(-160.0))
                .0
                .preview_scroll_offset(),
            Some(160.0)
        );
    }
}

const ACCESSIBLE_PREVIEW_SCROLL_STEP: f32 = 100.0;

#[test]
fn published_root_preview_accesskit_scrolls_down_and_up_once() {
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(projection(1))
        .expect("root");
    let context = egui::Context::default();
    let (initial, output) = frame(&context, &mut root, Vec::new());
    assert_eq!(initial.preview_scroll_offset(), Some(0.0));
    let node = preview_scroll_node(&output);
    let down = frame(
        &context,
        &mut root,
        vec![accesskit_scroll_event(
            node,
            egui::accesskit::Action::ScrollDown,
        )],
    )
    .0;
    assert_eq!(
        down.preview_scroll_offset(),
        Some(ACCESSIBLE_PREVIEW_SCROLL_STEP)
    );
    assert_eq!(
        frame(&context, &mut root, Vec::new())
            .0
            .preview_scroll_offset(),
        Some(ACCESSIBLE_PREVIEW_SCROLL_STEP)
    );
    root.synchronize_with_lease(projection(2))
        .expect("same image reproject");
    let up = frame(
        &context,
        &mut root,
        vec![accesskit_scroll_event(
            node,
            egui::accesskit::Action::ScrollUp,
        )],
    )
    .0;
    assert_eq!(up.preview_scroll_offset(), Some(0.0));
    assert_eq!(
        frame(&context, &mut root, Vec::new())
            .0
            .preview_scroll_offset(),
        Some(0.0)
    );
}

fn preview_scroll_node(output: &egui::FullOutput) -> egui::accesskit::NodeId {
    let (id, node) = output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AccessKit tree")
        .nodes
        .iter()
        .find(|(_, node)| {
            node.role() == egui::accesskit::Role::ScrollView
                && node.label() == Some("Preview scroll")
        })
        .expect("public preview scroll target");
    assert!(node.supports_action(egui::accesskit::Action::ScrollDown));
    assert!(node.supports_action(egui::accesskit::Action::ScrollUp));
    *id
}

fn accesskit_scroll_event(
    node: egui::accesskit::NodeId,
    action: egui::accesskit::Action,
) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action,
        target_node: node,
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    })
}

fn accesskit_click_event(node: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_node: node,
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    })
}

fn node_and_bounds(
    output: &egui::FullOutput,
    label: &str,
) -> (egui::accesskit::NodeId, egui::Rect) {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(id, node)| {
                (node.label() == Some(label)).then(|| {
                    node.bounds().map(|bounds| {
                        (
                            *id,
                            egui::Rect::from_min_max(
                                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                            ),
                        )
                    })
                })
            })
        })
        .flatten()
        .expect("AccessKit bounds")
}

#[test]
fn published_root_outline_wheel_does_not_scroll_the_underlying_preview() {
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(projection_with_controls(1, true))
        .expect("root");
    let context = egui::Context::default();
    let (_, controls) = frame(&context, &mut root, Vec::new());
    let (operation, operation_bounds) = node_and_bounds(&controls, "show outline");
    let _ = frame(&context, &mut root, vec![accesskit_click_event(operation)]);
    let outline_point = egui::pos2(
        operation_bounds.left() + 20.0,
        operation_bounds.bottom() + 50.0,
    );
    let (output, scrolled_outline) = frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(outline_point),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                delta: egui::vec2(0.0, -160.0),
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert_eq!(output.preview_scroll_offset(), Some(0.0));
    assert!(
        scrolled_outline
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| update
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some("outline entry 8")))
    );
}

#[test]
fn published_root_wheel_routes_only_to_the_hovered_document_or_preview() {
    let text_events = Rc::new(RefCell::new(Vec::new()));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(projection_with_input_observation(
            1,
            false,
            true,
            Some(text_events.clone()),
        ))
        .expect("root");
    let context = egui::Context::default();
    let _ = frame(&context, &mut root, Vec::new());
    let document_point = egui::pos2(200.0, 300.0);
    let preview_point = egui::pos2(700.0, 300.0);

    let (document_scrolled, _) = frame(&context, &mut root, wheel_at(document_point, -80.0));
    forward(&document_scrolled);
    assert!(contains_document_scroll(&text_events.borrow()));
    text_events.borrow_mut().clear();

    let (preview_scrolled, _) = frame(&context, &mut root, wheel_at(preview_point, -100.0));
    forward(&preview_scrolled);
    assert_eq!(preview_scrolled.preview_scroll_offset(), Some(100.0));
    assert!(
        !contains_document_scroll(&text_events.borrow()),
        "wheel over preview must not scroll the focused document"
    );

    let (document_rescrolled, _) = frame(&context, &mut root, wheel_at(document_point, -80.0));
    forward(&document_rescrolled);
    assert_eq!(document_rescrolled.preview_scroll_offset(), Some(100.0));
    assert!(contains_document_scroll(&text_events.borrow()));
}
