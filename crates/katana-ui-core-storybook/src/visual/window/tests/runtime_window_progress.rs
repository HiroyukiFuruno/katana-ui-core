use super::*;

#[test]
fn runtime_report_requires_state_overlay_and_modal_plan() {
    let report = StorybookVisual.runtime_report();

    assert!(report.state_reflected);
    assert!(report.overlay_rendered);
    assert!(report.modal_plan_same_display);
    assert!(report.modal_plan_frontmost);
}

#[test]
fn modal_window_run_reports_success_and_propagates_pair_errors() {
    let runtime = super::super::StorybookRuntimeReport {
        state_reflected: true,
        overlay_rendered: true,
        modal_plan_same_display: true,
        modal_plan_frontmost: true,
    };
    let report = finish_modal_window_run(Ok(()), 3, true, false, runtime)
        .kuc_expect("successful window pair should produce a run report");
    assert_eq!(3, report.frames);
    assert!(report.modal_window_opened);
    assert!(report.same_display);
    assert!(!report.frontmost);
    assert!(report.state_reflected);
    assert!(report.overlay_rendered);

    assert!(matches!(
        finish_modal_window_run(
            Err(minifb::Error::WindowCreate("test".to_string())),
            3,
            true,
            false,
            runtime,
        ),
        Err(super::super::StorybookVisualError::Window(_))
    ));
}

#[test]
fn main_window_is_created_with_logical_canvas_size() {
    let canvas = Canvas::new_scaled(1440, 920, 2.0, 0x111111);
    assert_eq!(1440, window_width_for_canvas(&canvas));
    assert_eq!(920, window_height_for_canvas(&canvas));
}

#[test]
fn render_frame_draws_text_selection_highlight() {
    let state = StorybookWindowState {
        selected_page: "text",
        ..StorybookWindowState::default()
    };
    let mut renderer = StorybookFrameRenderer::new();
    let base = render_frame_for_scale(&mut renderer, &state, 1.0);
    let run = base
        .text_runs()
        .iter()
        .find(|run| run.text().contains("Heading"))
        .kuc_expect("text story must expose Heading text run");
    let rect = run.rect();
    let selected_state = StorybookWindowState {
        text_selection_start: Some((rect.x, rect.y)),
        text_selection_end: Some((rect.right(), rect.bottom())),
        ..state
    };
    let selected = render_frame_for_scale(&mut renderer, &selected_state, 1.0);

    assert!(rect_pixel_diff(&base, &selected, rect.x, rect.y, rect.width, rect.height) > 0);
}

#[test]
fn progress_bar_window_runtime_tick_repaints_meter_body() {
    let mut state = window_state_for_selected_page("progress-bar");
    let mut renderer = StorybookFrameRenderer::new();
    let before = render_frame_for_scale(&mut renderer, &state, 1.0);

    for _ in 0..15 {
        assert!(!apply_runtime_tick(&mut state));
    }
    assert!(apply_runtime_tick(&mut state));

    let after = render_frame_for_scale(&mut renderer, &state, 1.0);
    assert_eq!("progress_tick", state.screen_state.last_action);
    assert_eq!("progress_changed", state.screen_state.last_event);
    assert!(rect_pixel_diff(&before, &after, 620, 330, 860, 300) > 0);
}

#[test]
fn progress_bar_window_runtime_tick_cycles_after_maximum() {
    let mut state = window_state_for_selected_page("progress-bar");
    let mut renderer = StorybookFrameRenderer::new();

    advance_progress_runtime_boundary(&mut state);
    advance_progress_runtime_boundary(&mut state);
    let at_max = render_frame_for_scale(&mut renderer, &state, 1.0);

    advance_progress_runtime_boundary(&mut state);
    let cycled = render_frame_for_scale(&mut renderer, &state, 1.0);

    assert_eq!(0, state.screen_state.progress_percent());
    assert_eq!("percent=0", state.screen_state.state_label);
    assert_eq!("progress_tick", state.screen_state.last_action);
    assert_eq!("progress_changed", state.screen_state.last_event);
    assert!(rect_pixel_diff(&at_max, &cycled, 620, 330, 860, 300) > 0);
}

#[test]
fn open_window_page_state_drives_progress_bar_runtime_tick() {
    let mut state = window_state_for_selected_page("progress-bar");

    assert_eq!("progress-bar", state.selected_page);
    advance_progress_runtime_boundary(&mut state);

    assert_eq!(82, state.screen_state.progress_percent());
    assert_eq!("progress_tick", state.screen_state.last_action);
    assert_eq!("progress_changed", state.screen_state.last_event);
}

#[test]
fn progress_bar_runtime_tick_starts_after_navigation_selection() {
    let mut state = StorybookWindowState::default();

    state.select_page("progress-bar");
    advance_progress_runtime_boundary(&mut state);

    assert_eq!("progress-bar", state.selected_page);
    assert_eq!(82, state.screen_state.progress_percent());
    assert_eq!("progress_tick", state.screen_state.last_action);
    assert_eq!("progress_changed", state.screen_state.last_event);
}

pub(super) fn advance_progress_runtime_boundary(state: &mut StorybookWindowState) {
    let reached = (0..16).any(|_| apply_runtime_tick(state));
    assert!(reached, "progress runtime tick boundary was not reached");
}

pub(super) fn rect_pixel_diff(
    before: &Canvas,
    after: &Canvas,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> usize {
    let mut diff = 0;
    for current_y in y..y.saturating_add(height) {
        for current_x in x..x.saturating_add(width) {
            let index = current_y * before.width() + current_x;
            if before.pixels()[index] != after.pixels()[index] {
                diff += 1;
            }
        }
    }
    diff
}
