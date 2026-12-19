use super::legacy_detail_core::{callback_actions, is_virtualized_page, virtualization_log_after};

use super::legacy_detail_settings_secondary as secondary;

use crate::catalog::StoryExample;

fn modal_overlay_settings_line(example: &StoryExample, marker: &str) -> String {
    let actions = callback_actions(example);
    format!(
        "{marker} settings: option=same_window_overlay=true backdrop_close=true escape_close=true focus_trap=true focus_return=trigger:open-overlay dismiss_disabled=true action={actions} event=OverlayBackdropClosed+OverlayEscaped+FocusTrapCycled+FocusReturned+DismissBlocked state=open->closed/open preset=overlay dialog/backdrop close/focus trap/dismiss disabled -> same_window_overlay=true"
    )
}

fn split_pane_settings_line(example: &StoryExample, marker: &str) -> String {
    let actions = callback_actions(example);
    format!(
        "{marker} settings: axis gap alignment overflow ratio_percent min_percent max_percent reset_percent handle_width_px resize_mode; axis=Horizontal/Vertical gap=0 alignment=Start overflow=Fit ratio_percent=50 min_percent=20 max_percent=80 reset_percent=50 handle_width_px=8 resize_mode=Drag+Keyboard children=2 nested=true callback_log={} actions={actions}; state: ratio=50 dragging=false focused_handle=false last_event=RatioChanged; event: ResizeStarted RatioChanged ResizeEnded ResizeRejected; action: split_pane_set_ratio split_pane_resize_by split_pane_reset_ratio; quality: clamp event_order public_api_guard -> axis=Vertical gap=12 alignment=Center overflow=Scroll ratio_percent=64 min_percent=24 max_percent=76 reset_percent=55 handle_width_px=10 resize_mode=Keyboard children=2 nested=true",
        example.callback_logs.len()
    )
}

fn text_area_settings_line(marker: &str) -> String {
    format!(
        "{marker} settings: submit/newline/tab/auto/wrap/resize/scroll/bars Enter,ShiftEnter,MoveFocus,true,Soft,false,false,false,false,false -> ModEnter,Enter,InsertTab,false,None,true,true,true,true,true"
    )
}

fn skeleton_cluster_settings_line(example: &StoryExample, marker: &str) -> String {
    let actions = callback_actions(example);
    format!(
        "{marker} settings: preset=ListRow children=2 live_region=Loading list loading reduced_motion=false callback_log={} actions={actions} -> preset=ImageCard children=3 live_region=Loading custom image card reduced_motion=true",
        example.callback_logs.len()
    )
}

fn command_palette_settings_line(example: &StoryExample, marker: &str) -> String {
    format!(
        "{marker} settings: query=open->theme highlight=0->2 row_count=5->50 provider_group=workspace/editor/app shortcut_display=visible/hidden disabled_reason=readonly virtualization enabled=true->false overscan=2->4 row_height_provider=Fixed->Variable visible_range={} -> query=theme highlight=2 row_count=50",
        virtualization_log_after(example)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::StoryCatalog;

    #[test]
    fn settings_lines_cover_every_catalog_page_adapter() {
        for example in StoryCatalog.examples() {
            let line = settings_line(
                &example,
                "marker",
                "fallback.option",
                "String",
                "before",
                "after",
            );
            assert!(line.starts_with("marker settings:"));
        }
    }
}

#[path = "legacy_detail_settings_primary/line_settings_card.rs"]
mod line_settings_card;
pub(super) use line_settings_card::settings_line;
