use super::{
    ALERT_TOP_MARGIN, BODY_FONT_SIZE, BODY_LINE_HEIGHT, BODY_TOP_MARGIN, CODE_FONT_SIZE,
    CODE_LINE_HEIGHT, CODE_TOP_MARGIN, COMPACT_ALERT_LINE_HEIGHT, COMPACT_BODY_FONT_SIZE,
    COMPACT_BODY_LINE_HEIGHT, COMPACT_HTML_BODY_LINE_HEIGHT, EXPORT_HEADING_2_FONT_SIZE,
    EXPORT_HEADING_2_LINE_HEIGHT, EXPORT_HEADING_2_TOP_MARGIN, EXPORT_HEADING_3_FONT_SIZE,
    EXPORT_HEADING_3_LINE_HEIGHT, EXPORT_HEADING_3_TOP_MARGIN, EXPORT_HEADING_FONT_SIZE,
    EXPORT_HEADING_LINE_HEIGHT, HEADING_2_FONT_SIZE, HEADING_2_LINE_HEIGHT, HEADING_2_TOP_MARGIN,
    HEADING_3_FONT_SIZE, HEADING_3_LINE_HEIGHT, HEADING_3_TOP_MARGIN, HEADING_FONT_SIZE,
    HEADING_LINE_HEIGHT, HEADING_TOP_MARGIN, HTML_EXPORT_SURFACE_TOP_MARGIN,
    KATANA_LONG_HEADING_2_TOP_MARGIN_PX, MARKDOWN_HEADING_1_RASTER_VERTICAL_SCALE, TABLE_FONT_SIZE,
    TABLE_LINE_HEIGHT, UiNode, UiTreeDocumentTypography, UiTreeTextMetrics,
    compact_heading_font_size, compact_heading_line_height, dimension_px, html_body_font_size,
    is_document_body_role, is_export_heading_1_role, is_export_heading_2_role,
    is_export_heading_3_role, is_heading_1_role, is_heading_2_role, is_heading_3_role,
    is_heading_role, is_html_role, is_long_heading_2_role, is_preview_html_body_role, scale_usize,
    scaled_document_text_line_height, strikethrough_offset, underline_offset,
};

impl UiTreeTextMetrics {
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

    pub(super) fn for_role(role: &str) -> Self {
        if is_export_heading_1_role(role) {
            return Self::document(
                EXPORT_HEADING_FONT_SIZE,
                EXPORT_HEADING_LINE_HEIGHT,
                HEADING_TOP_MARGIN,
            );
        }
        if is_export_heading_2_role(role) {
            return Self::document(
                EXPORT_HEADING_2_FONT_SIZE,
                EXPORT_HEADING_2_LINE_HEIGHT,
                EXPORT_HEADING_2_TOP_MARGIN,
            );
        }
        if is_export_heading_3_role(role) {
            return Self::document(
                EXPORT_HEADING_3_FONT_SIZE,
                EXPORT_HEADING_3_LINE_HEIGHT,
                EXPORT_HEADING_3_TOP_MARGIN,
            );
        }
        if is_heading_2_role(role) {
            return Self::document(
                HEADING_2_FONT_SIZE,
                HEADING_2_LINE_HEIGHT,
                HEADING_2_TOP_MARGIN,
            );
        }
        if is_heading_3_role(role) {
            return Self::document(
                HEADING_3_FONT_SIZE,
                HEADING_3_LINE_HEIGHT,
                HEADING_3_TOP_MARGIN,
            );
        }
        if is_heading_1_role(role) {
            return Self::document(HEADING_FONT_SIZE, HEADING_LINE_HEIGHT, HEADING_TOP_MARGIN);
        }
        match role {
            "code" => Self::document(CODE_FONT_SIZE, CODE_LINE_HEIGHT, CODE_TOP_MARGIN),
            "table" => Self::document(TABLE_FONT_SIZE, TABLE_LINE_HEIGHT, CODE_TOP_MARGIN),
            "alert" => Self::document(BODY_FONT_SIZE, BODY_LINE_HEIGHT, ALERT_TOP_MARGIN),
            role if is_document_body_role(role) => {
                Self::document(BODY_FONT_SIZE, BODY_LINE_HEIGHT, BODY_TOP_MARGIN)
            }
            _ => Self::ui(),
        }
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
            if role == "heading" {
                self.raster_vertical_scale = MARKDOWN_HEADING_1_RASTER_VERTICAL_SCALE;
            }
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
        self.top_margin = scale_usize(self.top_margin, scale);
        self.background_height = self.line_height;
        self.highlight_height = self.line_height.saturating_sub(self.top_margin);
        self.underline_offset = underline_offset(self.font_size);
        self.strikethrough_offset = strikethrough_offset(self.font_size);
    }
}
