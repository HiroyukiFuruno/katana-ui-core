use super::*;

#[test]
fn mouse_input_port_covers_active_drag_resize_context_and_click_paths() {
    let frame = Canvas::new(SURFACE_SIZE.0, SURFACE_SIZE.1, 0);
    let held = FakeWindowInput {
        left_down: true,
        ..FakeWindowInput::default()
    };

    {
        let target = PanelScrollDragTarget::Vertical(PanelScrollRegion::Navigation);
        let mut state = StorybookWindowState {
            drag_scroll_target: Some(target),
            ..StorybookWindowState::default()
        };
        let mut left_was_down = true;
        let mut right_was_down = false;
        let _ = apply_mouse_click(
            &held,
            &mut state,
            &frame,
            &mut left_was_down,
            &mut right_was_down,
        );
    }

    let mut tabs = StorybookWindowState {
        selected_page: "tabs",
        tabs_drag_target: Some(TabsDragTarget {
            tab_id: "tab-a".to_string(),
            committed: false,
        }),
        ..StorybookWindowState::default()
    };
    let mut left_was_down = true;
    let mut right_was_down = false;
    let _ = apply_mouse_click(
        &held,
        &mut tabs,
        &frame,
        &mut left_was_down,
        &mut right_was_down,
    );

    let mut resizing = StorybookWindowState {
        selected_page: "text-area",
        text_area_resize_dragging: true,
        ..StorybookWindowState::default()
    };
    let _ = apply_mouse_click(
        &held,
        &mut resizing,
        &frame,
        &mut left_was_down,
        &mut right_was_down,
    );

    let mut context = StorybookWindowState::default();
    let mut left_was_down = false;
    let mut right_was_down = false;
    let _ = apply_mouse_click(
        &FakeWindowInput {
            right_down: true,
            ..FakeWindowInput::default()
        },
        &mut context,
        &frame,
        &mut left_was_down,
        &mut right_was_down,
    );

    let mut click = StorybookWindowState::default();
    let _ = apply_mouse_click(
        &held,
        &mut click,
        &frame,
        &mut left_was_down,
        &mut right_was_down,
    );
}

#[test]
fn mouse_input_port_starts_vertical_drag_resize_tabs_and_text_selection() {
    let frame = Canvas::new(SURFACE_SIZE.0, SURFACE_SIZE.1, 0);
    let vertical_thumb = panel_scrollbars::thumb_rect_for(
        PanelScrollRegion::Navigation,
        PanelScrollOffsets::default(),
    );
    let vertical = held_at(
        vertical_thumb.x + vertical_thumb.width / 2,
        vertical_thumb.y + vertical_thumb.height / 2,
    );
    let mut state = StorybookWindowState::default();
    assert!(press(&vertical, &mut state, &frame));
    assert_eq!(
        Some(PanelScrollDragTarget::Vertical(
            PanelScrollRegion::Navigation
        )),
        state.drag_scroll_target
    );

    let mut resize_state = StorybookWindowState {
        selected_page: "text-area",
        preset_index: 3,
        ..StorybookWindowState::default()
    };
    let resize_origin = preview_detail::component_action_hit_rect("text-area");
    let resize_grip = dedicated_dod_form_input_live::text_area_resize_grip_rect_for_instance(
        resize_origin.x,
        resize_origin.y,
        resize_state.preset_index,
        &resize_state.screen_state,
        super::super::super::component_instance_id_for_page(
            resize_state.selected_page,
            resize_state.selected_instance_id,
        ),
    )
    .kuc_expect("resize preset must expose a grip");
    let _ = press(
        &held_at(resize_grip.x + 1, resize_grip.y + 1),
        &mut resize_state,
        &frame,
    );
    assert!(resize_state.text_area_resize_dragging);

    let mut tabs_state = StorybookWindowState {
        selected_page: "tabs",
        ..StorybookWindowState::default()
    };
    let tabs_origin = preview_detail::component_action_hit_rect("tabs");
    let tab = dedicated_tabs::tab_rect_for_test(&tabs_state.screen_state.tabs, "readme.md")
        .kuc_expect("default tabs must include readme");
    assert!(press(
        &held_at(
            tabs_origin.x + tab.x + tab.width / 2,
            tabs_origin.y + tab.y + tab.height / 2,
        ),
        &mut tabs_state,
        &frame,
    ));
    assert!(tabs_state.tabs_drag_target.is_some());

    let mut text_frame = Canvas::new(SURFACE_SIZE.0, SURFACE_SIZE.1, 0);
    text_frame.record_text_run("selectable", 20, 20, 120, 24);
    let mut text_state = StorybookWindowState {
        selected_page: "text",
        ..StorybookWindowState::default()
    };
    assert!(press(&held_at(24, 24), &mut text_state, &text_frame,));
    assert_eq!(Some((24, 24)), text_state.text_selection_start);
}
