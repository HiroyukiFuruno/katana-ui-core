use super::{
    CommandChromeRasterStyle, EguiCommandChromeAdapter, EguiCommandChromeError, TOOLTIP_PADDING_PX,
    TooltipPaintSource, UiRect,
};

impl EguiCommandChromeAdapter {
    pub(super) fn floating_tooltip(
        &mut self,
        ui: &mut egui::Ui,
        text: &str,
        action_bounds: UiRect,
        raster_style: &CommandChromeRasterStyle,
    ) -> Result<TooltipPaintSource, EguiCommandChromeError> {
        let raster = self.raster_label(text, raster_style, ui.ctx().pixels_per_point())?;
        let bounds = UiRect::new(
            action_bounds.x,
            action_bounds
                .y
                .saturating_add_unsigned(action_bounds.height)
                .saturating_add(TOOLTIP_PADDING_PX as i32),
            raster
                .width
                .saturating_add(TOOLTIP_PADDING_PX.saturating_mul(2)),
            raster
                .height
                .saturating_add(TOOLTIP_PADDING_PX.saturating_mul(2)),
        );
        let text_bounds = UiRect::new(
            bounds.x.saturating_add_unsigned(TOOLTIP_PADDING_PX),
            bounds.y.saturating_add_unsigned(TOOLTIP_PADDING_PX),
            raster.width,
            raster.height,
        );
        Ok(TooltipPaintSource::new(bounds, text_bounds, raster))
    }
}
