use super::*;

#[test]
fn rendered_storybook_text_runs_are_selectable_and_copyable() {
    let canvas = StorybookVisual.render_preset(DARK_THEME, PAGE, preset_index(), 0);
    let run = heading_text_run(&canvas);
    let rect = run.rect();
    let payload = copy_payload_for_selection(
        canvas.text_runs(),
        TextSelection::drag((rect.x, rect.y), (rect.right(), rect.bottom())),
    );

    assert!(payload.contains("Heading"));
}

#[test]
fn interactive_page_text_does_not_start_display_text_selection() {
    let canvas = StorybookVisual.render_preset(DARK_THEME, "checkbox", 0, 0);
    let run = canvas
        .text_runs()
        .iter()
        .find(|run| run.text().contains("Checkbox"))
        .kuc_expect("checkbox page renders label text");
    let rect = run.rect();
    let mut state = StorybookWindowState {
        selected_page: "checkbox",
        ..StorybookWindowState::default()
    };

    assert!(!apply_text_selection_drag_for_audit(
        &mut state,
        &canvas,
        (rect.x, rect.y),
        (rect.right(), rect.bottom())
    ));
    assert_eq!(None, state.text_selection_start);
    assert_eq!(None, state.text_selection_end);
    assert_eq!("none", state.screen_state.last_action);
}

#[test]
fn storybook_host_copies_selected_text_runs_to_clipboard_payload() {
    let canvas = StorybookVisual.render_preset(DARK_THEME, PAGE, preset_index(), 0);
    let rect = heading_text_run(&canvas).rect();
    let mut state = StorybookWindowState {
        text_selection_start: Some((rect.x, rect.y)),
        text_selection_end: Some((rect.right(), rect.bottom())),
        ..StorybookWindowState::default()
    };

    assert!(copy_selected_text_to_clipboard_for_frame(
        &mut state, &canvas
    ));
    assert!(state.clipboard_text.contains("Heading"));
}

#[test]
fn storybook_window_drag_selection_updates_state_and_copy_payload() {
    let canvas = StorybookVisual.render_preset(DARK_THEME, PAGE, preset_index(), 0);
    let rect = heading_text_run(&canvas).rect();
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };

    assert!(apply_text_selection_drag_for_audit(
        &mut state,
        &canvas,
        (rect.x, rect.y),
        (rect.right(), rect.bottom())
    ));
    assert_eq!(Some((rect.x, rect.y)), state.text_selection_start);
    assert_eq!(
        Some((rect.right(), rect.bottom())),
        state.text_selection_end
    );

    assert!(apply_text_copy_shortcut_for_audit(&mut state, &canvas));
    assert!(state.clipboard_text.contains("Heading"));
}

#[test]
fn storybook_window_single_text_press_does_not_create_selection_or_copy_payload() {
    let canvas = StorybookVisual.render_preset(DARK_THEME, PAGE, preset_index(), 0);
    let rect = heading_text_run(&canvas).rect();
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };

    assert!(apply_text_selection_press_for_test(
        &mut state, &canvas, rect.x, rect.y
    ));

    assert_eq!(Some((rect.x, rect.y)), state.text_selection_start);
    assert_eq!(None, state.text_selection_end);
    assert_eq!("none", state.screen_state.last_action);
    assert!(!copy_selected_text_to_clipboard_for_frame(
        &mut state, &canvas
    ));
}

#[test]
fn storybook_window_zero_distance_drag_does_not_create_selection_or_copy_payload() {
    let canvas = StorybookVisual.render_preset(DARK_THEME, PAGE, preset_index(), 0);
    let rect = heading_text_run(&canvas).rect();
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };

    assert!(!apply_text_selection_drag_for_audit(
        &mut state,
        &canvas,
        (rect.x, rect.y),
        (rect.x, rect.y)
    ));

    assert_eq!(Some((rect.x, rect.y)), state.text_selection_start);
    assert_eq!(None, state.text_selection_end);
    assert_eq!("none", state.screen_state.last_action);
    assert!(!copy_selected_text_to_clipboard_for_frame(
        &mut state, &canvas
    ));
}

pub(super) fn heading_text_run(
    canvas: &super::super::Canvas,
) -> &super::super::text_selection::SelectableTextRun {
    canvas
        .text_runs()
        .iter()
        .find(|run| run.text().contains("Heading"))
        .kuc_expect("rendered Storybook text must expose selectable text runs")
}

pub(super) fn preset_index() -> usize {
    StoryPresetLabels::for_page(PAGE)
        .iter()
        .position(|it| *it == ROLE_GRID_PRESET)
        .kuc_expect("text preset label must exist")
}
