use super::{
    ALERT_TOP_MARGIN, BODY_FONT_SIZE, BODY_LINE_HEIGHT, BODY_TOP_MARGIN, CODE_FONT_SIZE,
    CODE_LINE_HEIGHT, CODE_TOP_MARGIN, EXPORT_HEADING_2_FONT_SIZE, EXPORT_HEADING_2_LINE_HEIGHT,
    EXPORT_HEADING_2_TOP_MARGIN, EXPORT_HEADING_3_FONT_SIZE, EXPORT_HEADING_3_LINE_HEIGHT,
    EXPORT_HEADING_3_TOP_MARGIN, EXPORT_HEADING_FONT_SIZE, EXPORT_HEADING_LINE_HEIGHT,
    HEADING_2_FONT_SIZE, HEADING_2_LINE_HEIGHT, HEADING_2_TOP_MARGIN, HEADING_3_FONT_SIZE,
    HEADING_3_LINE_HEIGHT, HEADING_3_TOP_MARGIN, HEADING_FONT_SIZE, HEADING_LINE_HEIGHT,
    HEADING_TOP_MARGIN, TABLE_FONT_SIZE, TABLE_LINE_HEIGHT, UI_FONT_SIZE, UI_HIGHLIGHT_HEIGHT,
    UI_LINE_HEIGHT, UI_TOP_MARGIN, UiTreeTextMetrics, is_document_body_role,
    is_export_heading_1_role, is_export_heading_2_role, is_export_heading_3_role,
    is_heading_1_role, is_heading_2_role, is_heading_3_role, strikethrough_offset,
    underline_offset,
};

impl UiTreeTextMetrics {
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

    pub(super) const fn ui() -> Self {
        Self {
            font_size: UI_FONT_SIZE,
            line_height: UI_LINE_HEIGHT,
            line_box_height: UI_LINE_HEIGHT as f32,
            top_margin: UI_TOP_MARGIN,
            baseline_from_line_box_top: None,
            background_height: UI_LINE_HEIGHT,
            highlight_height: UI_HIGHLIGHT_HEIGHT,
            underline_offset: underline_offset(UI_FONT_SIZE),
            strikethrough_offset: strikethrough_offset(UI_FONT_SIZE),
            raster_vertical_scale: 1.0,
        }
    }
}
