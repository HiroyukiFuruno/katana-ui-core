use super::*;

pub(super) fn projection(revision: u64) -> EguiTextCommandSurfaceHostProjectionLease {
    projection_with_controls(revision, false)
}

pub(super) fn projection_with_controls(
    revision: u64,
    include_outline: bool,
) -> EguiTextCommandSurfaceHostProjectionLease {
    projection_with_input_observation(revision, include_outline, false, None)
}

pub(super) fn projection_with_input_observation(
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

pub(super) fn outline_operations() -> Vec<PreviewOperation> {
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

pub(super) fn wheel_at(point: egui::Pos2, delta: f32) -> Vec<egui::Event> {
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

pub(super) fn wheel(delta: f32) -> Vec<egui::Event> {
    wheel_at(egui::pos2(700.0, 300.0), delta)
}

pub(super) fn forward(frame: &EguiTextCommandSurfaceHostRootFrame) {
    frame
        .forward_events_once(&mut Forwarder)
        .expect("forward root events once");
}

pub(super) fn contains_document_scroll(events: &[TextSurfaceEvent]) -> bool {
    events
        .iter()
        .any(|event| matches!(event, TextSurfaceEvent::Scrolled { .. }))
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
