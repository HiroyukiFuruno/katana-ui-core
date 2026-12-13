use super::EguiCommandChromeAdapter;
use super::command_chrome_dropdown_render::{
    DropdownAreaContext, RenderedDropdownItem, render_dropdown_area, render_dropdown_items,
};
use super::command_chrome_paint::DropdownPaintSource;
use super::command_chrome_types::{
    CommandChromePaintStyle, CommandChromeRasterStyle, EguiCommandChromeDropdownFrame,
    EguiCommandChromeDropdownItemFrame, EguiCommandChromeError,
};
use crate::interaction::placement::{Rect, Size};
use crate::molecule::command_chrome::{
    CommandChromeDropdown, CommandChromeDropdownLayout, CommandChromeOpenDropdown,
    CommandChromeToolbar, CommandChromeToolbarAction, CommandChromeToolbarEvent,
};
use crate::render_model::UiRect;

#[cfg(test)]
#[path = "command_chrome_dropdown_tests.rs"]
mod tests;

pub(super) struct DropdownPresentation {
    pub(super) record: EguiCommandChromeDropdownFrame,
    pub(super) paint: DropdownPaintSource,
}

pub(super) fn dropdown_layout(
    adapter: &mut EguiCommandChromeAdapter,
    ui: &egui::Ui,
    trigger_bounds: UiRect,
    dropdown: &CommandChromeDropdown,
    style: &CommandChromeRasterStyle,
) -> Result<(CommandChromeDropdownLayout, Vec<RenderedDropdownItem>), EguiCommandChromeError> {
    let rendered = render_dropdown_items(adapter, ui, dropdown, style)?;
    let size = dropdown_size(&rendered);
    Ok((
        CommandChromeDropdownLayout::new(
            placement_rect(trigger_bounds),
            content_viewport_rect(ui),
            size,
        ),
        rendered,
    ))
}

pub(super) fn show_dropdown(
    adapter: &mut EguiCommandChromeAdapter,
    ui: &mut egui::Ui,
    toolbar: &mut CommandChromeToolbar,
    toolbar_bounds: UiRect,
    prepared_dropdowns: &[(String, Vec<RenderedDropdownItem>)],
    paint_style: &CommandChromePaintStyle,
    events: &mut Vec<CommandChromeToolbarEvent>,
) -> Option<DropdownPresentation> {
    let (open, rendered) = prepared_dropdown(toolbar, prepared_dropdowns)?;
    let bounds = ui_rect_from_placement(open.bounds());
    let menu_rect = egui_rect(bounds);
    let menu_id = ui
        .scope_id()
        .with(("kuc-command-chrome-dropdown", open.action_id().as_str()));
    let parent_enabled = ui.is_enabled();
    /* WHY: The toolbar is commonly rendered in a height-constrained child UI. A dropdown must
    use a KUC-owned foreground layer so both its pixels and hit targets escape that child clip. */
    let context = DropdownAreaContext {
        adapter,
        bounds,
        open: &open,
        rendered,
        toolbar,
        events,
    };
    let (items, paint_sources) =
        render_dropdown_area(ui, menu_id, menu_rect, parent_enabled, context);
    if pointer_pressed_outside(ui, bounds, toolbar_bounds, &items) {
        events.extend(
            toolbar.apply_action(CommandChromeToolbarAction::DismissDropdown {
                reason:
                    crate::molecule::command_chrome::CommandChromeDropdownCloseReason::OutsideClick,
            }),
        );
    }
    Some(DropdownPresentation {
        record: EguiCommandChromeDropdownFrame {
            action_id: open.action_id().as_str().to_string(),
            trigger_bounds: ui_rect_from_placement(open.trigger_bounds()),
            bounds,
            items,
        },
        paint: DropdownPaintSource::new(bounds, paint_style.action_rgba, paint_sources),
    })
}

fn prepared_dropdown<'a>(
    toolbar: &CommandChromeToolbar,
    prepared: &'a [(String, Vec<RenderedDropdownItem>)],
) -> Option<(CommandChromeOpenDropdown, &'a [RenderedDropdownItem])> {
    let open = toolbar.open_dropdown_model().cloned()?;
    let has_dropdown = toolbar
        .actions()
        .iter()
        .any(|action| action.id() == open.action_id() && action.dropdown_model().is_some());
    has_dropdown.then_some(())?;
    prepared
        .iter()
        .find(|(action_id, _)| action_id == open.action_id().as_str())
        .map(|(_, rendered)| (open, rendered.as_slice()))
}

fn dropdown_size(items: &[RenderedDropdownItem]) -> Size {
    let width = items
        .iter()
        .map(|item| item.rendered.bounds.width)
        .max()
        .unwrap_or(1);
    let height = items.iter().fold(0_u32, |total, item| {
        total.saturating_add(item.rendered.bounds.height)
    });
    Size::new(width, height.max(1))
}

fn placement_rect(bounds: UiRect) -> Rect {
    Rect::new(bounds.x, bounds.y, bounds.width, bounds.height)
}

fn content_viewport_rect(ui: &egui::Ui) -> Rect {
    let content = ui.ctx().content_rect();
    /* WHY: 小数の境界を同じ整数矩形へ内向きに丸め、dropdown が root の外へ出ないようにする。 */
    let min_x = content.min.x.ceil() as i32;
    let min_y = content.min.y.ceil() as i32;
    let max_x = content.max.x.floor() as i32;
    let max_y = content.max.y.floor() as i32;
    Rect::new(
        min_x,
        min_y,
        max_x.saturating_sub(min_x).max(0) as u32,
        max_y.saturating_sub(min_y).max(0) as u32,
    )
}

fn ui_rect_from_placement(bounds: Rect) -> UiRect {
    UiRect::new(bounds.x, bounds.y, bounds.width, bounds.height)
}

fn egui_rect(bounds: UiRect) -> egui::Rect {
    egui::Rect::from_min_size(
        egui::pos2(bounds.x as f32, bounds.y as f32),
        egui::vec2(bounds.width as f32, bounds.height as f32),
    )
}

fn pointer_pressed_outside(
    ui: &egui::Ui,
    dropdown: UiRect,
    toolbar: UiRect,
    items: &[EguiCommandChromeDropdownItemFrame],
) -> bool {
    ui.input(|input| {
        input.events.iter().any(|event| {
            let egui::Event::PointerButton {
                pos, pressed: true, ..
            } = event
            else {
                return false;
            };
            !contains(dropdown, *pos)
                && !contains(toolbar, *pos)
                && !items
                    .iter()
                    .any(|item| !item.disabled && contains(item.bounds, *pos))
        })
    })
}

pub(super) fn keyboard_dropdown_activation(ui: &egui::Ui) -> bool {
    ui.input(|input| {
        input.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::Key {
                    key: egui::Key::Enter | egui::Key::Space,
                    pressed: true,
                    ..
                }
            )
        })
    })
}

fn contains(bounds: UiRect, point: egui::Pos2) -> bool {
    let x = point.x.round() as i32;
    let y = point.y.round() as i32;
    x >= bounds.x
        && x < bounds.x.saturating_add_unsigned(bounds.width)
        && y >= bounds.y
        && y < bounds.y.saturating_add_unsigned(bounds.height)
}
