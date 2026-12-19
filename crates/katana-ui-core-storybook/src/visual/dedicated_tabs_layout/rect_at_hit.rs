use super::{
    LayoutRect, STRIP_LEADING_INSET, STRIP_X, TAB_CLOSE_AREA, TAB_GAP, TAB_HEIGHT, TabsLayoutItem,
    TabsScreenState, dedicated_tabs_scroll, push_grouped_tabs, push_tab, push_ungrouped_tabs,
    push_unknown_group_tabs,
};

pub(in super::super) fn layout_items<'a>(
    origin_x: usize,
    origin_y: usize,
    state: &'a TabsScreenState,
) -> Vec<TabsLayoutItem<'a>> {
    let mut items = Vec::new();
    let scroll_x = dedicated_tabs_scroll::scroll_x(state) as isize;
    let mut cursor_x = (origin_x + STRIP_X + STRIP_LEADING_INSET) as isize - scroll_x;
    push_pinned_tabs(&mut items, state, &mut cursor_x, origin_x, origin_y);
    push_grouped_tabs(&mut items, state, &mut cursor_x, origin_x, origin_y);
    push_unknown_group_tabs(&mut items, state, &mut cursor_x, origin_x, origin_y);
    push_ungrouped_tabs(&mut items, state, &mut cursor_x, origin_x, origin_y);
    items
}

pub(in super::super) fn tab_hit_at(
    origin_x: usize,
    origin_y: usize,
    x: usize,
    y: usize,
    state: &TabsScreenState,
) -> Option<(String, LayoutRect)> {
    for item in layout_items(origin_x, origin_y, state) {
        if let TabsLayoutItem::Tab { tab, rect } = item
            && rect.contains(x, y)
        {
            return Some((tab.id.clone(), rect));
        }
    }
    None
}

pub(in super::super) fn group_hit_at(
    origin_x: usize,
    origin_y: usize,
    x: usize,
    y: usize,
    state: &TabsScreenState,
) -> Option<(String, LayoutRect)> {
    for item in layout_items(origin_x, origin_y, state) {
        if let TabsLayoutItem::GroupHeader { group, rect, .. } = item
            && rect.contains(x, y)
        {
            return Some((group.id.clone(), rect));
        }
    }
    None
}

pub(in super::super) fn pin_icon_hit_at(
    origin_x: usize,
    origin_y: usize,
    x: usize,
    y: usize,
    state: &TabsScreenState,
) -> Option<String> {
    for item in layout_items(origin_x, origin_y, state) {
        if let TabsLayoutItem::Tab { tab, rect } = item
            && tab.pinned
            && pin_icon_rect(rect).contains(x, y)
        {
            return Some(tab.id.clone());
        }
    }
    None
}

#[cfg(test)]
pub(in super::super) fn tab_rect_for_id(
    origin_x: usize,
    origin_y: usize,
    state: &TabsScreenState,
    tab_id: &str,
) -> Option<LayoutRect> {
    for item in layout_items(origin_x, origin_y, state) {
        if let TabsLayoutItem::Tab { tab, rect } = item
            && tab.id == tab_id
        {
            return Some(rect);
        }
    }
    None
}

#[cfg(test)]
pub(in super::super) fn group_rect_for_id(
    origin_x: usize,
    origin_y: usize,
    state: &TabsScreenState,
    group_id: &str,
) -> Option<LayoutRect> {
    for item in layout_items(origin_x, origin_y, state) {
        if let TabsLayoutItem::GroupHeader { group, rect, .. } = item
            && group.id == group_id
        {
            return Some(rect);
        }
    }
    None
}

#[cfg(test)]
pub(in super::super) fn pin_icon_rect_for_id(
    origin_x: usize,
    origin_y: usize,
    state: &TabsScreenState,
    tab_id: &str,
) -> Option<LayoutRect> {
    for item in layout_items(origin_x, origin_y, state) {
        if let TabsLayoutItem::Tab { tab, rect } = item
            && tab.id == tab_id
            && tab.pinned
        {
            return Some(pin_icon_rect(rect));
        }
    }
    None
}

pub(super) fn push_pinned_tabs<'a>(
    items: &mut Vec<TabsLayoutItem<'a>>,
    state: &'a TabsScreenState,
    cursor_x: &mut isize,
    origin_x: usize,
    origin_y: usize,
) {
    let start_x = *cursor_x;
    for tab in state.tabs.iter().filter(|tab| tab.pinned) {
        push_tab(items, tab, cursor_x, origin_x, origin_y);
    }
    if *cursor_x > start_x {
        *cursor_x += TAB_GAP as isize;
    }
}

pub(super) fn pin_icon_rect(tab_rect: LayoutRect) -> LayoutRect {
    LayoutRect::new(
        tab_rect.x + tab_rect.width.saturating_sub(TAB_CLOSE_AREA),
        tab_rect.y,
        TAB_CLOSE_AREA,
        TAB_HEIGHT,
    )
}

pub(super) fn has_visible_group_tabs(state: &TabsScreenState, group_id: &str) -> bool {
    state
        .tabs
        .iter()
        .any(|tab| !tab.pinned && tab.group_id.as_deref() == Some(group_id))
}
