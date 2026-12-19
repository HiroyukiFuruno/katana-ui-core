use super::{
    ComponentAction, HANDLE_WIDTH_PX, KEYBOARD_DELTA, MAX_PERCENT, MIN_PERCENT, RESET_PERCENT,
    RESIZE_PERCENT, SplitPaneResizeSource, StoryCatalog, StoryExample, UiAction, UiCallbackLog,
    UiStateId, atom, clamped_resize_logs, disabled_resize_logs, layout, resize_action_logs,
};

pub(in super::super) fn story() -> StoryExample {
    let mut split = split_pane_component();
    let target = split.state_id().clone();
    let logs = split_pane_logs(&mut split, target);
    StoryCatalog::interactive_story("split-pane", split_pane_preview(split), logs)
}

pub(super) fn split_pane_component() -> layout::SplitPane {
    layout::SplitPane::new()
        .axis(layout::SplitPaneAxis::Horizontal)
        .ratio_percent(RESET_PERCENT)
        .min_percent(MIN_PERCENT)
        .max_percent(MAX_PERCENT)
        .reset_percent(RESET_PERCENT)
        .handle_width_px(HANDLE_WIDTH_PX)
        .first(atom::Text::new(preset_label(
            "axis vertical",
            "axis=Vertical ratio_percent=50 min_percent=20 max_percent=80",
        )))
        .second(atom::Text::new(preset_label(
            "wide gap",
            "gap=12 handle_width_px=8 resize_mode=Drag",
        )))
}

pub(super) fn split_pane_preview(split: layout::SplitPane) -> layout::Column {
    preview_contract_details(preview_preset_details(layout::Column::new().child(split)))
}

pub(super) fn preview_contract_details(preview: layout::Column) -> layout::Column {
    preview
        .child(atom::Text::new(
            "settings: axis gap alignment overflow ratio_percent min_percent max_percent reset_percent handle_width_px resize_mode",
        ))
        .child(atom::Text::new(
            "state: ratio=50 dragging=false focused_handle=false last_event=RatioChanged",
        ))
        .child(atom::Text::new(
            "event: ResizeStarted RatioChanged ResizeEnded ResizeRejected",
        ))
        .child(atom::Text::new(
            "action: split_pane_set_ratio split_pane_resize_by split_pane_reset_ratio",
        ))
        .child(atom::Text::new(
            "quality: clamp event_order public_api_guard",
        ))
}

pub(super) fn preview_preset_details(preview: layout::Column) -> layout::Column {
    preview
        .child(atom::Text::new(preset_label(
            "center alignment",
            "alignment=Center children=2 nested=true",
        )))
        .child(atom::Text::new(preset_label(
            "overflow scroll",
            "overflow=Scroll children=2 nested=true",
        )))
        .child(atom::Text::new(preset_label(
            "ratio percent",
            "ratio_percent=64 min_percent=20 max_percent=80",
        )))
        .child(atom::Text::new(preset_label(
            "min percent clamp",
            "ratio_percent=8->20 min_percent=20 max_percent=80",
        )))
        .child(atom::Text::new(preset_label(
            "max percent clamp",
            "ratio_percent=92->80 min_percent=20 max_percent=80",
        )))
        .child(atom::Text::new(preset_label(
            "reset percent",
            "ratio_percent=64->50 reset_percent=50",
        )))
        .child(atom::Text::new(preset_label(
            "wide handle",
            "handle_width_px=10 hit_target=24",
        )))
        .child(atom::Text::new(preset_label(
            "keyboard resize mode",
            "resize_mode=KeyboardOnly ratio_percent=50->56",
        )))
}

pub(super) fn split_pane_logs(
    split: &mut layout::SplitPane,
    target: UiStateId,
) -> Vec<UiCallbackLog> {
    let mut logs = primary_resize_logs(split, &target);
    logs.extend(resize_action_logs(split, target.clone()));
    logs.extend(drag_transition_logs(&target));
    logs.extend(clamped_resize_logs(split, target.clone()));
    logs.extend(disabled_resize_logs());
    logs
}

pub(super) fn primary_resize_logs(
    split: &mut layout::SplitPane,
    target: &UiStateId,
) -> Vec<UiCallbackLog> {
    let mut logs = split
        .apply_action(&UiAction::split_pane_start_resize(target.clone()))
        .callback_log;
    logs.extend(
        split
            .apply_action(&UiAction::split_pane_set_ratio(
                target.clone(),
                RESIZE_PERCENT,
            ))
            .callback_log,
    );
    logs.extend(
        split
            .apply_action(&UiAction::split_pane_resize_by(
                target.clone(),
                KEYBOARD_DELTA,
                SplitPaneResizeSource::Keyboard,
            ))
            .callback_log,
    );
    logs.extend(
        split
            .apply_action(&UiAction::split_pane_reset_ratio(target.clone()))
            .callback_log,
    );
    logs.extend(
        split
            .apply_action(&UiAction::split_pane_end_resize(target.clone()))
            .callback_log,
    );
    logs
}

pub(super) fn drag_transition_logs(target: &UiStateId) -> [UiCallbackLog; 2] {
    [
        log(
            target.clone(),
            "split_pane_drag_start",
            "handle=idle ratio=50",
            "handle=dragging ratio=50",
        ),
        log(
            target.clone(),
            "split_pane_drag_end",
            "handle=dragging ratio=64",
            "handle=idle ratio=64",
        ),
    ]
}

pub(super) fn log(
    target: UiStateId,
    action: &'static str,
    before: &'static str,
    after: &'static str,
) -> UiCallbackLog {
    UiCallbackLog::new(target, action, before, after)
}

pub(super) fn preset_label(preset: &str, settings: &str) -> String {
    format!("{preset}: {settings}")
}
