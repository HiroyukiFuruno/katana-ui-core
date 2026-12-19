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

#[path = "command_chrome_dropdown_render/dropdown_render_pointer.rs"]
mod dropdown_render_pointer;
pub(super) use dropdown_render_pointer::render_dropdown_area;
