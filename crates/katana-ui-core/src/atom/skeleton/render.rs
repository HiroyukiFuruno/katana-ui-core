use super::{Skeleton, SkeletonAnimation, SkeletonAspectRatio, SkeletonShape, SkeletonSize};

use crate::render_model::{
    UiBorder, UiDimension, UiInteractionState, UiLoadingProps, UiNode, UiNodeKind,
    UiSkeletonAnimation, UiSkeletonProps, UiSkeletonShape,
};

const DEFAULT_TEXT_LINE_HEIGHT_PX: u16 = 12;

const DEFAULT_LINE_GAP_PX: u16 = 8;

const DEFAULT_CIRCLE_SIZE_PX: u16 = 40;

const DEFAULT_RECT_WIDTH_PX: u16 = 160;

const DEFAULT_RECT_HEIGHT_PX: u16 = 80;

const DEFAULT_LINE_WIDTH_PERCENT: u16 = 100;

const FULL_PERCENT: u8 = 100;

const ZERO_ASPECT_RATIO: u16 = 0;

const PERCENT_SCALE: f32 = 100.0;

pub(super) fn state(value: &Skeleton) -> UiInteractionState {
    let raw = format!("{:?}", value.animation);
    let effective = format!("{:?}", value.effective_animation());
    UiInteractionState {
        reduced_motion: value.reduced_motion,
        value: if value.reduced_motion && value.animation != value.effective_animation() {
            format!("downgraded:{raw}->{effective}")
        } else {
            effective
        },
        ..UiInteractionState::default()
    }
}

fn apply_accessibility(node: UiNode, label: &str) -> UiNode {
    if label.is_empty() {
        node
    } else {
        node.accessibility_label(label)
    }
}

fn apply_default_shape_size(node: UiNode, shape: SkeletonShape) -> UiNode {
    match shape {
        SkeletonShape::Rect => node
            .width(UiDimension::px(DEFAULT_RECT_WIDTH_PX))
            .height(UiDimension::px(DEFAULT_RECT_HEIGHT_PX)),
        SkeletonShape::Circle => node
            .width(UiDimension::px(DEFAULT_CIRCLE_SIZE_PX))
            .height(UiDimension::px(DEFAULT_CIRCLE_SIZE_PX)),
        SkeletonShape::Line { thickness } => node
            .width(UiDimension::percent(DEFAULT_LINE_WIDTH_PERCENT))
            .height(UiDimension::px(thickness_px(thickness))),
        SkeletonShape::Text { lines, .. } => node.height(UiDimension::px(text_height_px(lines))),
    }
}

fn shape_class(value: SkeletonShape) -> String {
    match value {
        SkeletonShape::Rect => "Rect".to_string(),
        SkeletonShape::Circle => "Circle".to_string(),
        SkeletonShape::Line { .. } => "Line".to_string(),
        SkeletonShape::Text { .. } => "Text".to_string(),
    }
}

fn text_height_px(lines: usize) -> u16 {
    let line_count = u16::try_from(lines).unwrap_or(u16::MAX);
    line_count
        .saturating_mul(DEFAULT_TEXT_LINE_HEIGHT_PX)
        .saturating_add(
            line_count
                .saturating_sub(1)
                .saturating_mul(DEFAULT_LINE_GAP_PX),
        )
}

#[path = "render/node_percent_ratio.rs"]
mod node_percent_ratio;
use node_percent_ratio::thickness_px;
