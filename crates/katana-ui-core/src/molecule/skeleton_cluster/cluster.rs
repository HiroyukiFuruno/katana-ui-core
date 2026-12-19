use super::{
    CARD_MEDIA_HEIGHT_PX, CARD_MEDIA_WIDTH_PX, CARD_SUMMARY_LAST_LINE_RATIO,
    CARD_SUMMARY_LINE_COUNT, CODE_BLOCK_LINE_WIDTH_PERCENTAGES, IMAGE_CARD_IMAGE_HEIGHT_PX,
    IMAGE_CARD_IMAGE_WIDTH_PX, IMAGE_CARD_META_WIDTH_PERCENT, IMAGE_CARD_TITLE_LAST_LINE_RATIO,
    IMAGE_CARD_TITLE_LINE_COUNT, LIST_ROW_AVATAR_SIZE_PX, LIST_ROW_LAST_LINE_RATIO,
    LIST_ROW_LINE_COUNT, MESSAGE_AVATAR_SIZE_PX, MESSAGE_BODY_LAST_LINE_RATIO,
    MESSAGE_BODY_LINE_COUNT, MESSAGE_META_WIDTH_PERCENT, PARAGRAPH_LAST_LINE_RATIO,
    PARAGRAPH_LINE_COUNT, Skeleton, SkeletonAnimation, SkeletonCluster, SkeletonClusterPreset,
    SkeletonShape, SkeletonSize, UiDimension, UiLoadingProps, UiNode, UiNodeKind, UiStateId,
    UiTone, circle, line, text,
};

impl SkeletonCluster {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            state_id: UiStateId::next_for(UiNodeKind::SkeletonCluster),
            preset: SkeletonClusterPreset::ListRow,
            items: Vec::new(),
            live_region_label: String::from("loading"),
            reduced_motion: false,
        }
    }

    #[must_use]
    pub fn state_id(&self) -> &UiStateId {
        &self.state_id
    }

    #[must_use]
    pub fn preset(mut self, preset: SkeletonClusterPreset) -> Self {
        self.preset = preset;
        self
    }

    #[must_use]
    pub fn item(mut self, item: Skeleton) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub fn live_region(mut self, label: impl Into<String>) -> Self {
        self.live_region_label = label.into();
        self
    }

    #[must_use]
    pub fn reduced_motion(mut self, reduced_motion: bool) -> Self {
        self.reduced_motion = reduced_motion;
        self
    }

    #[must_use]
    pub fn live_region_label(&self) -> &str {
        &self.live_region_label
    }
}

impl From<SkeletonCluster> for UiNode {
    fn from(value: SkeletonCluster) -> Self {
        let live_region = cluster_live_region(&value);
        let reduced_motion = value.reduced_motion;
        let items = if value.items.is_empty() {
            preset_items(value.preset)
        } else {
            value.items
        };
        items
            .into_iter()
            .map(|item| reduced_item(item, reduced_motion))
            .fold(
                UiNode::from_state(UiNodeKind::SkeletonCluster, value.label, value.state_id)
                    .accessibility_label(live_region)
                    .loading_indicator(UiLoadingProps {
                        reduced_motion,
                        ..UiLoadingProps::default()
                    })
                    .style_class(format!("{:?}", value.preset)),
                |node, item| node.child(UiNode::from(item).accessibility_label("")),
            )
    }
}

pub(super) fn reduced_item(item: Skeleton, reduced_motion: bool) -> Skeleton {
    if reduced_motion {
        item.reduced_motion(true)
    } else {
        item
    }
}

pub(super) fn cluster_live_region(value: &SkeletonCluster) -> String {
    if value.live_region_label != "loading" {
        return value.live_region_label.clone();
    }
    if value.label.to_ascii_lowercase().starts_with("loading") {
        value.label.clone()
    } else {
        format!("Loading {}", value.label)
    }
}

pub(super) fn preset_items(preset: SkeletonClusterPreset) -> Vec<Skeleton> {
    match preset {
        SkeletonClusterPreset::Card => vec![
            rect("media", CARD_MEDIA_WIDTH_PX, CARD_MEDIA_HEIGHT_PX),
            text(
                "summary",
                CARD_SUMMARY_LINE_COUNT,
                CARD_SUMMARY_LAST_LINE_RATIO,
            ),
        ],
        SkeletonClusterPreset::ListRow => vec![
            circle("avatar", LIST_ROW_AVATAR_SIZE_PX),
            text("row", LIST_ROW_LINE_COUNT, LIST_ROW_LAST_LINE_RATIO),
        ],
        SkeletonClusterPreset::Message => vec![
            circle("avatar", MESSAGE_AVATAR_SIZE_PX),
            text(
                "body",
                MESSAGE_BODY_LINE_COUNT,
                MESSAGE_BODY_LAST_LINE_RATIO,
            ),
            line("meta", MESSAGE_META_WIDTH_PERCENT),
        ],
        SkeletonClusterPreset::Paragraph => vec![text(
            "paragraph",
            PARAGRAPH_LINE_COUNT,
            PARAGRAPH_LAST_LINE_RATIO,
        )],
        SkeletonClusterPreset::ImageCard => vec![
            rect(
                "image",
                IMAGE_CARD_IMAGE_WIDTH_PX,
                IMAGE_CARD_IMAGE_HEIGHT_PX,
            ),
            text(
                "title",
                IMAGE_CARD_TITLE_LINE_COUNT,
                IMAGE_CARD_TITLE_LAST_LINE_RATIO,
            ),
            line("meta", IMAGE_CARD_META_WIDTH_PERCENT),
        ],
        SkeletonClusterPreset::CodeBlock => CODE_BLOCK_LINE_WIDTH_PERCENTAGES
            .into_iter()
            .enumerate()
            .map(|(index, width_percent)| code_line(index, width_percent))
            .collect(),
    }
}

pub(super) fn rect(label: &str, width: u16, height: u16) -> Skeleton {
    Skeleton::new(label, SkeletonShape::Rect)
        .size(SkeletonSize::Fixed {
            width: UiDimension::px(width),
            height: UiDimension::px(height),
        })
        .tone(UiTone::Neutral)
        .animation(SkeletonAnimation::Shimmer)
}

pub(super) fn code_line(index: usize, width_percent: u16) -> Skeleton {
    let display_index = index + 1;
    line(&format!("code line {display_index}"), width_percent).animation(SkeletonAnimation::Wave)
}
