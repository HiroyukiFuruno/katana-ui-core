use super::command_chrome_interaction::publish_labeled_button_accesskit;
use super::command_chrome_paint::ActionPaintSource;
use super::command_chrome_types::{
    CommandChromeRasterStyle, EguiCommandChromeDropdownItemFrame, EguiCommandChromeError,
    RenderedAction,
};
use super::{EguiCommandChromeAdapter, ui_rect};
use crate::molecule::command_chrome::{
    CommandChromeDropdown, CommandChromeOpenDropdown, CommandChromeToolbar,
    CommandChromeToolbarAction, CommandChromeToolbarEvent,
};
use crate::render_model::UiRect;

const MENU_ROW_PADDING_PX: u32 = 8;

pub(super) struct RenderedDropdownItem {
    pub(super) item: crate::molecule::command_chrome::CommandChromeDropdownItem,
    pub(super) rendered: RenderedAction,
}

pub(super) struct DropdownAreaContext<'a> {
    pub(super) adapter: &'a mut EguiCommandChromeAdapter,
    pub(super) bounds: UiRect,
    pub(super) open: &'a CommandChromeOpenDropdown,
    pub(super) rendered: &'a [RenderedDropdownItem],
    pub(super) toolbar: &'a mut CommandChromeToolbar,
    pub(super) events: &'a mut Vec<CommandChromeToolbarEvent>,
}

pub(super) fn render_dropdown_area(
    ui: &egui::Ui,
    menu_id: egui::Id,
    menu_rect: egui::Rect,
    parent_enabled: bool,
    context: DropdownAreaContext<'_>,
) -> (
    Vec<EguiCommandChromeDropdownItemFrame>,
    Vec<ActionPaintSource>,
) {
    let DropdownAreaContext {
        adapter,
        bounds,
        open,
        rendered,
        toolbar,
        events,
    } = context;
    crate::egui::measured_area::initialize(ui.ctx(), menu_id, menu_rect);
    egui::Area::new(menu_id)
        .order(egui::Order::Foreground)
        .fixed_pos(menu_rect.min)
        .constrain(false)
        .enabled(parent_enabled)
        .show(ui.ctx(), |menu_ui| {
            menu_ui.set_min_size(menu_rect.size());
            rendered
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    render_dropdown_row(
                        adapter, menu_ui, bounds, open, index, item, toolbar, events,
                    )
                })
                .unzip()
        })
        .inner
}

fn render_dropdown_row(
    adapter: &mut EguiCommandChromeAdapter,
    menu_ui: &mut egui::Ui,
    bounds: UiRect,
    open: &CommandChromeOpenDropdown,
    index: usize,
    item: &RenderedDropdownItem,
    toolbar: &mut CommandChromeToolbar,
    events: &mut Vec<CommandChromeToolbarEvent>,
) -> (EguiCommandChromeDropdownItemFrame, ActionPaintSource) {
    let row_size = egui::vec2(bounds.width as f32, item.rendered.bounds.height as f32);
    let (row_rect, response) = menu_ui.allocate_exact_size(row_size, egui::Sense::click());
    let focused = open.focused_item_index() == Some(index);
    let row_bounds = ui_rect(row_rect);
    publish_dropdown_accessibility(menu_ui, &response, item, row_bounds);
    let captured = dropdown_pointer_captured(adapter, menu_ui, row_rect, open, item);
    if (response.clicked() || captured)
        && !super::command_chrome_dropdown::keyboard_dropdown_activation(menu_ui)
        && !item.item.disabled_model()
    {
        events.extend(
            toolbar.apply_action(CommandChromeToolbarAction::select_dropdown_item(
                open.action_id().clone(),
                item.item.id().clone(),
            )),
        );
    }
    let frame = EguiCommandChromeDropdownItemFrame {
        item_id: item.item.id().as_str().to_string(),
        bounds: row_bounds,
        icon_raster_identity: item.rendered.icon_identity.clone(),
        label_raster_identity: item.rendered.label_identity.clone().unwrap_or_default(),
        disabled: item.item.disabled_model(),
        selected: item.item.selected_model(),
        focused,
    };
    let paint = ActionPaintSource::new(
        row_bounds,
        None,
        response.hovered() || item.item.selected_model() || focused,
        false,
        item.item.disabled_model(),
        item.rendered.clone(),
    );
    (frame, paint)
}

fn publish_dropdown_accessibility(
    ui: &mut egui::Ui,
    response: &egui::Response,
    item: &RenderedDropdownItem,
    bounds: UiRect,
) {
    let label = item
        .item
        .accessibility_label_model()
        .or_else(|| item.item.tooltip_model())
        .map_or_else(|| item.item.label_model().to_string(), Clone::clone);
    publish_labeled_button_accesskit(
        ui,
        response.id,
        &label,
        item.item.disabled_model(),
        bounds,
        item.item.id().as_str(),
        crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass::DropdownItem,
    );
}

fn dropdown_pointer_captured(
    adapter: &mut EguiCommandChromeAdapter,
    ui: &egui::Ui,
    bounds: egui::Rect,
    open: &CommandChromeOpenDropdown,
    item: &RenderedDropdownItem,
) -> bool {
    let key = (
        open.action_id().as_str().to_owned(),
        item.item.id().as_str().to_owned(),
    );
    if pointer_button_in(ui, bounds, true) {
        adapter.dropdown_primary_press = Some(key.clone());
    }
    let released = pointer_button_in(ui, bounds, false);
    let captured = released && adapter.dropdown_primary_press.as_ref() == Some(&key);
    if released {
        adapter.dropdown_primary_press = None;
    }
    captured
}

fn pointer_button_in(ui: &egui::Ui, bounds: egui::Rect, pressed: bool) -> bool {
    ui.input(|input| input.events.iter().any(|event| matches!(event, egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: event_pressed, .. } if *event_pressed == pressed && bounds.contains(*pos))))
}

pub(super) fn render_dropdown_items(
    adapter: &mut EguiCommandChromeAdapter,
    ui: &egui::Ui,
    dropdown: &CommandChromeDropdown,
    style: &CommandChromeRasterStyle,
) -> Result<Vec<RenderedDropdownItem>, EguiCommandChromeError> {
    dropdown
        .items()
        .iter()
        .cloned()
        .map(|item| {
            let (icon, icon_identity) = match item.icon_model() {
                Some(icon_model) => {
                    let raster =
                        adapter.raster_icon(icon_model, style, ui.ctx().pixels_per_point())?;
                    let identity = raster.identity.clone();
                    (Some(raster), Some(identity))
                }
                None => (None, None),
            };
            let label =
                adapter.raster_label(item.label_model(), style, ui.ctx().pixels_per_point())?;
            let width = icon
                .as_ref()
                .map_or(0, |raster| raster.width)
                .saturating_add(label.width)
                .saturating_add(MENU_ROW_PADDING_PX.saturating_mul(2));
            let height = icon
                .as_ref()
                .map_or(0, |raster| raster.height)
                .max(label.height)
                .saturating_add(MENU_ROW_PADDING_PX.saturating_mul(2));
            Ok(RenderedDropdownItem {
                rendered: RenderedAction {
                    bounds: UiRect::new(0, 0, width.max(1), height.max(1)),
                    icon_identity,
                    label_identity: Some(label.identity.clone()),
                    icon,
                    label: Some(label),
                },
                item,
            })
        })
        .collect()
}
