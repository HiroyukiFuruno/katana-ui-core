use super::{
    EguiStatusBarAdapter, EguiStatusBarError, EguiStatusBarOutput, ProgressSnapshot,
    SegmentSnapshot, StatusBar, StatusBarPaintPlan, StatusBarRenderStyle, StatusBarSegment,
    StatusBarSegmentAlignment, UiTone, publish_accessibility,
};

impl SegmentSnapshot {
    pub(in super::super) fn single_message(
        message: String,
        accessibility: &str,
        tone: UiTone,
    ) -> Self {
        Self {
            id: "single-message".into(),
            label: message,
            accessibility: accessibility.into(),
            tone,
            interactive: false,
            icon: None,
            tooltip: None,
            progress: None,
        }
    }
    pub(in super::super) fn display_label(&self) -> String {
        match &self.icon {
            Some(icon) => format!("{icon} {}", self.label),
            None => self.label.clone(),
        }
    }
}

impl From<&StatusBarSegment> for SegmentSnapshot {
    fn from(segment: &StatusBarSegment) -> Self {
        Self {
            id: segment.id().into(),
            label: segment.label().into(),
            accessibility: segment.accessibility_label_text().into(),
            tone: segment.tone_value(),
            interactive: segment.is_interactive(),
            icon: segment.icon_name().map(str::to_owned),
            tooltip: segment.tooltip_text().map(str::to_owned),
            progress: segment.progress_spec().map(|progress| ProgressSnapshot {
                shape: progress.shape(),
                percent: progress.percent(),
                tone: progress.tone_value(),
            }),
        }
    }
}

impl EguiStatusBarAdapter {
    pub(in super::super) fn paint_alignment(
        &mut self,
        ui: &mut egui::Ui,
        root: egui::Rect,
        status: &mut StatusBar,
        alignment: StatusBarSegmentAlignment,
        style: &StatusBarRenderStyle,
        paint_plan: &mut StatusBarPaintPlan,
        out: &mut EguiStatusBarOutput,
    ) -> Result<(), EguiStatusBarError> {
        let root = self.alignment_column(root, status, alignment, style)?;
        let segments: Vec<_> = status
            .segments_for(alignment)
            .into_iter()
            .map(SegmentSnapshot::from)
            .collect();
        if segments.is_empty() {
            return Ok(());
        }
        let widths = segments
            .iter()
            .map(|segment| self.raster_width(&segment.display_label(), style))
            .collect::<Result<Vec<_>, _>>()?;
        let gap = style.segment_gap_px as f32;
        let total = widths.iter().sum::<f32>() + gap * widths.len().saturating_sub(1) as f32;
        let mut x = match alignment {
            StatusBarSegmentAlignment::Leading => root.left(),
            StatusBarSegmentAlignment::Center => root.center().x - total / 2.0,
            StatusBarSegmentAlignment::Trailing => root.right() - total,
        };
        segments
            .iter()
            .zip(widths)
            .try_for_each(|(segment, width)| {
                let requested_bounds = egui::Rect::from_min_size(
                    egui::pos2(x, root.top()),
                    egui::vec2(width, root.height()),
                );
                let bounds = requested_bounds.intersect(root);
                x += width + gap;
                if bounds.is_positive() {
                    self.paint_segment(ui, bounds, segment, style, paint_plan, out, status)
                } else {
                    Ok(())
                }
            })
    }

    pub(in super::super) fn paint_segment(
        &mut self,
        ui: &mut egui::Ui,
        bounds: egui::Rect,
        segment: &SegmentSnapshot,
        style: &StatusBarRenderStyle,
        paint_plan: &mut StatusBarPaintPlan,
        out: &mut EguiStatusBarOutput,
        status: &mut StatusBar,
    ) -> Result<(), EguiStatusBarError> {
        let label = self.elide_label(&segment.display_label(), style, bounds.width())?;
        let response = self.interact_with_segment(ui, bounds, segment);
        self.segment_bounds
            .insert(segment.id.clone(), response.rect);
        publish_accessibility(
            ui,
            response.id,
            bounds,
            &segment.accessibility,
            &segment.id,
            segment.interactive,
        );
        self.dispatch_segment_activation(ui, bounds, segment, &response, status, out);
        self.track_segment_tooltip(segment, &response, status, out);
        if let Some(progress) = segment.progress.as_ref() {
            self.paint_progress(
                ui,
                bounds,
                progress.shape,
                progress.percent,
                progress.tone,
                style,
                paint_plan,
            );
        }
        self.append_label_texture(ui, bounds, segment.tone, style, label, paint_plan)
    }

    pub(super) fn elide_label(
        &mut self,
        label: &str,
        style: &StatusBarRenderStyle,
        available_width: f32,
    ) -> Result<String, EguiStatusBarError> {
        if self.raster_width(label, style)? <= available_width {
            return Ok(label.to_owned());
        }
        let ellipsis = "…";
        if self.raster_width(ellipsis, style)? > available_width {
            return Ok(String::new());
        }
        let mut elided = String::new();
        for character in label.chars() {
            let candidate = format!("{elided}{character}{ellipsis}");
            if self.raster_width(&candidate, style)? > available_width {
                break;
            }
            elided.push(character);
        }
        Ok(format!("{elided}{ellipsis}"))
    }
}
