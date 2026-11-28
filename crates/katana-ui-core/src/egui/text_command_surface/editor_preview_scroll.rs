use super::EditorViewportProjectionLease;

const BACK_TO_TOP_WIDTH: f32 = 120.0;
const BACK_TO_TOP_HEIGHT: f32 = 28.0;
const BACK_TO_TOP_INSET: f32 = 8.0;
const ACCESSIBLE_SCROLL_STEP: f32 = 100.0;

#[derive(Clone, Default)]
struct ScrollState {
    identity: String,
    offset: f32,
}

pub(super) struct PreviewScrollLayout {
    pub(super) destination: egui::Rect,
    pub(super) offset: f32,
    pub(super) back_to_top_visible: bool,
}

fn button_bounds(rect: egui::Rect) -> egui::Rect {
    egui::Rect::from_min_size(
        egui::pos2(
            (rect.right() - BACK_TO_TOP_WIDTH - BACK_TO_TOP_INSET).max(rect.left()),
            (rect.bottom() - BACK_TO_TOP_HEIGHT - BACK_TO_TOP_INSET).max(rect.top()),
        ),
        egui::vec2(
            BACK_TO_TOP_WIDTH.min(rect.width()),
            BACK_TO_TOP_HEIGHT.min(rect.height()),
        ),
    )
}

pub(super) fn layout(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    lease: &EditorViewportProjectionLease,
    identity: &str,
) -> Option<PreviewScrollLayout> {
    let threshold = lease.scroll_threshold?;
    let id = ui.make_persistent_id("kuc.generic-editor-preview-scroll");
    let mut state = ui
        .ctx()
        .data_mut(|data| data.get_temp::<ScrollState>(id))
        .unwrap_or_default();
    if state.identity != identity {
        state = ScrollState {
            identity: identity.to_owned(),
            offset: 0.0,
        };
    }
    let scale = (rect.width() / lease.preview.width as f32).min(1.0);
    let size = egui::vec2(lease.preview.width as f32, lease.preview.height as f32) * scale;
    let maximum = (size.y - rect.height()).max(0.0);
    let outline_captures_wheel =
        lease.controls.is_some() && super::preview_controls_state::blocks_preview_scroll(ui, rect);
    apply_scroll_input(ui, rect, id, &mut state, maximum, outline_captures_wheel);
    if state.offset > threshold as f32 && back_to_top_requested(ui, rect, id) {
        state.offset = 0.0;
    }
    let result = PreviewScrollLayout {
        destination: egui::Rect::from_min_size(
            egui::pos2(rect.center().x - size.x / 2.0, rect.top() - state.offset),
            size,
        ),
        offset: state.offset,
        back_to_top_visible: state.offset > threshold as f32,
    };
    ui.ctx().data_mut(|data| data.insert_temp(id, state));
    Some(result)
}

pub(super) fn paint_back_to_top(
    ui: &egui::Ui,
    rect: egui::Rect,
    scroll: &PreviewScrollLayout,
    painter: &mut super::navigation_paint::NavigationPainter,
    plan: &mut crate::egui::text_surface::TextSurfacePaintPlan,
    style: &super::types::TextCommandSurfaceStyle,
) -> Result<(), String> {
    if scroll.back_to_top_visible {
        let bounds = button_bounds(rect);
        super::navigation_paint::NavigationPainter::background(
            ui,
            plan,
            bounds,
            style.chrome_paint.action_rgba,
        );
        painter.centered_label(ui, plan, bounds, "先頭へ戻る", style)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "editor_preview_scroll_tests.rs"]
mod tests;

fn wheel_delta(ui: &egui::Ui, rect: egui::Rect, captured_by_outline: bool) -> f32 {
    if !captured_by_outline && ui.is_enabled() && ui.rect_contains_pointer(rect) {
        ui.input(|input| {
            input
                .raw
                .events
                .iter()
                .filter_map(|event| match event {
                    egui::Event::MouseWheel { delta, unit, .. } => Some(
                        delta.y
                            * match unit {
                                egui::MouseWheelUnit::Point => 1.0,
                                egui::MouseWheelUnit::Line => ACCESSIBLE_SCROLL_STEP,
                                egui::MouseWheelUnit::Page => rect.height(),
                            },
                    ),
                    _ => None,
                })
                .sum::<f32>()
        })
    } else {
        0.0
    }
}
fn apply_scroll_input(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: egui::Id,
    state: &mut ScrollState,
    maximum: f32,
    outline_captures_wheel: bool,
) {
    let enabled = ui.is_enabled();
    let (scroll_down_requested, scroll_up_requested) = ui.input_mut(|input| {
        let mut scroll_down_requested = false;
        let mut scroll_up_requested = false;
        if enabled {
            input.consume_accesskit_action_requests(id, |request| {
                match request.action {
                    egui::accesskit::Action::ScrollDown => scroll_down_requested = true,
                    egui::accesskit::Action::ScrollUp => scroll_up_requested = true,
                    _ => return false,
                }
                true
            });
        }
        (scroll_down_requested, scroll_up_requested)
    });
    let response = ui.interact(rect, id, egui::Sense::hover());
    let delta = wheel_delta(ui, rect, outline_captures_wheel);
    state.offset = (state.offset - delta).clamp(0.0, maximum);
    if scroll_down_requested {
        state.offset = (state.offset + ACCESSIBLE_SCROLL_STEP).min(maximum);
    }
    if scroll_up_requested {
        state.offset = (state.offset - ACCESSIBLE_SCROLL_STEP).max(0.0);
    }
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(egui::accesskit::Role::ScrollView);
        node.set_label("Preview scroll");
        if enabled {
            if maximum > 0.0 {
                node.add_action(egui::accesskit::Action::ScrollDown);
                node.add_action(egui::accesskit::Action::ScrollUp);
            }
        } else {
            node.set_disabled();
        }
    });
}
fn back_to_top_requested(ui: &mut egui::Ui, rect: egui::Rect, id: egui::Id) -> bool {
    let button = ui.interact(
        button_bounds(rect),
        id.with("back-to-top"),
        egui::Sense::click(),
    );
    button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "先頭へ戻る"));
    let keyboard = button.enabled()
        && button.has_focus()
        && ui.input_mut(|input| {
            input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                || input.consume_key(egui::Modifiers::NONE, egui::Key::Space)
        });
    button.enabled()
        && (button.clicked()
            || keyboard
            || ui.input(|input| {
                input.has_accesskit_action_request(button.id, egui::accesskit::Action::Click)
            }))
}
