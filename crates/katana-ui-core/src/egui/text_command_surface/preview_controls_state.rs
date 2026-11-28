use crate::molecule::{
    CollapsiblePanel, CollapsiblePanelAction, CollapsiblePanelWidth, HoverCard, HoverCardAction,
    PanelMode,
};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;
const PANEL_MIN_WIDTH: u16 = 160;
const PANEL_MAX_WIDTH: u16 = 300;
pub(super) const PANEL_WIDTH: u16 = 240;
pub(super) const PANEL_STRIP_HEIGHT: f32 = 30.0;

pub(super) fn panel_bounds(bounds: egui::Rect) -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(
            bounds.left(),
            bounds.top() + PANEL_STRIP_HEIGHT.min(bounds.height()),
        ),
        egui::pos2(
            (bounds.left() + f32::from(PANEL_WIDTH)).min(bounds.right()),
            bounds.bottom(),
        ),
    )
}

pub(super) fn blocks_preview_scroll(ui: &egui::Ui, bounds: egui::Rect) -> bool {
    let id = ui.make_persistent_id("kuc.preview.controls.state");
    ui.ctx()
        .data_mut(|data| data.get_temp::<PreviewPanelState>(id))
        .is_some_and(|state| {
            state.open_key.is_some() && ui.rect_contains_pointer(panel_bounds(bounds))
        })
}

#[derive(Clone)]
pub(super) struct PreviewPanelState {
    pub(super) panel: CollapsiblePanel,
    pub(super) hover: HoverCard,
    pub(super) open_key: Option<String>,
    pub(super) hovered_key: Option<String>,
    pub(super) suppressed: Option<String>,
    pub(super) expanded: BTreeSet<Vec<String>>,
    pub(super) selected: Option<super::NavigationTarget>,
    outline_scroll_identity: Option<u64>,
    outline_scroll_offsets: BTreeMap<String, f32>,
    last_time: Option<f64>,
    pending_hover_elapsed_ms: u16,
}
impl Default for PreviewPanelState {
    fn default() -> Self {
        Self {
            panel: CollapsiblePanel::new(
                "preview outline",
                CollapsiblePanelWidth::new(
                    PANEL_MIN_WIDTH,
                    PANEL_MAX_WIDTH,
                    PANEL_WIDTH,
                    PANEL_WIDTH,
                    None::<String>,
                ),
            )
            .mode(PanelMode::Collapsed)
            .pinned(false)
            .expand_on_hover(true),
            hover: HoverCard::new("preview outline"),
            open_key: None,
            hovered_key: None,
            suppressed: None,
            expanded: BTreeSet::new(),
            selected: None,
            outline_scroll_identity: None,
            outline_scroll_offsets: BTreeMap::new(),
            last_time: None,
            pending_hover_elapsed_ms: 0,
        }
    }
}
impl PreviewPanelState {
    pub(super) fn outline_scroll_offset(&mut self, identity: u64, operation: &str) -> f32 {
        self.retain_outline_identity(identity);
        self.outline_scroll_offsets
            .get(operation)
            .copied()
            .unwrap_or_default()
    }

    pub(super) fn set_outline_scroll_offset(
        &mut self,
        identity: u64,
        operation: &str,
        offset: f32,
    ) {
        self.retain_outline_identity(identity);
        self.outline_scroll_offsets
            .insert(operation.to_owned(), offset.max(0.0));
    }

    fn retain_outline_identity(&mut self, identity: u64) {
        if self.outline_scroll_identity != Some(identity) {
            self.outline_scroll_identity = Some(identity);
            self.outline_scroll_offsets.clear();
        }
    }

    pub(super) fn open(&mut self, key: String, pinned: bool) {
        self.open_key = Some(key);
        self.panel
            .apply_action(CollapsiblePanelAction::SetMode(PanelMode::Expanded));
        self.panel.apply_action(if pinned {
            CollapsiblePanelAction::Pin
        } else {
            CollapsiblePanelAction::Unpin
        });
    }
    pub(super) fn close(&mut self) {
        self.suppressed.clone_from(&self.hovered_key);
        self.open_key = None;
        self.panel
            .apply_action(CollapsiblePanelAction::SetMode(PanelMode::Collapsed));
        self.hover
            .apply_hover_card_action(HoverCardAction::AnchorPointerLeft);
    }
    pub(super) fn hover(
        &mut self,
        hovered: Option<String>,
        inside_panel: bool,
        time: f64,
        delay: u16,
    ) -> Option<Duration> {
        let elapsed = self.last_time.map_or(0, |last| {
            ((time - last).max(0.0) * MILLISECONDS_PER_SECOND).min(f64::from(u16::MAX)) as u16
        });
        self.last_time = Some(time);
        if hovered.as_ref() != self.suppressed.as_ref() {
            self.suppressed = None;
        }
        let changed = hovered != self.hovered_key;
        if changed {
            self.pending_hover_elapsed_ms = 0;
            self.hovered_key.clone_from(&hovered);
            self.hover = HoverCard::new("preview outline").open_delay_ms(delay);
            if hovered.is_some() {
                self.hover
                    .apply_hover_card_action(HoverCardAction::AnchorPointerEntered);
            }
        }
        let timer_elapsed = if changed { 0 } else { elapsed };
        if inside_panel {
            self.hover
                .apply_hover_card_action(HoverCardAction::CardPointerEntered);
        } else if hovered.is_none() {
            self.hover
                .apply_hover_card_action(HoverCardAction::AnchorPointerLeft);
        } else {
            self.pending_hover_elapsed_ms =
                self.pending_hover_elapsed_ms.saturating_add(timer_elapsed);
            self.hover
                .apply_hover_card_action(HoverCardAction::TimerElapsed(timer_elapsed));
        }
        if !self.panel.state().pinned {
            if self.hover.is_open() && hovered.is_some() && self.suppressed.is_none() {
                if let Some(key) = hovered.as_ref() {
                    self.open(key.clone(), false);
                }
            } else if !self.hover.is_open() && !inside_panel {
                self.open_key = None;
            }
        }
        (!self.panel.state().pinned
            && !inside_panel
            && hovered.is_some()
            && self.suppressed.is_none()
            && !self.hover.is_open())
        .then(|| {
            let remaining = delay.saturating_sub(self.pending_hover_elapsed_ms);
            Duration::from_millis(u64::from(remaining))
        })
        .filter(|remaining| !remaining.is_zero())
    }
}
