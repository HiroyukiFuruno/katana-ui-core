use super::super::dedicated_tabs;
use super::super::layout_metrics::LayoutRect;
use super::super::preview_detail;
use super::super::render;
use super::super::visual_interaction_test_support::{rect_pixel_diff, require_some};
use super::super::window_interaction::{apply_click, apply_context_click_for_test};
use super::{tab_order, tabs_state};

const CONTEXT_MENU_BODY_DIFF_THRESHOLD: usize = 80;

#[test]
fn tabs_right_click_opens_katana_tab_context_menu() -> Result<(), String> {
    let mut state = tabs_state();
    let component = preview_detail::component_action_hit_rect(super::PAGE);
    let scratch = require_some(
        dedicated_tabs::tab_rect_for_test(&state.screen_state.tabs, "scratch.md"),
        "scratch tab rect",
    )?;
    let before = render_tab_state(&state);

    assert!(apply_context_click_for_test(
        &mut state,
        component.x + scratch.x + 1,
        component.y + scratch.y + 1
    ));
    assert_context_menu_opened(&state);

    let labels = dedicated_tabs::context_menu_labels_for_test(&state.screen_state.tabs);
    let menu = require_some(
        dedicated_tabs::context_menu_rect_for_test(&state.screen_state.tabs),
        "context menu rect",
    )?;
    let after = render_tab_state(&state);
    assert!(
        rect_pixel_diff(
            LayoutRect::new(
                component.x + menu.x,
                component.y + menu.y,
                menu.width,
                menu.height
            ),
            &before,
            &after
        ) > CONTEXT_MENU_BODY_DIFF_THRESHOLD
    );
    let row_height = menu.height / labels.len();
    assert!(apply_click(
        &mut state,
        component.x + menu.x + 1,
        component.y + menu.y + row_height + 1
    ));
    assert_eq!("tab_context_close_others", state.screen_state.last_action);
    assert_eq!("closeable_tab_closed", state.screen_state.last_event);
    assert!(state.screen_state.tabs.context_menu.is_none());
    assert_eq!(vec!["readme.md", "scratch.md"], tab_order(&state));
    Ok(())
}

fn render_tab_state(
    state: &super::super::window_interaction::StorybookWindowState,
) -> super::super::Canvas {
    render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    )
}

fn assert_context_menu_opened(state: &super::super::window_interaction::StorybookWindowState) {
    assert_eq!("tab_context_menu", state.screen_state.last_action);
    assert_eq!(
        "closeable_tab_context_menu_opened",
        state.screen_state.last_event
    );
    assert_eq!("tabs.context_menu", state.screen_state.last_setting);
    assert_eq!(
        vec![
            "閉じる",
            "他のタブを閉じる",
            "すべて閉じる",
            "右側のタブを閉じる",
            "左側のタブを閉じる",
            "ピン留め",
            "グループに追加",
            "新しいグループを作成",
            "Docs",
        ],
        dedicated_tabs::context_menu_labels_for_test(&state.screen_state.tabs)
    );
}
