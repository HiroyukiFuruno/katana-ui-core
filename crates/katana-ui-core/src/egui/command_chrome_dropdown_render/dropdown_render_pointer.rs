use super::{
    ActionPaintSource, CommandChromeOpenDropdown, CommandChromeToolbar, CommandChromeToolbarAction,
    CommandChromeToolbarEvent, DropdownAreaContext, EguiCommandChromeAdapter,
    EguiCommandChromeDropdownItemFrame, RenderedDropdownItem, UiRect,
    publish_labeled_button_accesskit, ui_rect,
};

pub(in super::super) fn render_dropdown_area(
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

pub(super) fn render_dropdown_row(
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
        && !super::super::command_chrome_dropdown::keyboard_dropdown_activation(menu_ui)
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

pub(super) fn publish_dropdown_accessibility(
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

pub(super) fn dropdown_pointer_captured(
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

pub(super) fn pointer_button_in(ui: &egui::Ui, bounds: egui::Rect, pressed: bool) -> bool {
    ui.input(|input| input.events.iter().any(|event| matches!(event, egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: event_pressed, .. } if *event_pressed == pressed && bounds.contains(*pos))))
}
