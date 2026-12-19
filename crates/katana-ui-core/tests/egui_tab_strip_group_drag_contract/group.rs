use super::*;

pub(super) fn token(
    revision: u64,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfacePresentationToken {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("group-drag").value("host"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 1280, 720),
    ));
    EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"group-drag-host",
        EguiTextCommandSurfacePresentation {
            text_state_id: Some(UiStateId::new("group-drag-text")),
            text: TextSurfacePresentation::from_props(surface.props()),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        TextCommandSurfaceStyle::standard().unwrap(),
    )
    .unwrap()
}

pub(super) fn projection(
    revision: u64,
    order: &[TabStripGroupTarget],
    draggable: bool,
) -> TabStripProjection {
    order.iter().fold(
        TabStripProjection::new(revision, TabStripCorrelation::from_opaque_bytes(b"drag")),
        |projection, target| {
            let label = if target == &TabStripGroupTarget::from_opaque_bytes(b"group-a") {
                "Group A"
            } else {
                "Group B"
            };
            projection.group(
                TabStripGroupDescriptor::new(target.clone(), TabStripText::new(label))
                    .capabilities(
                        TabStripGroupCapabilities::new()
                            .collapsible(true)
                            .draggable(draggable && label == "Group A"),
                    ),
            )
        },
    )
}

pub(super) fn run_cancelled_group_drag(
    source_draggable: bool,
    escape: bool,
) -> (usize, bool, Vec<TabStripGroupTarget>) {
    let source = TabStripGroupTarget::from_opaque_bytes(b"group-a");
    let destination = TabStripGroupTarget::from_opaque_bytes(b"group-b");
    let order = Arc::new(Mutex::new(vec![source.clone(), destination.clone()]));
    let operations = Arc::new(Mutex::new(Vec::new()));
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(token(1), |_context| Ok(None))
        .with_tab_strip(
            TabStripProjectionLease::new(projection(
                1,
                &[source.clone(), destination.clone()],
                source_draggable,
            ))
            .with_proposal_port(RecordingPort {
                operations: Arc::clone(&operations),
                group_order: Arc::clone(&order),
            }),
        );
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .unwrap();
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = frame(&context, &mut root, Vec::new());
    let source_point = bounds(&initial, "Group A").center();
    let destination_point = bounds(&initial, "Group B").center();
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(source_point),
            egui::Event::PointerButton {
                pos: source_point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    if escape {
        frame(
            &context,
            &mut root,
            vec![
                egui::Event::PointerMoved(destination_point),
                egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    } else {
        frame(
            &context,
            &mut root,
            vec![egui::Event::PointerMoved(source_point)],
        );
        frame(
            &context,
            &mut root,
            vec![egui::Event::PointerButton {
                pos: source_point,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    }
    frame(&context, &mut root, Vec::new());
    let operations = operations.lock().unwrap();
    let cancelled = matches!(
        operations.as_slice(),
        [TabStripProposalOperation::CancelDrag]
    );
    (operations.len(), cancelled, order.lock().unwrap().clone())
}

#[test]
fn disabled_self_drop_and_escape_keep_group_order_unchanged() {
    let (disabled_operation_count, disabled_cancelled, disabled_order) =
        run_cancelled_group_drag(false, false);
    assert_eq!(disabled_operation_count, 1);
    let _ = disabled_cancelled;
    assert_eq!(
        disabled_order,
        vec![
            TabStripGroupTarget::from_opaque_bytes(b"group-a"),
            TabStripGroupTarget::from_opaque_bytes(b"group-b"),
        ]
    );

    let (self_drop_operation_count, self_drop_cancelled, self_drop_order) =
        run_cancelled_group_drag(true, false);
    assert_eq!(self_drop_operation_count, 1);
    let _ = self_drop_cancelled;
    assert_eq!(self_drop_order, disabled_order);

    let (escape_operation_count, escape_cancelled, escape_order) =
        run_cancelled_group_drag(true, true);
    assert_eq!(escape_operation_count, 0);
    assert!(!escape_cancelled);
    assert_eq!(escape_order, disabled_order);
}
