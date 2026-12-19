#![cfg(feature = "egui")]

use katana_ui_core::egui::command_chrome::{
    CommandChromePaintOperationKind, CommandChromePaintStyle, CommandChromeRasterStyle,
    EguiCommandChromeAdapter,
};

use katana_ui_core::interaction::placement::{Rect, Size};

use katana_ui_core::molecule::RgbaColor;

use katana_ui_core::molecule::command_chrome::CommandChromeIcon;

use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeDisplayMode, CommandChromeDropdown,
    CommandChromeDropdownItem, CommandChromeDropdownTrigger, CommandChromeToolbar,
    CommandChromeToolbarAction, CommandChromeToolbarEvent,
};

use katana_ui_core::render_model::RGBA_CHANNEL_COUNT;

use katana_ui_core::render_model::UiIconProps;

use katana_ui_core::theme::{FontFamily, FontToken};

const SCREEN_WIDTH: f32 = 640.0;

const SCREEN_HEIGHT: f32 = 160.0;

const FONT_SIZE: f32 = 16.0;

const LINE_HEIGHT: f32 = 24.0;

const FONT_WEIGHT: u16 = 400;

#[test]
fn actual_egui_toolbar_emits_an_immutable_plan_from_its_final_rasters_and_bounds() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut toolbar = toolbar(false);
    let mut first = None;
    let mut first_full_output =
        run_frame_preserving_textures(&context, &mut adapter, &mut toolbar, Vec::new(), &mut first);
    let Some(first) = first else {
        panic!("the actual egui toolbar did not produce an output");
    };
    assert!(first.is_ok());
    let Ok(first) = first else {
        return;
    };
    assert_eq!(first.record, first.artifact.record);
    assert_eq!(
        first.record.bounds,
        first.artifact.paint_plan.surface_bounds
    );
    assert_eq!(64, first.artifact.frame_record_hash.len());
    assert_eq!(64, first.artifact.paint_plan_hash.len());
    let label_texture = first
        .artifact
        .paint_plan
        .operations
        .iter()
        .find_map(|operation| match &operation.kind {
            CommandChromePaintOperationKind::Texture { texture, .. }
                if texture.identity.contains("太字 ⭐️") =>
            {
                Some(texture)
            }
            _ => None,
        })
        .expect("the command chrome paint plan did not contain the platform text texture");
    assert_eq!(
        first.record.actions[0].label_raster_identity.as_deref(),
        Some(label_texture.identity.as_str())
    );
    assert_eq!(
        label_texture.rgba_pixels.len(),
        label_texture.width as usize * label_texture.height as usize * RGBA_CHANNEL_COUNT
    );
    assert!(
        label_texture
            .rgba_pixels
            .as_chunks::<RGBA_CHANNEL_COUNT>()
            .0
            .iter()
            .any(|rgba| rgba[3] > 0 && (rgba[0] != rgba[1] || rgba[1] != rgba[2]))
    );
    assert!(!first_full_output.textures_delta.set.is_empty());
    first_full_output.textures_delta.clear();

    let mut second = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut toolbar,
        Vec::new(),
        &mut second,
    );
    let Some(second) = second else {
        panic!("the second actual egui toolbar frame did not produce an output");
    };
    assert!(second.is_ok());
    let Ok(second) = second else {
        return;
    };
    assert_eq!(first.record, second.record);
    assert_eq!(
        first.artifact.frame_record_hash,
        second.artifact.frame_record_hash
    );
    assert_eq!(
        first.artifact.paint_plan_hash,
        second.artifact.paint_plan_hash
    );
    assert_eq!(first.artifact.paint_plan, second.artifact.paint_plan);
}

#[path = "egui_command_chrome_render_contract/frame_run.rs"]
mod frame_run;
use frame_run::{run_frame, run_frame_preserving_textures};

#[path = "egui_command_chrome_render_contract/actual_egui_toolbar_uses.rs"]
mod actual_egui_toolbar_uses;
use actual_egui_toolbar_uses::pointer_button;

#[path = "egui_command_chrome_render_contract/closed_fails_icon.rs"]
mod closed_fails_icon;
use closed_fails_icon::{raster_style, toolbar};
