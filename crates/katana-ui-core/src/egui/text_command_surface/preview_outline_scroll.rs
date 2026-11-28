use super::navigation_projection::NavigationEntry;
use super::preview_controls_state::PreviewPanelState;
use crate::molecule::TreeView;

const ACCESSIBLE_SCROLL_STEP: f32 = 22.0;

#[derive(Clone, Copy)]
pub(super) struct OutlineViewport {
    pub(super) bounds: egui::Rect,
    pub(super) scroll_offset: f32,
}

pub(super) fn viewport(
    ui: &mut egui::Ui,
    generation: u64,
    namespace: &str,
    state: &mut PreviewPanelState,
    rows: &[(Vec<String>, NavigationEntry, usize)],
    bounds: egui::Rect,
) -> OutlineViewport {
    let maximum = maximum_scroll_offset(rows.len(), bounds);
    let id = scroll_id(ui, generation, namespace);
    let enabled = ui.is_enabled();
    let accesskit_delta = accesskit_scroll_delta(ui, id, enabled);
    let keyboard_delta = keyboard_scroll_delta(ui, generation, namespace, rows, enabled);
    let response = ui.interact(bounds, id, egui::Sense::focusable_noninteractive());
    if keyboard_delta != 0.0 {
        response.request_focus();
    }
    let wheel_delta = take_wheel_delta(ui, bounds, enabled);
    let logical_offset = (state.outline_scroll_offset(generation, namespace) - wheel_delta
        + keyboard_delta
        + accesskit_delta)
        .clamp(0.0, maximum);
    state.set_outline_scroll_offset(generation, namespace, logical_offset);
    bind_accessibility(ui, response.id, enabled, maximum);
    OutlineViewport {
        bounds,
        scroll_offset: logical_offset.floor(),
    }
}

pub(super) fn row_id(ui: &egui::Ui, generation: u64, path: &[String]) -> egui::Id {
    ui.make_persistent_id(("kuc.preview.outline", generation, path))
}

fn maximum_scroll_offset(row_count: usize, bounds: egui::Rect) -> f32 {
    (row_count as f32 * TreeView::row_height() as f32 - bounds.height()).max(0.0)
}

fn take_wheel_delta(ui: &mut egui::Ui, bounds: egui::Rect, enabled: bool) -> f32 {
    if !enabled || !ui.rect_contains_pointer(bounds) {
        return 0.0;
    }
    ui.input_mut(|input| {
        let mut delta = 0.0;
        input.raw.events.retain(|event| match event {
            egui::Event::MouseWheel {
                delta: value, unit, ..
            } => {
                delta += value.y
                    * match unit {
                        egui::MouseWheelUnit::Point => 1.0,
                        egui::MouseWheelUnit::Line => ACCESSIBLE_SCROLL_STEP,
                        egui::MouseWheelUnit::Page => bounds.height(),
                    };
                false
            }
            _ => true,
        });
        input.smooth_scroll_delta.y = 0.0;
        delta
    })
}

fn accesskit_scroll_delta(ui: &mut egui::Ui, id: egui::Id, enabled: bool) -> f32 {
    ui.input_mut(|input| {
        let mut delta = 0.0;
        if enabled {
            input.consume_accesskit_action_requests(id, |request| match request.action {
                egui::accesskit::Action::ScrollDown => {
                    delta += ACCESSIBLE_SCROLL_STEP;
                    true
                }
                egui::accesskit::Action::ScrollUp => {
                    delta -= ACCESSIBLE_SCROLL_STEP;
                    true
                }
                _ => false,
            });
        }
        delta
    })
}

fn keyboard_scroll_delta(
    ui: &mut egui::Ui,
    generation: u64,
    namespace: &str,
    rows: &[(Vec<String>, NavigationEntry, usize)],
    enabled: bool,
) -> f32 {
    let focused = ui.memory(|memory| memory.focused());
    let focused_outline = focused == Some(scroll_id(ui, generation, namespace))
        || rows
            .iter()
            .any(|(path, _, _)| focused == Some(row_id(ui, generation, path)));
    ui.input_mut(|input| {
        if !enabled || !focused_outline {
            return 0.0;
        }
        if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) {
            ACCESSIBLE_SCROLL_STEP
        } else if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
            -ACCESSIBLE_SCROLL_STEP
        } else {
            0.0
        }
    })
}

fn scroll_id(ui: &egui::Ui, generation: u64, namespace: &str) -> egui::Id {
    ui.make_persistent_id(("kuc.preview.outline.scroll", generation, namespace))
}

fn bind_accessibility(ui: &egui::Ui, id: egui::Id, enabled: bool, maximum: f32) {
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_role(egui::accesskit::Role::ScrollView);
        node.set_label("Preview outline");
        if enabled && maximum > 0.0 {
            node.add_action(egui::accesskit::Action::ScrollDown);
            node.add_action(egui::accesskit::Action::ScrollUp);
        } else if !enabled {
            node.set_disabled();
        }
    });
}
