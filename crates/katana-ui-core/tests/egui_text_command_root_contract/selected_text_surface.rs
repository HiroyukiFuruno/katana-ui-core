use super::*;

pub(super) fn selected_text_surface() -> TextSurface {
    let value = "選択範囲 ⭐️";
    let mut props = TextSurfaceProps::new(
        TextArea::new("root-floating-text")
            .stable_state_id("root-floating-text")
            .value(value),
        Vec::new(),
        TextSurfaceViewport::new(
            0,
            0,
            fixtures::FRAME_WIDTH as u32,
            fixtures::FRAME_HEIGHT as u32,
        ),
    )
    .adapter_measured_viewport();
    props.accessibility_label = "root floating text".to_owned();
    props.context_target_label = Some("root context target".to_owned());
    let mut presentation = TextSurfacePresentation::from_props(&props);
    presentation.selection_start = 0;
    presentation.selection_end = value.len();
    let mut surface = TextSurface::new(props);
    assert!(surface.synchronize_presentation(presentation));
    surface
}

#[test]
fn actual_root_locator_resolves_floating_and_context_targets_with_accesskit() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let floating_surface = EguiTextCommandSurface::new(selected_text_surface())
        .with_floating_toolbar(
            fixtures::floating_toolbar_fixture(),
            FloatingCommandToolbarVisibility::Visible,
        );
    let mut floating_root =
        EguiTextCommandSurfaceRoot::with_identity("contract.floating-root", floating_surface)
            .expect("root construction");
    let (floating_full, floating) = render_actual(&context, &mut floating_root, Vec::new());
    assert!(accesskit_has_label(&floating_full, "選択ツール ⭐️"));
    let mut floating_input = egui::RawInput::default();
    floating
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "floating-bold",
            KucInteractionActionClass::FloatingToolbar,
        ))
        .expect("floating action from actual frame")
        .apply_to_raw_input_once(&mut floating_input)
        .expect("floating request");
    let (floating_activated_full, floating_activated) =
        render_actual(&context, &mut floating_root, floating_input.events);
    assert!(accesskit_has_label(
        &floating_activated_full,
        "選択ツール ⭐️"
    ));
    assert!(
        floating_activated
            .events()
            .forward_once(&mut RecordingForwarder {
                calls: 0,
                transport: None,
            })
            .is_ok()
    );

    let menu = ContextMenuPresentation {
        visible: true,
        items: vec![
            ContextMenuPresentationItem::action("context-format", "整形 ⭐️"),
            ContextMenuPresentationItem {
                id: "context-disabled".to_owned(),
                label: "利用不可".to_owned(),
                accessibility_label: "利用不可".to_owned(),
                icon: None,
                enabled: false,
                checked: false,
                kind: ContextMenuItemKind::Action,
                children: Vec::new(),
            },
        ],
    };
    let context_surface =
        EguiTextCommandSurface::new(selected_text_surface()).with_context_menu(menu);
    let mut context_root =
        EguiTextCommandSurfaceRoot::with_identity("contract.context-root", context_surface)
            .expect("root construction");
    let (context_initial_full, context_initial) =
        render_actual(&context, &mut context_root, Vec::new());
    let mut context_open_input = egui::RawInput::default();
    let mut context_open_request = context_initial
        .interaction_locator()
        .request_context_open()
        .expect("current TextSurface response provides context opener");
    assert_eq!(
        format!("{context_open_request:?}"),
        "KucOpaqueInteractionRequest(..)"
    );
    context_open_request
        .apply_to_raw_input_once(&mut context_open_input)
        .expect("context opener request");
    assert_eq!(context_open_input.events.len(), 3);
    assert!(matches!(
        context_open_input.events[1],
        egui::Event::PointerButton {
            button: egui::PointerButton::Secondary,
            pressed: true,
            ..
        }
    ));
    assert!(matches!(
        context_open_input.events[2],
        egui::Event::PointerButton {
            button: egui::PointerButton::Secondary,
            pressed: false,
            ..
        }
    ));
    let before_replay = raw_input_snapshot(&context_open_input);
    assert_eq!(
        context_open_request.apply_to_raw_input_once(&mut context_open_input),
        Err(KucInteractionRequestError::AlreadyQueued)
    );
    assert_eq!(raw_input_snapshot(&context_open_input), before_replay);
    let (context_open_full, context_open) =
        render_actual(&context, &mut context_root, context_open_input.events);
    assert!(accesskit_has_label(
        &context_initial_full,
        "root context target"
    ));
    assert!(accesskit_has_label(&context_open_full, "整形 ⭐️"));
    let mut context_input = egui::RawInput::default();
    context_open
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "context-format",
            KucInteractionActionClass::ContextMenuItem,
        ))
        .expect("context action from actual frame")
        .apply_to_raw_input_once(&mut context_input)
        .expect("context request");
    let (_, context_selected) = render_actual(&context, &mut context_root, context_input.events);
    assert!(
        context_selected
            .events()
            .forward_once(&mut RecordingForwarder {
                calls: 0,
                transport: None,
            })
            .is_ok()
    );
}
