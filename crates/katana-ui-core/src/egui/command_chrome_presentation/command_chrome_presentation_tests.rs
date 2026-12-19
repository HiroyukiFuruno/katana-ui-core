use super::super::command_chrome_types::CommandChromeRasterStyle;
use super::EguiCommandChromeAdapter;
use crate::molecule::RgbaColor;
use crate::svg_raster::UiSvgRasterConfig;
use crate::text_raster::PlatformTextRasterConfig;
use crate::theme::{FontFamily, FontToken};

fn label_height(scale: f32) -> u32 {
    let mut adapter = EguiCommandChromeAdapter::new(
        PlatformTextRasterConfig::default(),
        UiSvgRasterConfig::default(),
    );
    let style = CommandChromeRasterStyle {
        font: FontToken {
            name: "command-chrome-scale-test".to_owned(),
            family: FontFamily::Proportional,
            size: FONT_SIZE,
            weight: REGULAR_WEIGHT,
        },
        text_color_rgba: [LIGHT_CHANNEL, LIGHT_CHANNEL, LIGHT_CHANNEL, OPAQUE],
        icon_color: RgbaColor::new(LIGHT_CHANNEL, LIGHT_CHANNEL, LIGHT_CHANNEL, OPAQUE),
        line_height_px: LINE_HEIGHT,
        icon_size_px: ICON_SIZE,
    };
    adapter
        .raster_label("scale 2", &style, scale)
        .expect("command label raster should succeed")
        .height
}

#[test]
fn command_label_keeps_logical_line_height_at_hidpi_scale() {
    assert_eq!(label_height(1.0), label_height(2.0));
}

const FONT_SIZE: f32 = 16.0;
const REGULAR_WEIGHT: u16 = 400;
const LIGHT_CHANNEL: u8 = 240;
const OPAQUE: u8 = 255;
const LINE_HEIGHT: f32 = 24.0;
const ICON_SIZE: u32 = 16;
