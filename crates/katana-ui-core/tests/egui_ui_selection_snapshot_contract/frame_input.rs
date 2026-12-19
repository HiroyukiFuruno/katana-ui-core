use super::*;

pub(super) fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    key: Option<egui::Key>,
) -> EguiTextCommandSurfaceHostRootFrame {
    let events = key
        .map(|key| {
            [true, false]
                .map(|pressed| egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                })
                .to_vec()
        })
        .unwrap_or_default();
    frame_with_events(context, root, events)
}

pub(super) fn frame_with_events(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> EguiTextCommandSurfaceHostRootFrame {
    input_frame(context, root, events, false)
}

pub(super) fn input_frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
    discard: bool,
) -> EguiTextCommandSurfaceHostRootFrame {
    let mut result = None;
    let mut passes = 0;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 360.0),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            result = Some(root.show(ui).expect("show"));
            passes += 1;
            if discard && ui.ctx().current_pass_index() == 0 {
                ui.ctx()
                    .request_discard("discard after ordered history input");
            }
        },
    );
    if discard {
        assert_eq!(passes, 2);
    }
    output.textures_delta.clear();
    result.expect("frame")
}

pub(super) fn assert_ordered_history_input(
    operation: TextSurfaceHistoryOperation,
    shift: bool,
    prefix: &str,
    discard: bool,
) {
    let context = egui::Context::default();
    let (mut root, routed) = fixture("restored", 0);
    for _ in 0..3 {
        frame(&context, &mut root, None);
    }
    let restored_selection = root
        .ui_selection_before_input()
        .snapshot()
        .expect("initial selection")
        .clone();
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("snapshot-contract").value("restored"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 640, 360),
    ));
    let response = KucOrderedHistoryResponse::new(
        TextSurfacePresentation::from_props(surface.props()),
        restored_selection.restore_request(),
    );
    let deliveries = Rc::new(RefCell::new(Vec::new()));
    let lease = selection_lease("base", 4, 2, Rc::clone(&routed));
    root.synchronize_with_lease(
        lease.with_ordered_history_port(Box::new(BoundaryHistoryPort {
            response: Some(response),
            deliveries: Rc::clone(&deliveries),
        })),
    )
    .expect("history lease");
    input_frame(
        &context,
        &mut root,
        vec![
            egui::Event::Text(prefix.into()),
            egui::Event::Key {
                key: egui::Key::Z,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers {
                    command: true,
                    shift,
                    ..egui::Modifiers::NONE
                },
            },
            egui::Event::Text("!".into()),
        ],
        discard,
    );
    let deliveries = deliveries.borrow();
    assert_eq!(deliveries.len(), 1);
    let delivery = &deliveries[0];
    assert_eq!(delivery.operation, operation);
    assert_ne!(delivery.selection, restored_selection);
    assert!(
        delivery
            .events
            .contains(&TextSurfaceEvent::TextArea(TextAreaEvent::Change(format!(
                "base{prefix}"
            ))))
    );
    let cursor = 4 + prefix.len();
    assert!(
        delivery
            .events
            .contains(&TextSurfaceEvent::SelectionChanged {
                selection_start: cursor,
                selection_end: cursor
            })
    );
    assert_eq!(
        routed.borrow().iter().rev().find_map(|event| match event {
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(value)) => Some(value.as_str()),
            _ => None,
        }),
        Some("!restored"),
    );
}
