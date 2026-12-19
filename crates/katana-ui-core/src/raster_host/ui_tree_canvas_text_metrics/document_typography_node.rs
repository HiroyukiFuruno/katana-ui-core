use super::{
    BODY_FONT_SIZE, CODE_FONT_SIZE, COMPACT_ALERT_LINE_HEIGHT, COMPACT_BODY_FONT_SIZE,
    COMPACT_BODY_LINE_HEIGHT, COMPACT_HTML_BODY_LINE_HEIGHT, HTML_EXPORT_SURFACE_TOP_MARGIN,
    KATANA_LONG_HEADING_2_TOP_MARGIN_PX, UiNode, UiTreeDocumentTypography, UiTreeTextMetrics,
    compact_heading_font_size, compact_heading_line_height, dimension_px,
    has_active_document_role_typography, html_body_font_size, is_document_body_role,
    is_heading_role, is_html_role, is_long_heading_2_role, is_preview_html_body_role, scale_usize,
    scaled_document_text_line_height, strikethrough_offset, underline_offset,
    with_document_typography,
};

impl UiTreeTextMetrics {
    pub(in super::super) fn has_active_document_role_typography(
        role: &str,
        typography: UiTreeDocumentTypography,
    ) -> bool {
        has_active_document_role_typography(role, typography.document_typography)
    }

    pub(in super::super) fn highlight_box_height(&self) -> f32 {
        self.baseline_from_line_box_top
            .map_or(self.highlight_height as f32, |_| self.line_box_height)
    }

    #[cfg(test)]
    pub(in super::super) fn for_node(node: &UiNode) -> Self {
        Self::for_node_with_typography(node, UiTreeDocumentTypography::default())
    }

    pub(in super::super) fn for_node_with_typography(
        node: &UiNode,
        typography: UiTreeDocumentTypography,
    ) -> Self {
        let mut metrics = Self::for_role(&node.props().text.role);
        metrics = metrics.with_typography(&node.props().text.role, typography);
        metrics = with_document_typography(
            metrics,
            &node.props().text.role,
            typography.document_typography,
        );
        let top_padding = dimension_px(&node.props().common.padding.top);
        if node.props().text.role == "code" && top_padding > 0 {
            metrics.top_margin = top_padding;
        }
        let explicit_height = dimension_px(&node.props().common.height);
        if explicit_height > 0 {
            metrics.background_height = explicit_height;
        }
        metrics
    }

    pub(super) fn with_typography(
        mut self,
        role: &str,
        typography: UiTreeDocumentTypography,
    ) -> Self {
        if is_heading_role(role) {
            self.scale_document_text_font(
                compact_heading_font_size(role, typography.body_font_size),
                compact_heading_line_height(role),
            );
            if is_long_heading_2_role(role) {
                self.add_scaled_long_heading_2_top_margin(typography.body_font_size);
            }
            if is_html_role(role) {
                self.add_scaled_top_margin(typography.body_font_size);
            }
            return self;
        }
        match role {
            "alert" => {
                self.scale_document_text_font(typography.body_font_size, COMPACT_ALERT_LINE_HEIGHT);
            }
            "code" | "table" => {
                self.scale_document_font(typography.code_font_size / CODE_FONT_SIZE);
            }
            role if is_document_body_role(role) => {
                if is_preview_html_body_role(role) {
                    self.scale_document_text_font(
                        html_body_font_size(typography.body_font_size),
                        COMPACT_HTML_BODY_LINE_HEIGHT,
                    );
                } else {
                    self.scale_document_text_font(
                        typography.body_font_size,
                        COMPACT_BODY_LINE_HEIGHT,
                    );
                }
            }
            _ => {}
        }
        self
    }

    pub(super) fn add_scaled_top_margin(&mut self, font_size: f32) {
        if !font_size.is_finite() || font_size <= 0.0 {
            return;
        }
        self.top_margin = self.top_margin.saturating_add(scale_usize(
            HTML_EXPORT_SURFACE_TOP_MARGIN,
            font_size / BODY_FONT_SIZE,
        ));
    }

    pub(super) fn add_scaled_long_heading_2_top_margin(&mut self, font_size: f32) {
        if !font_size.is_finite() || font_size <= 0.0 {
            return;
        }
        self.top_margin = self.top_margin.saturating_add(scale_usize(
            KATANA_LONG_HEADING_2_TOP_MARGIN_PX,
            font_size / COMPACT_BODY_FONT_SIZE,
        ));
        self.highlight_height = self.line_height.saturating_sub(self.top_margin);
    }

    pub(super) fn scale_document_text_font(&mut self, font_size: f32, compact_line_height: usize) {
        if !font_size.is_finite() || font_size <= 0.0 {
            return;
        }
        let scale = font_size / BODY_FONT_SIZE;
        self.font_size *= scale;
        self.line_height =
            scaled_document_text_line_height(self.line_height, compact_line_height, font_size);
        self.line_box_height = self.line_height as f32;
        self.top_margin = scale_usize(self.top_margin, scale);
        self.background_height = self.line_height;
        self.highlight_height = self.line_height.saturating_sub(self.top_margin);
        self.underline_offset = underline_offset(self.font_size);
        self.strikethrough_offset = strikethrough_offset(self.font_size);
    }

    pub(super) fn scale_document_font(&mut self, scale: f32) {
        if !scale.is_finite() || scale <= 0.0 {
            return;
        }
        self.font_size *= scale;
        self.line_height = scale_usize(self.line_height, scale);
        self.line_box_height = self.line_height as f32;
        self.top_margin = scale_usize(self.top_margin, scale);
        self.background_height = scale_usize(self.background_height, scale);
        self.highlight_height = self.line_height.saturating_sub(self.top_margin);
        self.underline_offset = underline_offset(self.font_size);
        self.strikethrough_offset = strikethrough_offset(self.font_size);
    }

    pub(super) const fn document(font_size: f32, line_height: usize, top_margin: usize) -> Self {
        Self {
            font_size,
            line_height,
            line_box_height: line_height as f32,
            top_margin,
            baseline_from_line_box_top: None,
            background_height: line_height,
            highlight_height: line_height.saturating_sub(top_margin),
            underline_offset: underline_offset(font_size),
            strikethrough_offset: strikethrough_offset(font_size),
            raster_vertical_scale: 1.0,
        }
    }
}
