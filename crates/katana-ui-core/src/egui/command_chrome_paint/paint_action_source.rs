use super::{
    ACTION_PADDING_PX, ActionPaintSource, CommandChromePaintOperation, CommandChromePaintPlan,
    CommandChromePaintStyle, DropdownPaintSource, DropdownPresentation, EguiCommandChromeDrawLayer,
    EguiCommandChromeFrameRecord, RGBA_CHANNEL_COUNT, RenderedAction, RgbaTextureCache, UiRect,
    action_fill, fill, raster_bounds, render, texture, texture_from_raster,
};

pub(in super::super) fn paint_command_chrome(
    ui: &egui::Ui,
    cache: &mut RgbaTextureCache,
    plan: &CommandChromePaintPlan,
) {
    render::paint_command_chrome(ui, cache, plan);
}

impl ActionPaintSource {
    pub(in super::super) fn new(
        primary_bounds: UiRect,
        secondary_bounds: Option<UiRect>,
        primary_hovered: bool,
        secondary_hovered: bool,
        disabled: bool,
        rendered: RenderedAction,
    ) -> Self {
        Self {
            primary_bounds,
            secondary_bounds,
            primary_hovered,
            secondary_hovered,
            disabled,
            rendered,
        }
    }
}

impl DropdownPaintSource {
    pub(in super::super) fn new(
        bounds: UiRect,
        background_rgba: [u8; RGBA_CHANNEL_COUNT],
        actions: Vec<ActionPaintSource>,
    ) -> Self {
        Self {
            bounds,
            background_rgba,
            actions,
        }
    }
}

pub(in super::super) fn build_toolbar_paint_plan(
    record: &EguiCommandChromeFrameRecord,
    actions: &[ActionPaintSource],
    dropdown: Option<&DropdownPresentation>,
    style: &CommandChromePaintStyle,
) -> CommandChromePaintPlan {
    let mut operations = Vec::new();
    for action in actions {
        append_action_operations(&mut operations, record.bounds, action, style);
    }
    if let Some(dropdown) = dropdown {
        operations.push(fill(
            dropdown.paint.bounds,
            dropdown.paint.bounds,
            dropdown.paint.background_rgba,
        ));
        for action in &dropdown.paint.actions {
            append_action_operations(&mut operations, dropdown.paint.bounds, action, style);
        }
    }
    CommandChromePaintPlan {
        surface_bounds: plan_surface_bounds(record.bounds, &operations),
        operations,
    }
}

pub(in super::super) fn plan_surface_bounds(
    toolbar_bounds: UiRect,
    operations: &[CommandChromePaintOperation],
) -> UiRect {
    operations.iter().fold(toolbar_bounds, |bounds, operation| {
        union_bounds(bounds, operation.clip_bounds)
    })
}

pub(in super::super) fn union_bounds(left: UiRect, right: UiRect) -> UiRect {
    let x = left.x.min(right.x);
    let y = left.y.min(right.y);
    let right_edge = left
        .x
        .saturating_add_unsigned(left.width)
        .max(right.x.saturating_add_unsigned(right.width));
    let bottom_edge = left
        .y
        .saturating_add_unsigned(left.height)
        .max(right.y.saturating_add_unsigned(right.height));
    UiRect::new(
        x,
        y,
        u32::try_from(right_edge.saturating_sub(x)).unwrap_or_default(),
        u32::try_from(bottom_edge.saturating_sub(y)).unwrap_or_default(),
    )
}

pub(super) fn append_action_operations(
    operations: &mut Vec<CommandChromePaintOperation>,
    clip_bounds: UiRect,
    action: &ActionPaintSource,
    style: &CommandChromePaintStyle,
) {
    operations.push(fill(
        clip_bounds,
        action.primary_bounds,
        action_fill(action.disabled, action.primary_hovered, style),
    ));
    if let Some(secondary_bounds) = action.secondary_bounds {
        operations.push(fill(
            clip_bounds,
            secondary_bounds,
            action_fill(action.disabled, action.secondary_hovered, style),
        ));
    }
    append_texture_operations(
        operations,
        clip_bounds,
        action.primary_bounds,
        &action.rendered,
    );
}

pub(super) fn append_texture_operations(
    operations: &mut Vec<CommandChromePaintOperation>,
    clip_bounds: UiRect,
    action_bounds: UiRect,
    rendered: &RenderedAction,
) {
    let mut x = action_bounds.x.saturating_add_unsigned(ACTION_PADDING_PX);
    if let Some(icon) = &rendered.icon {
        let bounds = raster_bounds(x, action_bounds, icon);
        x = x.saturating_add_unsigned(icon.width);
        operations.push(texture(
            EguiCommandChromeDrawLayer::IconTexture,
            clip_bounds,
            bounds,
            texture_from_raster(icon),
        ));
    }
    if let Some(label) = &rendered.label {
        operations.push(texture(
            EguiCommandChromeDrawLayer::TextTexture,
            clip_bounds,
            raster_bounds(x, action_bounds, label),
            texture_from_raster(label),
        ));
    }
}
