use super::{
    Canvas, DIRTY_RIGHT_OFFSET, DIRTY_SIZE, DIRTY_Y_OFFSET, Rect, STRIP_HEIGHT, STRIP_WIDTH,
    STRIP_X, STRIP_Y, TAB_CLOSE_AREA, TAB_HEIGHT, TAB_ICON_LABEL_GAP, TAB_ICON_SIZE,
    TAB_ICON_X_OFFSET, TAB_ICON_Y_OFFSET, TAB_LABEL_X, TONE_WARNING, TabsLayoutItem,
    TabsScreenState, TabsScreenTab, TextBox, TextRenderer, VisualPalette, common,
    draw_group_header, draw_group_underline, draw_tab_action_icon, draw_tab_metadata_markers,
    layout_items, m,
};

pub(in super::super) fn draw_strip(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    state: &TabsScreenState,
    hovered: bool,
    x: usize,
    y: usize,
) {
    let strip = Rect::new(x + STRIP_X, y + STRIP_Y, STRIP_WIDTH, STRIP_HEIGHT);
    common::fill(canvas, strip, palette.surface);
    common::outline(canvas, palette, strip);
    if hovered {
        canvas.stroke_rect(
            strip.x,
            strip.y,
            strip.width,
            strip.height,
            palette.hover_border,
        );
    }
    canvas.with_clip(strip.x, strip.y, strip.width, strip.height, &mut |canvas| {
        for item in layout_items(x, y, state) {
            match item {
                TabsLayoutItem::GroupHeader {
                    title, color, rect, ..
                } => {
                    draw_group_header(canvas, text, palette, title, color, rect);
                }
                TabsLayoutItem::Tab { tab, rect } => {
                    draw_tab(canvas, text, palette, state, tab, rect);
                }
            }
        }
    });
}

pub(super) fn draw_tab(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    state: &TabsScreenState,
    tab: &TabsScreenTab,
    rect: super::super::layout_metrics::LayoutRect,
) {
    let active = state.active_tab_id == tab.id;
    common::fill(canvas, rect_to_common(rect), palette.panel);
    common::outline(canvas, palette, rect_to_common(rect));
    if active {
        common::fill(
            canvas,
            Rect::new(rect.x, rect.y + TAB_HEIGHT - 2, rect.width, 2),
            palette.accent,
        );
    }
    if state.focused_tab_id.as_deref() == Some(tab.id.as_str()) {
        canvas.stroke_rect(
            rect.x,
            rect.y,
            rect.width,
            rect.height,
            palette.hover_border,
        );
    }
    draw_tab_tone(canvas, tab, rect.x, rect.y, rect.width);
    draw_tab_icon(canvas, palette, tab, rect.x, rect.y);
    draw_tab_action_icon(canvas, palette, tab, rect.x, rect.y, rect.width);
    draw_tab_metadata_markers(canvas, palette, tab, rect.x, rect.y, rect.width);
    draw_tab_label(canvas, text, tab, rect.x, rect.y, rect.width, palette.text);
    draw_dirty_dot(canvas, tab, rect.x, rect.y, rect.width);
    draw_group_underline(canvas, tab, rect.x, rect.y, rect.width);
}

pub(super) fn draw_tab_icon(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    tab: &TabsScreenTab,
    x: usize,
    y: usize,
) {
    if !tab.icon_visible {
        return;
    }
    common::outline(
        canvas,
        palette,
        Rect::new(
            x + TAB_ICON_X_OFFSET,
            y + TAB_ICON_Y_OFFSET,
            TAB_ICON_SIZE,
            TAB_ICON_SIZE,
        ),
    );
}

pub(super) fn draw_tab_tone(
    canvas: &mut Canvas,
    tab: &TabsScreenTab,
    x: usize,
    y: usize,
    width: usize,
) {
    if tab.tone != "warning" {
        return;
    }
    common::fill(canvas, Rect::new(x, y, width, 2), TONE_WARNING);
}

pub(super) fn draw_tab_label(
    canvas: &mut Canvas,
    text: &TextRenderer,
    tab: &TabsScreenTab,
    x: usize,
    y: usize,
    width: usize,
    color: u32,
) {
    let label_x = if tab.icon_visible {
        TAB_LABEL_X + TAB_ICON_SIZE + TAB_ICON_LABEL_GAP
    } else {
        TAB_LABEL_X
    };
    let label_width = width.saturating_sub(TAB_CLOSE_AREA + label_x);
    canvas.with_clip(x + label_x, y, label_width, TAB_HEIGHT, &mut |canvas| {
        text.draw_in_box(
            canvas,
            tab.title.as_str(),
            TextBox::new(x + label_x, y, label_width, TAB_HEIGHT),
            m::FONT_8,
            color,
        );
    });
}

pub(super) fn draw_dirty_dot(
    canvas: &mut Canvas,
    tab: &TabsScreenTab,
    x: usize,
    y: usize,
    width: usize,
) {
    if !tab.dirty {
        return;
    }
    common::fill(
        canvas,
        Rect::new(
            x + width - DIRTY_RIGHT_OFFSET,
            y + DIRTY_Y_OFFSET,
            DIRTY_SIZE,
            DIRTY_SIZE,
        ),
        common::DANGER,
    );
}

pub(super) fn rect_to_common(rect: super::super::layout_metrics::LayoutRect) -> Rect {
    Rect::new(rect.x, rect.y, rect.width, rect.height)
}
