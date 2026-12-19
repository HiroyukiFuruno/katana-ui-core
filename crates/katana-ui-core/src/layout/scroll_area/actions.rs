use super::{
    ScrollArea, ScrollAreaAction, ScrollAreaEvent, ScrollAxis, ScrollEdge, ScrollRejectionReason,
    ScrollbarVisibility,
};

use crate::component::ComponentAction;

use crate::interaction::{UiAction, UiActionResult};

use crate::render_model::{UiRect, UiScrollbarVisibility};

impl ComponentAction for ScrollArea {
    fn apply_action(&mut self, action: &UiAction) -> UiActionResult {
        let before = self.interaction.clone();
        if action.target() != &self.state_id {
            return UiActionResult::ignored(self.state_id.clone(), before);
        }
        let events = match action {
            UiAction::ScrollTo { x, y, .. } => {
                self.apply_scroll_action(ScrollAreaAction::ScrollTo { x: *x, y: *y })
            }
            UiAction::ScrollBy { dx, dy, .. } => {
                self.apply_scroll_action(ScrollAreaAction::ScrollBy { dx: *dx, dy: *dy })
            }
            UiAction::ScrollIntoView { target_rect, .. } => {
                self.apply_scroll_action(ScrollAreaAction::ScrollIntoView {
                    target_rect: *target_rect,
                })
            }
            UiAction::SetScrollbarVisibility { visibility, .. } => self.apply_scroll_action(
                ScrollAreaAction::SetScrollbarVisibility(ScrollbarVisibility::from(*visibility)),
            ),
            _ => Vec::new(),
        };
        if events.is_empty() {
            return UiActionResult::ignored(self.state_id.clone(), before);
        }
        let after = self.interaction.clone();
        UiActionResult {
            target: self.state_id.clone(),
            handled: !events
                .iter()
                .all(|it| matches!(it, ScrollAreaEvent::ScrollCommandRejected { .. })),
            before,
            after,
            callback_log: vec![crate::interaction::UiCallbackLog::new(
                self.state_id.clone(),
                action.name(),
                "scroll_area",
                events_summary(&events),
            )],
        }
    }
}

impl From<UiScrollbarVisibility> for ScrollbarVisibility {
    fn from(value: UiScrollbarVisibility) -> Self {
        match value {
            UiScrollbarVisibility::Auto => Self::Auto,
            UiScrollbarVisibility::Always => Self::Always,
            UiScrollbarVisibility::Hidden => Self::Hidden,
        }
    }
}

fn add_delta(value: u32, delta: i32) -> u32 {
    if delta.is_negative() {
        value.saturating_sub(delta.unsigned_abs())
    } else {
        value.saturating_add(delta as u32)
    }
}

fn events_summary(events: &[ScrollAreaEvent]) -> String {
    events
        .iter()
        .map(|it| match it {
            ScrollAreaEvent::Scrolled { x, y, .. } => format!("Scrolled({x},{y})"),
            ScrollAreaEvent::ScrollEdgeReached { edge, .. } => {
                format!("ScrollEdgeReached({edge:?})")
            }
            ScrollAreaEvent::ScrollCommandRejected { reason, .. } => {
                format!("ScrollCommandRejected({reason:?})")
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[path = "actions/scroll_allows_view.rs"]
mod scroll_allows_view;
