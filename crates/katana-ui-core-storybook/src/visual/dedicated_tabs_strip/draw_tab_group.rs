use super::{
    CLOSE_ICON_X_OFFSET, CLOSE_ICON_Y_OFFSET, Canvas, GROUP_DOT_SIZE, GROUP_DOT_X, GROUP_DOT_Y,
    GROUP_TEXT_X, GROUP_UNDERLINE_HEIGHT, PIN_ICON_X_OFFSET, PIN_ICON_Y_OFFSET, Rect,
    TAB_A11Y_MARKER_RIGHT_OFFSET, TAB_CLOSE_AREA, TAB_CLOSE_SIZE, TAB_HEIGHT,
    TAB_METADATA_MARKER_SIZE, TAB_METADATA_MARKER_Y, TAB_TOOLTIP_MARKER_RIGHT_OFFSET,
    TabsScreenTab, TextBox, TextRenderer, VisualPalette, common, draw_pin_icon, m, rect_to_common,
};

pub(super) fn draw_tab_action_icon(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    tab: &TabsScreenTab,
    x: usize,
    y: usize,
    width: usize,
) {
    let icon_x = x + width - TAB_CLOSE_AREA;
    if tab.pinned {
        draw_pin_icon(
            canvas,
            icon_x + PIN_ICON_X_OFFSET,
            y + PIN_ICON_Y_OFFSET,
            palette.muted,
        );
        return;
    }
    if !tab.closeable {
        return;
    }
    common::cross_icon(
        canvas,
        icon_x + CLOSE_ICON_X_OFFSET,
        y + CLOSE_ICON_Y_OFFSET,
        TAB_CLOSE_SIZE,
        palette.muted,
    );
}

pub(super) fn draw_tab_metadata_markers(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    tab: &TabsScreenTab,
    x: usize,
    y: usize,
    width: usize,
) {
    if tab.tooltip.is_some() {
        common::fill(
            canvas,
            Rect::new(
                x + width - TAB_TOOLTIP_MARKER_RIGHT_OFFSET,
                y + TAB_METADATA_MARKER_Y,
                TAB_METADATA_MARKER_SIZE,
                TAB_METADATA_MARKER_SIZE,
            ),
            palette.muted,
        );
    }
    if tab.accessibility_label.is_some() {
        common::fill(
            canvas,
            Rect::new(
                x + width - TAB_A11Y_MARKER_RIGHT_OFFSET,
                y + TAB_METADATA_MARKER_Y,
                TAB_METADATA_MARKER_SIZE,
                TAB_METADATA_MARKER_SIZE,
            ),
            palette.accent,
        );
    }
}

pub(super) fn draw_group_underline(
    canvas: &mut Canvas,
    tab: &TabsScreenTab,
    x: usize,
    y: usize,
    width: usize,
) {
    if tab.group_id.is_none() {
        return;
    }
    common::fill(
        canvas,
        Rect::new(
            x,
            y + TAB_HEIGHT - GROUP_UNDERLINE_HEIGHT,
            width,
            GROUP_UNDERLINE_HEIGHT,
        ),
        common::TOKEN,
    );
}

pub(super) fn draw_group_header(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    title: &str,
    color: u32,
    rect: super::super::layout_metrics::LayoutRect,
) {
    common::fill(canvas, rect_to_common(rect), palette.panel);
    common::outline(canvas, palette, rect_to_common(rect));
    common::fill(
        canvas,
        Rect::new(
            rect.x + GROUP_DOT_X,
            rect.y + GROUP_DOT_Y,
            GROUP_DOT_SIZE,
            GROUP_DOT_SIZE,
        ),
        color,
    );
    text.draw_in_box(
        canvas,
        title,
        TextBox::new(
            rect.x + GROUP_TEXT_X,
            rect.y,
            rect.width.saturating_sub(GROUP_TEXT_X),
            rect.height,
        ),
        m::FONT_7,
        palette.text,
    );
}
