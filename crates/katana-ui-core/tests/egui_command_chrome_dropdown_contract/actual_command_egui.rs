use super::*;

#[test]
fn actual_egui_dropdown_outside_pointer_closes_without_command_activation() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut toolbar = menu_only_toolbar();
    let opened = open_dropdown(&context, &mut adapter, &mut toolbar);
    assert!(opened.record.dropdown.is_some());

    let outside = frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![pointer_button(
            egui::pos2(SCREEN_WIDTH - 4.0, SCREEN_HEIGHT - 4.0),
            true,
        )],
    );

    assert!(
        outside
            .events
            .contains(&CommandChromeToolbarEvent::DropdownClosed {
                action_id: "code-block".into(),
                reason: CommandChromeDropdownCloseReason::OutsideClick,
            })
    );
    assert!(
        !outside
            .events
            .iter()
            .any(|event| { matches!(event, CommandChromeToolbarEvent::CommandActivated { .. }) })
    );
    assert!(
        frame(&context, &mut adapter, &mut toolbar, Vec::new())
            .record
            .dropdown
            .is_none()
    );
}

#[test]
fn actual_egui_split_secondary_keeps_primary_command_and_opens_the_generic_menu() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut toolbar = CommandChromeToolbar::new()
        .display_mode(CommandChromeDisplayMode::LabelOnly)
        .action(
            CommandChromeAction::new("insert", "Insert")
                .split(SplitAction::new(Default::default(), Default::default()))
                .dropdown(
                    CommandChromeDropdown::new(CommandChromeDropdownTrigger::SplitSecondary)
                        .item(CommandChromeDropdownItem::new("table", "Table")),
                ),
        );
    let initial = frame(&context, &mut adapter, &mut toolbar, Vec::new());
    let action = &initial.record.actions[0];
    let secondary = action
        .secondary_trigger_bounds
        .expect("split-secondary action did not expose a trigger rect");

    let primary_point = center(action.bounds);
    let _ = frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![pointer_button(primary_point, true)],
    );
    let primary_release = frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![pointer_button(primary_point, false)],
    );
    assert!(
        primary_release
            .events
            .contains(&CommandChromeToolbarEvent::CommandActivated {
                action_id: "insert".into(),
            })
    );

    let secondary_point = center(secondary);
    let _ = frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![pointer_button(secondary_point, true)],
    );
    let secondary_release = frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![pointer_button(secondary_point, false)],
    );
    assert!(secondary_release.record.dropdown.is_some());
    assert!(secondary_release.events.iter().any(|event| {
        matches!(
            event,
            CommandChromeToolbarEvent::DropdownOpened { action_id, .. }
                if action_id.as_str() == "insert"
        )
    }));
}

pub(super) fn paint_style() -> CommandChromePaintStyle {
    CommandChromePaintStyle {
        action_rgba: [32, 32, 32, 255],
        hovered_action_rgba: [56, 72, 96, 255],
        disabled_action_rgba: [24, 24, 24, 255],
    }
}

pub(super) fn expect_output(
    output: Option<
        Result<
            EguiCommandChromeOutput,
            katana_ui_core::egui::command_chrome::EguiCommandChromeError,
        >,
    >,
) -> EguiCommandChromeOutput {
    output
        .expect("the command chrome adapter did not produce a result")
        .expect("the command chrome adapter returned an error")
}

pub(super) fn center(bounds: katana_ui_core::render_model::UiRect) -> egui::Pos2 {
    egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    )
}

pub(super) fn contains_bounds(
    outer: katana_ui_core::render_model::UiRect,
    inner: katana_ui_core::render_model::UiRect,
) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.x.saturating_add_unsigned(inner.width)
            <= outer.x.saturating_add_unsigned(outer.width)
        && inner.y.saturating_add_unsigned(inner.height)
            <= outer.y.saturating_add_unsigned(outer.height)
}

pub(super) fn key_event(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::default(),
    }
}
