#![cfg(feature = "egui")]

use std::collections::HashSet;

use katana_ui_core::atom::{TextArea, TextAreaAction, TextAreaSelection};

use katana_ui_core::egui::text_surface::{
    EguiTextSurfaceAdapter, TextSurfacePaintStyle, TextSurfaceRasterStyle,
};

use katana_ui_core::render_model::UiTextSpan;

use katana_ui_core::text_raster::{
    PlatformTextRasterConfig, PlatformTextRasterError, PlatformTextRasterRequest,
    PlatformTextRasterizer,
};

use katana_ui_core::text_selection::UiTextSelectionRange;

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceAction, TextSurfacePoint, TextSurfaceProps, TextSurfaceViewport,
};

use katana_ui_core::theme::{FontFamily, FontToken};

#[test]
fn public_raster_layout_keeps_rtl_hard_break_at_logical_terminal()
-> Result<(), Box<dyn std::error::Error>> {
    let source = "אב\nx";
    let mut rasterizer = PlatformTextRasterizer::new(PlatformTextRasterConfig::default());
    let raster = match rasterizer.rasterize(&PlatformTextRasterRequest::from_text(
        source,
        FontToken {
            name: "issue-rtl-break".to_owned(),
            family: FontFamily::Monospace,
            size: 16.0,
            weight: 400,
        },
        [235, 235, 235, 255],
    )) {
        Ok(raster) => raster,
        Err(PlatformTextRasterError::ColorEmojiUnavailable { face }) => {
            assert!(!face.is_available());
            return Ok(());
        }
        Err(error) => return Err(error.into()),
    };
    let newline = raster
        .grapheme_bounds
        .iter()
        .find(|bounds| source.get(bounds.byte_start..bounds.byte_end) == Some("\n"))
        .ok_or("hard break bound missing")?;
    let rtl = raster
        .grapheme_bounds
        .iter()
        .filter(|bounds| bounds.byte_end <= "אב".len())
        .collect::<Vec<_>>();
    let left = rtl
        .iter()
        .map(|bounds| bounds.x)
        .fold(f32::INFINITY, f32::min);
    assert_eq!(newline.x, left);
    let layout = raster.text_surface_layout("issue-public-rtl-break", TextSurfacePoint::new(0, 0));
    assert_eq!(
        newline.x as i32,
        layout.caret_rect(UiTextSelectionRange::caret(2)).x
    );
    Ok(())
}

#[test]
fn adapter_accesskit_softwrap_keeps_source_and_unique_text_run_identity()
-> Result<(), Box<dyn std::error::Error>> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let source = "soft-wrap 日本語⭐️ boundary without a hard break";
    let mut adapter = EguiTextSurfaceAdapter::new(PlatformTextRasterConfig::default());
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("issue-89-softwrap").value(source),
        vec![UiTextSpan::plain(source)],
        TextSurfaceViewport::new(0, 0, 96, 640),
    ));
    let mut rendered = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(96.0, 640.0),
            )),
            ..egui::RawInput::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                rendered = Some(adapter.show(ui, &mut surface, &raster_style(), &paint_style()));
            });
        },
    );
    full_output.textures_delta.clear();
    let output = rendered.expect("softwrap adapter output")?;
    assert!(!output.record.frame.visible_logical_rows.is_empty());
    let update = full_output
        .platform_output
        .accesskit_update
        .ok_or("missing AccessKit update")?;
    let root = update
        .nodes
        .iter()
        .map(|(_, node)| node)
        .find(|node| node.role() == egui::accesskit::Role::MultilineTextInput)
        .ok_or("missing softwrap text input root")?;
    assert_eq!(root.value(), Some(source));
    let run_ids = update
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == egui::accesskit::Role::TextRun)
        .map(|(id, _)| *id)
        .collect::<Vec<_>>();
    assert!(!run_ids.is_empty(), "softwrap must expose a TextRun");
    assert_eq!(run_ids.len(), run_ids.iter().collect::<HashSet<_>>().len());
    Ok(())
}

#[test]
fn adapter_preserves_empty_logical_rows_and_hard_breaks() -> Result<(), Box<dyn std::error::Error>>
{
    let context = egui::Context::default();
    let source = "A\n\nB";
    let mut adapter = EguiTextSurfaceAdapter::new(PlatformTextRasterConfig::default());
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("issue-89").value(source),
        vec![UiTextSpan::plain(source)],
        TextSurfaceViewport::new(0, 0, 900, 640),
    ));
    let output = render(&context, &mut adapter, &mut surface)?;
    assert_eq!(output.record.frame.visible_logical_rows, vec![0, 1, 2]);

    let source = "A\n日本語⭐️\nZ";
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("issue-89-selection").value(source),
        UiTextSpan::emoji_marked_spans(source, Default::default()),
        TextSurfaceViewport::new(0, 0, 900, 640),
    ));
    let _ = surface.apply_action(TextSurfaceAction::TextArea(TextAreaAction::Select(
        TextAreaSelection { start: 2, end: 17 },
    )));
    let output = render(&context, &mut adapter, &mut surface)?;
    assert_eq!(output.record.frame.selection_start, 2);
    assert_eq!(output.record.frame.selection_end, 17);
    assert_eq!(output.record.frame.visible_logical_rows, vec![0, 1, 2]);
    Ok(())
}

#[path = "egui_issue_text_selection_contract/style_accesskit_adapter.rs"]
mod style_accesskit_adapter;
use style_accesskit_adapter::{paint_style, raster_style, render};
