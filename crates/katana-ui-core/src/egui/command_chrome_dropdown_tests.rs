use super::*;
use crate::egui::command_chrome::EguiCommandChromeDropdownItemFrame;
use crate::molecule::RgbaColor;
use crate::molecule::command_chrome::{
    CommandChromeDropdown, CommandChromeDropdownItem, CommandChromeDropdownTrigger,
};
use crate::theme::{FontFamily, FontToken};

const DROPDOWN_FONT_SIZE_PX: f32 = 16.0;
const DROPDOWN_FONT_WEIGHT: u16 = 400;
const DROPDOWN_TEXT_RGBA: [u8; 4] = [230, 230, 230, 255];
const RGBA_ALPHA_INDEX: usize = 3;
const DROPDOWN_LINE_HEIGHT_PX: f32 = 24.0;
const DROPDOWN_ICON_SIZE_PX: u32 = 16;
const DROPDOWN_TEST_VIEWPORT_WIDTH: f32 = 200.0;
const DROPDOWN_TEST_VIEWPORT_HEIGHT: f32 = 50.0;

#[test]
fn outside_pointer_respects_enabled_item_exclusions_and_pressed_state() {
    let dropdown = UiRect::new(0, 0, 10, 10);
    let toolbar = UiRect::new(20, 0, 10, 10);
    let item_bounds = UiRect::new(40, 40, 10, 10);
    let enabled = item(item_bounds, false);

    assert!(!run_pointer_outside(
        egui::pos2(45.0, 45.0),
        true,
        dropdown,
        toolbar,
        &[enabled]
    ));
    assert!(run_pointer_outside(
        egui::pos2(45.0, 45.0),
        true,
        dropdown,
        toolbar,
        &[item(item_bounds, true)]
    ));
    assert!(!run_pointer_outside(
        egui::pos2(60.0, 60.0),
        false,
        dropdown,
        toolbar,
        &[]
    ));
}

#[test]
fn content_viewport_rounds_fractional_bounds_inward() {
    let context = egui::Context::default();
    let mut output = None;
    let mut frame_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_max(
                egui::pos2(-0.25, -0.5),
                egui::pos2(100.25, 50.5),
            )),
            ..egui::RawInput::default()
        },
        |ui| output = Some(content_viewport_rect(ui)),
    );
    frame_output.textures_delta.clear();
    assert_eq!(
        output.expect("egui must execute the viewport calculation"),
        Rect::new(0, 0, 100, 50)
    );

    let mut output = None;
    let mut frame_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_max(
                egui::pos2(10.25, 20.5),
                egui::pos2(110.75, 70.75),
            )),
            ..egui::RawInput::default()
        },
        |ui| output = Some(content_viewport_rect(ui)),
    );
    frame_output.textures_delta.clear();
    assert_eq!(
        output.expect("egui must execute the viewport calculation"),
        Rect::new(11, 21, 99, 49)
    );
}

fn item(bounds: UiRect, disabled: bool) -> EguiCommandChromeDropdownItemFrame {
    EguiCommandChromeDropdownItemFrame {
        item_id: "item".to_string(),
        bounds,
        icon_raster_identity: None,
        label_raster_identity: "label".to_string(),
        disabled,
        selected: false,
        focused: false,
    }
}

#[test]
fn render_dropdown_items_maps_each_item_to_rendered_output() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let dropdown = CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary)
        .item(CommandChromeDropdownItem::new("label-only", "Label"));
    let rendered = render_dropdown(&context, &mut adapter, &dropdown)?;
    assert_eq!(rendered.len(), 1);
    let first = &rendered[0];
    assert_eq!(first.item.id().as_str(), "label-only");
    assert!(first.rendered.label_identity.is_some());
    assert!(
        first
            .rendered
            .label_identity
            .as_deref()
            .expect("label identity should be set")
            .starts_with("command-label:Label:")
    );
    let label = first
        .rendered
        .label
        .as_ref()
        .expect("label raster should be available");
    assert!(label.width >= 1);
    assert!(label.height >= 1);
    Ok(())
}

fn dropdown_render_style() -> CommandChromeRasterStyle {
    CommandChromeRasterStyle {
        font: FontToken {
            name: "system-ui".to_string(),
            family: FontFamily::Proportional,
            size: DROPDOWN_FONT_SIZE_PX,
            weight: DROPDOWN_FONT_WEIGHT,
        },
        text_color_rgba: DROPDOWN_TEXT_RGBA,
        icon_color: RgbaColor::new(
            DROPDOWN_TEXT_RGBA[0],
            DROPDOWN_TEXT_RGBA[1],
            DROPDOWN_TEXT_RGBA[2],
            DROPDOWN_TEXT_RGBA[RGBA_ALPHA_INDEX],
        ),
        line_height_px: DROPDOWN_LINE_HEIGHT_PX,
        icon_size_px: DROPDOWN_ICON_SIZE_PX,
    }
}

fn render_dropdown(
    context: &egui::Context,
    adapter: &mut EguiCommandChromeAdapter,
    dropdown: &CommandChromeDropdown,
) -> Result<Vec<RenderedDropdownItem>, String> {
    let mut output = None;
    let mut frame_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(DROPDOWN_TEST_VIEWPORT_WIDTH, DROPDOWN_TEST_VIEWPORT_HEIGHT),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            output = Some(
                render_dropdown_items(adapter, ui, dropdown, &dropdown_render_style())
                    .map_err(|error| error.to_string()),
            );
        },
    );
    frame_output.textures_delta.clear();
    output.expect("egui must execute the dropdown render")
}

fn run_pointer_outside(
    position: egui::Pos2,
    pressed: bool,
    dropdown: UiRect,
    toolbar: UiRect,
    items: &[EguiCommandChromeDropdownItemFrame],
) -> bool {
    let context = egui::Context::default();
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(100.0, 100.0),
            )),
            events: vec![egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            }],
            ..egui::RawInput::default()
        },
        |ui| result = Some(pointer_pressed_outside(ui, dropdown, toolbar, items)),
    );
    output.textures_delta.clear();
    result.expect("egui must execute the pointer predicate")
}
