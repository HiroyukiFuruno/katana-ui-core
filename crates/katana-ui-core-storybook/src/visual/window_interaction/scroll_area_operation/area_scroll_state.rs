use super::{
    CONTENT_HEIGHT, CONTENT_WIDTH, ComponentAction, DRAG_DY, EDGE_THRESHOLD, KEYBOARD_DY,
    RESIZE_VIEWPORT_HEIGHT, STATE_ID, ScrollArea, ScrollAreaStoryAction, ScrollAreaStoryState,
    ScrollAreaStoryUpdate, ScrollAxis, StorybookWindowState, UiAction, UiScrollbarVisibility,
    UiStateId, VIEWPORT_HEIGHT, VIEWPORT_WIDTH, WHEEL_DY, dedicated_dod_layout_scroll_area,
    preview_detail,
};

impl Default for ScrollAreaStoryState {
    fn default() -> Self {
        Self {
            offset_x: 0,
            offset_y: 0,
            focused: false,
            hovered: false,
            dragging: false,
            resized: false,
            callback: "callback=idle",
        }
    }
}

impl ScrollAreaStoryState {
    pub(in crate::visual) fn apply_action(
        &mut self,
        action: ScrollAreaStoryAction,
    ) -> ScrollAreaStoryUpdate {
        match action {
            ScrollAreaStoryAction::Scroll => self.apply_scroll(),
            ScrollAreaStoryAction::Drag => self.apply_drag(),
            ScrollAreaStoryAction::Keyboard => self.apply_keyboard(),
            ScrollAreaStoryAction::Resize => self.apply_resize(),
            ScrollAreaStoryAction::Focus => self.apply_focus(),
            ScrollAreaStoryAction::Hover => self.apply_hover(),
        }
    }

    pub(super) fn apply_scroll(&mut self) -> ScrollAreaStoryUpdate {
        self.apply_core_scroll(
            UiAction::ScrollBy {
                target: state_id(),
                dx: 0,
                dy: WHEEL_DY,
            },
            "scroll_area_scroll",
            "scroll=48",
        )
    }
    pub(super) fn apply_drag(&mut self) -> ScrollAreaStoryUpdate {
        self.dragging = true;
        self.apply_core_scroll(
            UiAction::ScrollBy {
                target: state_id(),
                dx: 0,
                dy: DRAG_DY,
            },
            "scroll_area_drag_thumb",
            "drag=72",
        )
    }
    pub(super) fn apply_keyboard(&mut self) -> ScrollAreaStoryUpdate {
        if !self.focused {
            return ScrollAreaStoryUpdate::new(
                "scroll_area_keyboard_without_focus",
                "scroll_area_keyboard_ignored",
                "focused=false",
            );
        }
        self.apply_core_scroll(
            UiAction::ScrollBy {
                target: state_id(),
                dx: 0,
                dy: KEYBOARD_DY,
            },
            "scroll_area_keyboard_scroll",
            "keyboard=36",
        )
    }
    pub(super) fn apply_resize(&mut self) -> ScrollAreaStoryUpdate {
        self.resized = true;
        let mut area = scroll_area()
            .viewport(VIEWPORT_WIDTH, RESIZE_VIEWPORT_HEIGHT)
            .offset(self.offset_x, self.offset_y);
        let _ = area.apply_action(&UiAction::SetScrollbarVisibility {
            target: state_id(),
            visibility: UiScrollbarVisibility::Always,
        });
        self.offset_x = area.offset_x();
        self.offset_y = area.offset_y();
        self.callback = "callback=scroll_area";
        ScrollAreaStoryUpdate::new(
            "scrollbar_visibility_changed",
            "scroll_area_resized",
            "resize=viewport",
        )
    }
    pub(super) fn apply_focus(&mut self) -> ScrollAreaStoryUpdate {
        let _ = scroll_area().apply_action(&UiAction::focus(state_id()));
        self.focused = true;
        self.callback = "callback=focus";
        ScrollAreaStoryUpdate::new("scroll_area_focus", "focus", "focus=viewport")
    }
    pub(super) fn apply_hover(&mut self) -> ScrollAreaStoryUpdate {
        let _ = scroll_area().apply_action(&UiAction::hover(state_id(), true));
        self.hovered = true;
        self.callback = "callback=hover";
        ScrollAreaStoryUpdate::new("scroll_area_hover", "hover_start", "hover=viewport")
    }

    pub(in crate::visual) const fn offset_y(&self) -> u32 {
        self.offset_y
    }

    pub(in crate::visual) const fn focused(&self) -> bool {
        self.focused
    }

    pub(in crate::visual) const fn hovered(&self) -> bool {
        self.hovered
    }

    pub(in crate::visual) const fn dragging(&self) -> bool {
        self.dragging
    }

    pub(in crate::visual) const fn resized(&self) -> bool {
        self.resized
    }

    pub(in crate::visual) const fn callback(&self) -> &'static str {
        self.callback
    }

    pub(super) fn apply_core_scroll(
        &mut self,
        action: UiAction,
        action_label: &'static str,
        state_label: &'static str,
    ) -> ScrollAreaStoryUpdate {
        let mut area = scroll_area().offset(self.offset_x, self.offset_y);
        let _ = area.apply_action(&action);
        self.offset_x = area.offset_x();
        self.offset_y = area.offset_y();
        self.callback = "callback=scroll_area";
        ScrollAreaStoryUpdate::new(action_label, "scroll_area_scrolled", state_label)
    }
}

impl ScrollAreaStoryUpdate {
    pub(super) const fn new(
        action: &'static str,
        event: &'static str,
        state: &'static str,
    ) -> Self {
        Self {
            action,
            event,
            state,
        }
    }
}

pub(super) fn scroll_area() -> ScrollArea {
    ScrollArea::new()
        .stable_state_id(state_id())
        .axis(ScrollAxis::Both)
        .viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT)
        .content_extent(CONTENT_WIDTH, CONTENT_HEIGHT)
        .edge_threshold(EDGE_THRESHOLD)
}

pub(super) fn state_id() -> UiStateId {
    STATE_ID.into()
}

pub(in super::super) fn operation_at(
    state: &StorybookWindowState,
    x: usize,
    y: usize,
) -> Option<ScrollAreaStoryAction> {
    if state.selected_page != "scroll-area" {
        return None;
    }
    let origin = preview_detail::component_action_hit_rect(state.selected_page);
    if dedicated_dod_layout_scroll_area::resize_handle_rect(origin.x, origin.y).contains(x, y) {
        return Some(ScrollAreaStoryAction::Resize);
    }
    if dedicated_dod_layout_scroll_area::scrollbar_drag_rect(origin.x, origin.y).contains(x, y) {
        return Some(ScrollAreaStoryAction::Drag);
    }
    None
}
