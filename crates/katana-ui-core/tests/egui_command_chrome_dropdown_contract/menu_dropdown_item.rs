use super::*;

#[test]
fn actual_egui_menu_only_dropdown_uses_platform_raster_accesskit_and_typed_item_event() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut toolbar = menu_only_toolbar();
    let initial = frame(&context, &mut adapter, &mut toolbar, Vec::new());
    assert!(initial.record.dropdown.is_none());

    let action_point = center(initial.record.actions[0].bounds);
    let _ = frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![pointer_button(action_point, true)],
    );
    let opened_frame = run_frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![pointer_button(action_point, false)],
    );
    let opened = expect_output(opened_frame.1);
    let dropdown = opened
        .record
        .dropdown
        .as_ref()
        .expect("menu-only action did not render a dropdown");
    assert_eq!("code-block", dropdown.action_id);
    assert_eq!(3, dropdown.items.len());
    assert!(dropdown.items[0].icon_raster_identity.is_some());
    assert!(
        dropdown.items[1]
            .label_raster_identity
            .starts_with("command-label:⭐️ Rust:")
    );
    assert!(opened.events.iter().any(|event| {
        matches!(
            event,
            CommandChromeToolbarEvent::DropdownOpened { action_id, .. }
                if action_id.as_str() == "code-block"
        )
    }));
    assert!(
        !opened
            .events
            .iter()
            .any(|event| { matches!(event, CommandChromeToolbarEvent::CommandActivated { .. }) })
    );
    assert_eq!(opened.record, opened.artifact.record);
    assert_eq!(opened.events, opened.artifact.events);
    assert!(contains_bounds(
        opened.artifact.paint_plan.surface_bounds,
        opened.record.bounds,
    ));
    assert!(contains_bounds(
        opened.artifact.paint_plan.surface_bounds,
        dropdown.bounds,
    ));
    let Some(update) = opened_frame.0.platform_output.accesskit_update else {
        panic!("the opened dropdown did not publish an AccessKit tree");
    };
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::Button && node.label() == Some("⭐️ Rust")
    }));

    let item_point = center(dropdown.items[2].bounds);
    let _ = frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![pointer_button(item_point, true)],
    );
    let selected = frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![pointer_button(item_point, false)],
    );
    assert!(
        selected
            .events
            .contains(&CommandChromeToolbarEvent::DropdownItemActivated {
                action_id: "code-block".into(),
                item_id: "markdown".into(),
            })
    );
    assert!(
        selected
            .events
            .contains(&CommandChromeToolbarEvent::DropdownClosed {
                action_id: "code-block".into(),
                reason: CommandChromeDropdownCloseReason::ItemActivated,
            })
    );
    assert!(
        frame(&context, &mut adapter, &mut toolbar, Vec::new())
            .record
            .dropdown
            .is_none()
    );
}

#[test]
fn disabled_dropdown_item_pointer_keeps_the_menu_open_without_activation() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut toolbar = menu_only_toolbar();
    let opened = open_dropdown(&context, &mut adapter, &mut toolbar);
    let disabled_item = opened
        .record
        .dropdown
        .as_ref()
        .and_then(|dropdown| dropdown.items.iter().find(|item| item.disabled))
        .expect("the fixture must expose a disabled dropdown item");

    let unchanged = frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![pointer_button(center(disabled_item.bounds), true)],
    );

    assert!(unchanged.record.dropdown.is_some());
    assert!(!unchanged.events.iter().any(|event| matches!(
        event,
        CommandChromeToolbarEvent::DropdownItemActivated { item_id, .. }
            if item_id.as_str() == "rust"
    )));
}

pub(super) fn menu_only_toolbar() -> CommandChromeToolbar {
    CommandChromeToolbar::new()
        .display_mode(CommandChromeDisplayMode::LabelOnly)
        .action(
            CommandChromeAction::new("code-block", "Code block").dropdown(
                CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary)
                    .item(CommandChromeDropdownItem::new("plain", "Plain Text").icon(
                        UiIconProps::new(
                            "<svg viewBox=\"0 0 8 8\"><path d=\"M1 1h6v6H1z\"/></svg>",
                        ),
                    ))
                    .item(CommandChromeDropdownItem::new("rust", "⭐️ Rust").disabled(true))
                    .item(CommandChromeDropdownItem::new("markdown", "Markdown")),
            ),
        )
}

pub(super) fn pointer_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    }
}
