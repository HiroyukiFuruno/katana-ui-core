use super::{
    Canvas, FIELD_HEIGHT, FIELD_X, FIELD_Y, INPUT_ICON_BUTTONS_PRESET_INDEX,
    INPUT_LEADING_ICON_PRESET_INDEX, INPUT_PLACEHOLDER_PRESET_INDEX, INPUT_READONLY_PRESET_INDEX,
    INPUT_RESERVED_SLOT_PRESET_INDEX, LayoutRect, LeadingSlotMode, PLACEHOLDER_TEXT,
    SEARCH_ICON_CIRCLE_CENTER, SEARCH_ICON_CIRCLE_RADIUS, SEARCH_ICON_LEFT_IN_FIELD,
    SEARCH_ICON_LINE_END, SEARCH_ICON_LINE_START, SEARCH_ICON_SOURCE_VIEWBOX_SIZE,
    SEARCH_ICON_STROKE_WIDTH, SEARCH_ICON_VIEWBOX_SIZE, SOURCE_PIXEL_CENTER_OFFSET,
    TextInputChrome, VisualPalette,
};

impl TextInputChrome {
    pub(in super::super) const fn plain() -> Self {
        Self {
            leading_slot: LeadingSlotMode::None,
            trailing_icon_buttons: false,
            readonly: false,
            placeholder: None,
        }
    }

    pub(in super::super) const fn search() -> Self {
        Self {
            leading_slot: LeadingSlotMode::SearchIcon,
            trailing_icon_buttons: false,
            readonly: false,
            placeholder: None,
        }
    }

    pub(in super::super) const fn leading_slot_reserved(&self) -> bool {
        !matches!(self.leading_slot, LeadingSlotMode::None)
    }
}

pub(in super::super) fn draw_leading_slot(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    x: usize,
    y: usize,
    mode: LeadingSlotMode,
) {
    if mode != LeadingSlotMode::SearchIcon {
        return;
    }
    draw_storybook_search_svg_icon(canvas, palette, x, y);
}

pub(in super::super) const fn chrome_for_preset(index: usize) -> TextInputChrome {
    match index {
        INPUT_READONLY_PRESET_INDEX => TextInputChrome {
            readonly: true,
            ..TextInputChrome::plain()
        },
        INPUT_PLACEHOLDER_PRESET_INDEX => TextInputChrome {
            placeholder: Some(PLACEHOLDER_TEXT),
            ..TextInputChrome::plain()
        },
        INPUT_RESERVED_SLOT_PRESET_INDEX => TextInputChrome {
            leading_slot: LeadingSlotMode::Reserved,
            ..TextInputChrome::plain()
        },
        INPUT_LEADING_ICON_PRESET_INDEX => TextInputChrome {
            leading_slot: LeadingSlotMode::SearchIcon,
            ..TextInputChrome::plain()
        },
        INPUT_ICON_BUTTONS_PRESET_INDEX => TextInputChrome {
            leading_slot: LeadingSlotMode::SearchIcon,
            trailing_icon_buttons: true,
            ..TextInputChrome::plain()
        },
        _ => TextInputChrome::plain(),
    }
}

pub(super) fn draw_storybook_search_svg_icon(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    x: usize,
    y: usize,
) {
    let icon = search_icon_visual_rect(x, y);
    draw_stroked_circle(
        canvas,
        icon.x,
        icon.y,
        SEARCH_ICON_CIRCLE_CENTER,
        SEARCH_ICON_CIRCLE_RADIUS,
        palette.muted,
    );
    draw_diagonal_handle(canvas, icon.x, icon.y, palette.muted);
}

pub(super) fn draw_stroked_circle(
    canvas: &mut Canvas,
    x: usize,
    y: usize,
    center: f32,
    radius: f32,
    color: u32,
) {
    for current_y in 0..SEARCH_ICON_VIEWBOX_SIZE {
        for current_x in 0..SEARCH_ICON_VIEWBOX_SIZE {
            let dx = source_coordinate(current_x) - center;
            let dy = source_coordinate(current_y) - center;
            let distance_squared = dx.mul_add(dx, dy * dy);
            let half_stroke = SEARCH_ICON_STROKE_WIDTH / 2.0;
            let outer = (radius + half_stroke) * (radius + half_stroke);
            let inner = (radius - half_stroke) * (radius - half_stroke);
            if distance_squared >= inner && distance_squared <= outer {
                canvas.set(x + current_x, y + current_y, color);
            }
        }
    }
}

pub(super) fn draw_diagonal_handle(canvas: &mut Canvas, x: usize, y: usize, color: u32) {
    let start = scaled_source_coordinate(SEARCH_ICON_LINE_START);
    let end = scaled_source_coordinate(SEARCH_ICON_LINE_END);
    let stroke = scaled_source_coordinate(SEARCH_ICON_STROKE_WIDTH).max(1);
    for offset in 0..=(end - start) {
        canvas.fill_rect(
            x + start + offset,
            y + start + offset,
            stroke,
            stroke,
            color,
        );
    }
}

pub(super) fn source_coordinate(target_pixel: usize) -> f32 {
    (target_pixel as f32 + SOURCE_PIXEL_CENTER_OFFSET) * SEARCH_ICON_SOURCE_VIEWBOX_SIZE
        / SEARCH_ICON_VIEWBOX_SIZE as f32
}

pub(super) fn scaled_source_coordinate(source: f32) -> usize {
    (source * SEARCH_ICON_VIEWBOX_SIZE as f32 / SEARCH_ICON_SOURCE_VIEWBOX_SIZE).round() as usize
}

pub(super) fn search_icon_visual_rect(x: usize, y: usize) -> LayoutRect {
    LayoutRect::new(
        x + FIELD_X + SEARCH_ICON_LEFT_IN_FIELD,
        y + FIELD_Y + (FIELD_HEIGHT - SEARCH_ICON_VIEWBOX_SIZE).div_ceil(2),
        SEARCH_ICON_VIEWBOX_SIZE,
        SEARCH_ICON_VIEWBOX_SIZE,
    )
}

#[cfg(test)]
pub(in crate::visual) fn search_icon_visual_rect_for_test(x: usize, y: usize) -> LayoutRect {
    search_icon_visual_rect(x, y)
}

#[cfg(test)]
pub(in crate::visual) fn search_svg_fixture_for_test() -> &'static str {
    crate::storybook_svg_fixtures::SEARCH_SVG
}
