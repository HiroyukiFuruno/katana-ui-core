use super::*;

#[test]
fn failed_resolver_cannot_block_escape_or_outside_dismissal() {
    for outside in [false, true] {
        let context = egui::Context::default();
        let failed = Rc::new(std::cell::Cell::new(false));
        let calls = Rc::new(std::cell::Cell::new(0usize));
        let resolver_failed = Rc::clone(&failed);
        let resolver_calls = Rc::clone(&calls);
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease(
                1,
                move |_, enabled| {
                    resolver_calls.set(resolver_calls.get() + 1);
                    if resolver_failed.get() {
                        Err(KucContextMenuEnabledResolverError)
                    } else {
                        Ok(enabled)
                    }
                },
                Rc::new(RefCell::new(0)),
            ))
            .expect("root");
        let (initial, _) = frame(&context, &mut root, Vec::new()).expect("closed frame");
        let mut request = initial
            .interaction_locator()
            .request_context_open()
            .expect("open");
        let mut input = egui::RawInput::default();
        request.apply_to_raw_input_once(&mut input).expect("input");
        frame(&context, &mut root, input.events).expect("opened frame");
        frame(&context, &mut root, Vec::new()).expect("stable open frame");
        failed.set(true);
        assert!(matches!(
            frame(&context, &mut root, Vec::new()),
            Err(EguiTextCommandSurfaceRootFactoryError::ContextMenuEnabledResolver(_))
        ));
        let before_close = calls.get();
        let close_events = if outside {
            let position = egui::pos2(620.0, 340.0);
            vec![
                egui::Event::PointerMoved(position),
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ]
        } else {
            vec![key_event(egui::Key::Escape, true)]
        };
        let (closed, _) = frame(&context, &mut root, close_events)
            .expect("resolver failure must not trap an open menu");
        assert_eq!(calls.get(), before_close);
        assert!(
            closed
                .interaction_locator()
                .request(KucInteractionSelector::new(
                    "context.toggle",
                    KucInteractionActionClass::ContextMenuItem
                ))
                .is_err()
        );
        frame(&context, &mut root, Vec::new())
            .expect("closed frame must not query failed resolver");
        assert_eq!(calls.get(), before_close);
    }
}

#[test]
fn long_context_menu_labels_upload_only_backend_sized_tiles() {
    let mut long_presentation = presentation();
    long_presentation
        .context_menu
        .as_mut()
        .expect("context menu presentation")
        .items[0]
        .label = "長いメニュー ".repeat(40);
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease_for_target_with_presentation(
            1,
            b"long-context-menu",
            long_presentation,
            |_, enabled| Ok(enabled),
            Rc::new(RefCell::new(0)),
        ))
        .expect("root");
    let context = egui::Context::default();
    let (initial, mut initial_output) =
        frame_with_texture_limit(&context, &mut root, Vec::new(), 1024).expect("initial frame");
    initial_output.textures_delta.clear();
    let mut request = initial
        .interaction_locator()
        .request_context_open()
        .expect("context target");
    let mut input = egui::RawInput::default();
    request
        .apply_to_raw_input_once(&mut input)
        .expect("open input");
    let (_, mut output) =
        frame_with_texture_limit(&context, &mut root, input.events, 1024).expect("opened frame");
    let uploaded = output
        .textures_delta
        .set
        .values()
        .flat_map(|deltas| deltas.iter().map(|delta| delta.image.resolution()))
        .collect::<Vec<_>>();
    output.textures_delta.clear();
    assert!(!uploaded.is_empty(), "context menu emitted no textures");
    assert!(
        uploaded
            .iter()
            .all(|size| size.iter().all(|side| *side <= 1024)),
        "context-menu texture upload exceeded backend limit"
    );
}
