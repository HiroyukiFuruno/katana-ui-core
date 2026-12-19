use super::{
    ALERT_BODY_TEXT_X_OFFSET, ALERT_TITLE_TEXT_X_OFFSET, Canvas, DIAGRAM_CONTROL_SPACER_HEIGHT,
    DIAGRAM_CONTROL_SPACER_WIDTH, DIAGRAM_CONTROL_SPACER_Y_OFFSET, HTML_ALIGNMENT_ORIGIN_OFFSET_PX,
    QUOTE_INDENT, UiNode, UiTreeCanvasPalette, UiTreeRenderArea, UiTreeTextMetrics,
    UiTreeTextRoleRenderer, alert_accent, code_text_padding_left, dimension_px, draw_alert,
    draw_code, draw_heading, draw_list_marker, draw_media_error, draw_quote, draw_table,
    quote_depth, quote_text_padding_left, remaining_width,
};

impl UiTreeTextRoleRenderer {
    pub(in super::super) fn draw_background(
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
        metrics: UiTreeTextMetrics,
    ) {
        match node.props().text.role.as_str() {
            role if role.starts_with("heading") => {
                draw_heading(canvas, node, x, y, area, palette, metrics)
            }
            "code" => draw_code(canvas, node, x, y, area, palette, metrics),
            "table" => draw_table(canvas, x, y, area, palette, metrics),
            "alert" => draw_alert(canvas, node, x, y, area, palette, metrics),
            "blockquote" => draw_quote(canvas, node, x, y, area, palette, metrics),
            "footnote" => {}
            "list-marker" => draw_list_marker(canvas, node, x, y, palette, metrics),
            "media-pending" => {
                canvas.fill_rect(
                    x,
                    y,
                    remaining_width(area, x),
                    metrics.background_height,
                    palette.pending_background,
                );
            }
            "media-error" => draw_media_error(canvas, x, y, area, palette, metrics),
            "diagram-control-spacer" => {
                canvas.fill_rect(
                    x,
                    y.saturating_add(DIAGRAM_CONTROL_SPACER_Y_OFFSET),
                    DIAGRAM_CONTROL_SPACER_WIDTH,
                    DIAGRAM_CONTROL_SPACER_HEIGHT,
                    palette.muted_border,
                );
            }
            _ => {}
        }
    }

    pub(in super::super) fn aligned_x(
        node: &UiNode,
        x: usize,
        area: UiTreeRenderArea,
        width: usize,
    ) -> isize {
        match node.props().text.role.as_str() {
            "code" if code_text_padding_left(node) > 0 => {
                x.saturating_add(quote_depth(node).saturating_mul(QUOTE_INDENT))
                    .saturating_add(code_text_padding_left(node)) as isize
            }
            "blockquote" if quote_text_padding_left(node) > 0 => {
                x.saturating_add(quote_depth(node).saturating_mul(QUOTE_INDENT))
                    .saturating_add(quote_text_padding_left(node)) as isize
            }
            "blockquote" => {
                x.saturating_add(quote_depth(node).saturating_mul(QUOTE_INDENT)) as isize
            }
            role if is_center_aligned_role(role) => {
                let alignment_width = alignment_width(node, area);
                x as isize
                    + (alignment_width as isize - width as isize) / 2
                    + html_alignment_origin_offset(role)
            }
            role if is_right_aligned_role(role) => {
                let alignment_width = alignment_width(node, area);
                x as isize + alignment_width as isize - width as isize
                    + html_alignment_origin_offset(role)
            }
            _ => x as isize,
        }
    }

    pub(in super::super) fn line_color(
        node: &UiNode,
        palette: UiTreeCanvasPalette,
        line_index: usize,
    ) -> u32 {
        if node.props().text.role == "alert" && line_index == 0 {
            return alert_accent(node, palette);
        }
        palette.text
    }

    pub(in super::super) fn line_bold(node: &UiNode, line_index: usize) -> bool {
        let role = node.props().text.role.as_str();
        (role == "alert" && line_index == 0) || is_strong_heading_text_role(role)
    }

    pub(in super::super) fn line_x(
        node: &UiNode,
        origin_x: usize,
        x: usize,
        area: UiTreeRenderArea,
        width: usize,
        line_index: usize,
    ) -> isize {
        if node.props().text.role == "alert" {
            return origin_x.saturating_add(if line_index == 0 {
                ALERT_TITLE_TEXT_X_OFFSET
            } else {
                ALERT_BODY_TEXT_X_OFFSET
            }) as isize;
        }
        Self::aligned_x(node, x, area, width)
    }
}

pub(super) fn is_center_aligned_role(role: &str) -> bool {
    matches!(role, "html-centered" | "html-centered-preview") || role.ends_with("-html-centered")
}

pub(super) fn is_right_aligned_role(role: &str) -> bool {
    matches!(role, "html-right" | "html-right-preview") || role.ends_with("-html-right")
}

pub(super) fn is_strong_heading_text_role(role: &str) -> bool {
    matches!(
        role,
        "heading-export" | "heading-2-export" | "heading-3-export"
    )
}

pub(super) fn html_alignment_origin_offset(role: &str) -> isize {
    if role.starts_with("html-") || role.contains("-html-") {
        return HTML_ALIGNMENT_ORIGIN_OFFSET_PX;
    }
    0
}

pub(super) fn alignment_width(node: &UiNode, area: UiTreeRenderArea) -> usize {
    let requested = dimension_px(&node.props().common.width);
    if requested > 0 {
        return requested;
    }
    area.width
}
