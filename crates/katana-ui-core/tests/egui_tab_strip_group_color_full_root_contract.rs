#![cfg(feature = "egui")]

use egui::epaint::Shape;

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootFactory, TabStripCorrelation, TabStripGroupCapabilities,
    TabStripGroupColorPresentation, TabStripGroupDescriptor, TabStripGroupTarget,
    TabStripProjection, TabStripProjectionLease, TabStripTabCapabilities, TabStripTabDescriptor,
    TabStripTabTarget, TabStripText, TextCommandSurfaceStyle,
};

use katana_ui_core::molecule::RgbaColor;

use katana_ui_core::render_model::{UiStateId, UiTextSpan};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

fn body_region(
    output: &egui::FullOutput,
    group_colors: &[RgbaColor],
) -> (egui::Rect, egui::Color32) {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect)
                if !group_colors.iter().any(|color| {
                    rect.fill
                        == egui::Color32::from_rgba_unmultiplied(
                            color.red,
                            color.green,
                            color.blue,
                            color.alpha,
                        )
                }) =>
            {
                Some((rect.rect, rect.fill))
            }
            _ => None,
        })
        .max_by(|(left, _), (right, _)| {
            (left.width() * left.height())
                .partial_cmp(&(right.width() * right.height()))
                .expect("finite body paint bounds")
        })
        .expect("body paint region")
}

#[path = "egui_tab_strip_group_color_full_root_contract/token.rs"]
mod token;
use token::{colored_lease, contains_fill, output, token};

#[path = "egui_tab_strip_group_color_full_root_contract/public_full_root_tracks.rs"]
mod public_full_root_tracks;

#[path = "egui_tab_strip_group_color_full_root_contract/colored_group.rs"]
mod colored_group;
use colored_group::{colored_group, colored_rects};
