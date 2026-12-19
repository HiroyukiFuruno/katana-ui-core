use super::{
    ASPECT_RATIO_HEIGHT, ASPECT_RATIO_WIDTH, AVATAR_RADIUS_PX, AVATAR_SIZE_PX, COMPACT_RADIUS_PX,
    LARGE_LINE_THICKNESS_PX, LINE_THICKNESS_PX, RECT_RADIUS_PX, REDUCED_MOTION_LAST_LINE_RATIO,
    REDUCED_MOTION_LINE_COUNT, SKELETON_HEIGHT_PX, SKELETON_WIDTH_PX, SkeletonAnimation,
    StoryCatalog, StoryExample, TEXT_LAST_LINE_RATIO, TEXT_LINE_COUNT, UiDimension, UiTone,
    WARNING_RADIUS_PX, atom, layout, reduced_motion_skeleton, skeleton_preset_with_size,
};

pub(in super::super) fn skeleton() -> StoryExample {
    let (reduced_motion, logs) = reduced_motion_skeleton();
    StoryCatalog::interactive_story("skeleton", skeleton_variants(reduced_motion), logs)
}

pub(super) fn skeleton_variants(reduced_motion: atom::Skeleton) -> layout::Column {
    let variants = skeleton_shape_variants();
    let variants = skeleton_motion_variants(variants);
    skeleton_accessibility_variants(variants, reduced_motion)
}

pub(super) fn skeleton_shape_variants() -> layout::Column {
    layout::Column::new()
            .child(skeleton_preset(
                "shape variant shape=Circle size=44x44 animation=Pulse tone=Accent radius=22 reduced_motion=false accessibility_label=Loading avatar",
                atom::SkeletonShape::Circle,
                AVATAR_SIZE_PX,
                AVATAR_SIZE_PX,
                SkeletonAnimation::Pulse,
                UiTone::Accent,
                AVATAR_RADIUS_PX,
            ))
            .child(skeleton_preset(
                "text lines shape=Text lines=3 last_line_ratio=0.58 size=220x44 animation=Shimmer tone=Neutral radius=4 reduced_motion=false accessibility_label=Loading text lines",
                atom::SkeletonShape::Text {
                    lines: TEXT_LINE_COUNT,
                    last_line_ratio: TEXT_LAST_LINE_RATIO,
                },
                SKELETON_WIDTH_PX,
                SKELETON_HEIGHT_PX,
                SkeletonAnimation::Shimmer,
                UiTone::Neutral,
                COMPACT_RADIUS_PX,
            ))
            .child(skeleton_preset(
                "last line ratio shape=Text lines=2 last_line_ratio=0.62 size=220x44 animation=Shimmer tone=Neutral radius=4 reduced_motion=false accessibility_label=Loading compact paragraph",
                atom::SkeletonShape::Text {
                    lines: REDUCED_MOTION_LINE_COUNT,
                    last_line_ratio: REDUCED_MOTION_LAST_LINE_RATIO,
                },
                SKELETON_WIDTH_PX,
                SKELETON_HEIGHT_PX,
                SkeletonAnimation::Shimmer,
                UiTone::Neutral,
                COMPACT_RADIUS_PX,
            ))
            .child(skeleton_preset(
                "line thickness shape=Line thickness=12 size=220x44 animation=Wave tone=Success radius=4 reduced_motion=false accessibility_label=Loading thick line",
                atom::SkeletonShape::Line {
                    thickness: LARGE_LINE_THICKNESS_PX,
                },
                SKELETON_WIDTH_PX,
                SKELETON_HEIGHT_PX,
                SkeletonAnimation::Wave,
                UiTone::Success,
                COMPACT_RADIUS_PX,
            ))
}

pub(super) fn skeleton_motion_variants(variants: layout::Column) -> layout::Column {
    variants
            .child(skeleton_preset_with_size(
                "size fill shape=Rect size=Fill animation=Pulse tone=Neutral radius=8 reduced_motion=false accessibility_label=Loading fill block",
                atom::SkeletonShape::Rect,
                atom::SkeletonSize::Fill,
                SkeletonAnimation::Pulse,
                UiTone::Neutral,
                RECT_RADIUS_PX,
            ))
            .child(skeleton_preset(
                "animation wave shape=Line thickness=8 size=220x44 animation=Wave tone=Success radius=4 reduced_motion=false accessibility_label=Loading line",
                atom::SkeletonShape::Line {
                    thickness: LINE_THICKNESS_PX,
                },
                SKELETON_WIDTH_PX,
                SKELETON_HEIGHT_PX,
                SkeletonAnimation::Wave,
                UiTone::Success,
                COMPACT_RADIUS_PX,
            ))
            .child(skeleton_preset(
                "tone accent shape=Rect size=220x44 animation=Pulse tone=Accent radius=8 reduced_motion=false accessibility_label=Loading accent block",
                atom::SkeletonShape::Rect,
                SKELETON_WIDTH_PX,
                SKELETON_HEIGHT_PX,
                SkeletonAnimation::Pulse,
                UiTone::Accent,
                RECT_RADIUS_PX,
            ))
            .child(skeleton_preset(
                "radius round shape=Rect size=220x44 animation=Pulse tone=Warning radius=14 reduced_motion=false accessibility_label=Loading warning block",
                atom::SkeletonShape::Rect,
                SKELETON_WIDTH_PX,
                SKELETON_HEIGHT_PX,
                SkeletonAnimation::Pulse,
                UiTone::Warning,
                WARNING_RADIUS_PX,
            ))
}

pub(super) fn skeleton_accessibility_variants(
    variants: layout::Column,
    reduced_motion: atom::Skeleton,
) -> layout::Column {
    variants
            .child(reduced_motion)
            .child(skeleton_preset(
                "a11y label shape=Rect size=220x44 animation=Pulse tone=Neutral radius=8 reduced_motion=false accessibility_label=Loading profile placeholder",
                atom::SkeletonShape::Rect,
                SKELETON_WIDTH_PX,
                SKELETON_HEIGHT_PX,
                SkeletonAnimation::Pulse,
                UiTone::Neutral,
                RECT_RADIUS_PX,
            ))
            .child(
                skeleton_preset(
                    "aspect ratio shape=Rect size=220x44 animation=Shimmer tone=Neutral radius=8 reduced_motion=false aspect_ratio=16:9 accessibility_label=Loading media frame",
                    atom::SkeletonShape::Rect,
                    SKELETON_WIDTH_PX,
                    SKELETON_HEIGHT_PX,
                    SkeletonAnimation::Shimmer,
                    UiTone::Neutral,
                    RECT_RADIUS_PX,
                )
                .aspect_ratio(ASPECT_RATIO_WIDTH, ASPECT_RATIO_HEIGHT),
            )
}

pub(super) fn skeleton_preset(
    label: &'static str,
    shape: atom::SkeletonShape,
    width_px: u16,
    height_px: u16,
    animation: SkeletonAnimation,
    tone: UiTone,
    radius_px: u16,
) -> atom::Skeleton {
    skeleton_preset_with_size(
        label,
        shape,
        atom::SkeletonSize::Fixed {
            width: UiDimension::Px(width_px),
            height: UiDimension::Px(height_px),
        },
        animation,
        tone,
        radius_px,
    )
}
