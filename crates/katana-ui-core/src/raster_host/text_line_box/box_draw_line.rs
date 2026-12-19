use super::{
    Canvas, FontToken, RichTextStyle, TextRenderer, UiTextSpan, draw_origin_for_target_baseline,
    ui_span,
};

impl TextRenderer {
    pub(crate) fn draw_signed_styled_in_line_box(
        &self,
        canvas: &mut Canvas,
        text: &str,
        x: isize,
        line_box_top: f32,
        line_box_height: f32,
        baseline_from_line_box_top: f32,
        style: RichTextStyle,
    ) {
        self.draw_layout_in_line_box(
            canvas,
            vec![ui_span(text, style)],
            x,
            line_box_top,
            line_box_height,
            baseline_from_line_box_top,
            style.raster_vertical_scale,
            self.font_with_size(style.size),
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_layout_in_line_box(
        &self,
        canvas: &mut Canvas,
        spans: Vec<UiTextSpan>,
        x: isize,
        line_box_top: f32,
        line_box_height: f32,
        baseline_from_line_box_top: f32,
        raster_vertical_scale: f32,
        font: FontToken,
    ) -> f32 {
        let scale = canvas.scale_factor();
        let raster_baseline = self.raster_baseline(&spans, font.clone(), line_box_height, scale);
        let origin_y = draw_origin_for_target_baseline(
            line_box_top,
            baseline_from_line_box_top,
            raster_baseline,
        );
        self.draw_request(
            canvas,
            spans,
            x,
            origin_y,
            line_box_top,
            scale,
            raster_vertical_scale,
            font,
            line_box_height,
        );
        raster_baseline
    }
}
