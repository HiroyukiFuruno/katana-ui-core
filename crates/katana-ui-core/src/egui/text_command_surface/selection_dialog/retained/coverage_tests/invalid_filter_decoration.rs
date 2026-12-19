use super::super::super::super::types::TextCommandSurfaceStyle;

use super::super::super::model::{
    KucDialogTarget, SearchFilterValidity, SearchModePresentation, SearchResultMode,
    SearchResultProjection, SelectionDialogProjection, SelectionDialogProjectionLease,
};

use super::super::{SelectionDialogOutput, SelectionDialogRetainedState};

use super::controls;

use crate::egui::text_surface::{EguiTextSurfaceDrawLayer, TextSurfacePaintOperationKind};

use crate::render_model::UiRect;

use crate::text_raster::{PlatformTextRasterConfig, PlatformTextRasterResources};

use crate::theme::{ColorToken, Rgba, ThemeSnapshot};

const TEST_SCREEN_WIDTH: f32 = 900.0;

const TEST_SCREEN_HEIGHT: f32 = 640.0;

const INVALID_UNDERLINE_HEIGHT_PX: u32 = 2;

const INVALID_COLOR: Rgba = [13, 117, 203, 231];

fn assert_underlines_field_bottom(
    output: &SelectionDialogOutput,
    underline: &(UiRect, Rgba, UiRect),
) {
    let (bounds, color, clip) = underline;
    let field = output
        .paint_plan
        .operations
        .iter()
        .filter_map(|operation| match (&operation.layer, &operation.kind) {
            (
                EguiTextSurfaceDrawLayer::Background,
                TextSurfacePaintOperationKind::Fill { bounds, .. },
            ) if bounds.height > INVALID_UNDERLINE_HEIGHT_PX => Some(*bounds),
            _ => None,
        })
        .find(|field| {
            field.x == bounds.x
                && field.width == bounds.width
                && field.y + field.height as i32 == bounds.y + bounds.height as i32
        })
        .expect("underline aligns with its text input field");
    assert_eq!(bounds.x, field.x);
    assert_eq!(bounds.width, field.width);
    assert_eq!(
        bounds.y,
        field.y + field.height as i32 - INVALID_UNDERLINE_HEIGHT_PX as i32
    );
    assert_eq!(bounds.height, INVALID_UNDERLINE_HEIGHT_PX);
    assert_eq!(*color, INVALID_COLOR);
    assert_eq!(
        *clip, field,
        "visible field clip is field bounds intersect UI clip"
    );
    assert!(field.x >= 0 && field.y >= 0);
    assert!(field.x + field.width as i32 <= TEST_SCREEN_WIDTH as i32);
    assert!(field.y + field.height as i32 <= TEST_SCREEN_HEIGHT as i32);
}

#[path = "invalid_filter_decoration/filter_decoration_invalid.rs"]
mod filter_decoration_invalid;
