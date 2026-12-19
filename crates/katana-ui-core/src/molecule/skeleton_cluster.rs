use crate::atom::{Skeleton, SkeletonAnimation, SkeletonShape, SkeletonSize};

use crate::render_model::{UiDimension, UiLoadingProps, UiNode, UiNodeKind, UiStateId, UiTone};

use serde::{Deserialize, Serialize};

const CARD_MEDIA_WIDTH_PX: u16 = 280;

const CARD_MEDIA_HEIGHT_PX: u16 = 140;

const CARD_SUMMARY_LINE_COUNT: usize = 2;

const CARD_SUMMARY_LAST_LINE_RATIO: f32 = 0.72;

const LIST_ROW_AVATAR_SIZE_PX: u16 = 40;

const LIST_ROW_LINE_COUNT: usize = 2;

const LIST_ROW_LAST_LINE_RATIO: f32 = 0.64;

const MESSAGE_AVATAR_SIZE_PX: u16 = 36;

const MESSAGE_BODY_LINE_COUNT: usize = 2;

const MESSAGE_BODY_LAST_LINE_RATIO: f32 = 0.78;

const MESSAGE_META_WIDTH_PERCENT: u16 = 42;

const PARAGRAPH_LINE_COUNT: usize = 5;

const PARAGRAPH_LAST_LINE_RATIO: f32 = 0.65;

const IMAGE_CARD_IMAGE_WIDTH_PX: u16 = 320;

const IMAGE_CARD_IMAGE_HEIGHT_PX: u16 = 180;

const IMAGE_CARD_TITLE_LINE_COUNT: usize = 2;

const IMAGE_CARD_TITLE_LAST_LINE_RATIO: f32 = 0.68;

const IMAGE_CARD_META_WIDTH_PERCENT: u16 = 52;

const CODE_BLOCK_LINE_WIDTH_PERCENTAGES: [u16; PARAGRAPH_LINE_COUNT] = [100, 92, 76, 88, 64];

const LINE_THICKNESS_PX: f32 = 12.0;

const LINE_HEIGHT_PX: u16 = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkeletonClusterPreset {
    ListRow,
    Message,
    Card,
    Paragraph,
    CodeBlock,
    ImageCard,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkeletonCluster {
    label: String,
    state_id: UiStateId,
    preset: SkeletonClusterPreset,
    items: Vec<Skeleton>,
    live_region_label: String,
    reduced_motion: bool,
}

fn circle(label: &str, size: u16) -> Skeleton {
    Skeleton::new(label, SkeletonShape::Circle)
        .size(SkeletonSize::Fixed {
            width: UiDimension::px(size),
            height: UiDimension::px(size),
        })
        .tone(UiTone::Neutral)
        .animation(SkeletonAnimation::Pulse)
}

fn text(label: &str, lines: usize, last_line_ratio: f32) -> Skeleton {
    Skeleton::new(
        label,
        SkeletonShape::Text {
            lines,
            last_line_ratio,
        },
    )
    .animation(SkeletonAnimation::Shimmer)
}

fn line(label: &str, width_percent: u16) -> Skeleton {
    Skeleton::new(
        label,
        SkeletonShape::Line {
            thickness: LINE_THICKNESS_PX,
        },
    )
    .size(SkeletonSize::Fixed {
        width: UiDimension::percent(width_percent),
        height: UiDimension::px(LINE_HEIGHT_PX),
    })
}

#[path = "skeleton_cluster/cluster.rs"]
mod cluster;
