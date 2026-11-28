use katana_ui_core::raster_host::{Canvas, UiTreeCanvasRenderer, UiTreeRenderArea};
use katana_ui_core::render_model::{
    UiBorder, UiCommonProps, UiDimension, UiEdgeInsets, UiHostActionSpec, UiInteractionState,
    UiNode, UiNodeKind, UiScrollAreaProps, UiVariant,
};

pub const ACTION_ID: &str = "card.task.toggle";
pub const CHILD_ID: &str = "issue-161.card.task";
pub const RAW_VALUE: &str = "これはスクロール領域内でも失われない日本語の長い生値です。";
pub const BACKGROUND: u32 = 0x102030;

#[derive(Clone, Copy)]
pub struct CardSpec {
    width: u16,
    height: u16,
    padding: u16,
    border_width: u16,
    radius: u16,
    hovered: bool,
    disabled: bool,
}

impl CardSpec {
    pub const fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            padding: 0,
            border_width: 0,
            radius: 0,
            hovered: false,
            disabled: false,
        }
    }

    pub const fn padding(mut self, value: u16) -> Self {
        self.padding = value;
        self
    }

    pub const fn border(mut self, width: u16, radius: u16) -> Self {
        self.border_width = width;
        self.radius = radius;
        self
    }

    pub const fn hovered(mut self) -> Self {
        self.hovered = true;
        self
    }

    pub const fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

pub fn area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 240,
        height: 112,
        scroll_y: 0.0,
    }
}

pub fn filled_card(spec: CardSpec) -> UiNode {
    card(UiVariant::Filled, spec)
}

pub fn plain_card(spec: CardSpec) -> UiNode {
    card(UiVariant::Plain, spec)
}

pub fn scrolled_card(card: UiNode) -> UiNode {
    UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 240,
            viewport_height: 112,
            content_width: 240,
            content_height: 220,
            offset_y: 12,
            ..UiScrollAreaProps::default()
        })
        .child(card)
}

pub fn paint(renderer: &UiTreeCanvasRenderer, node: &UiNode, scale: f32) -> Canvas {
    let mut canvas = Canvas::new_scaled(240, 112, scale, BACKGROUND);
    renderer.render(&mut canvas, node, area());
    canvas
}

pub fn changed_pixels(left: &Canvas, right: &Canvas) -> usize {
    left.pixels()
        .iter()
        .zip(right.pixels())
        .filter(|(left, right)| left != right)
        .count()
}

pub fn logical_pixel(canvas: &Canvas, x: usize, y: usize) -> u32 {
    let scale = canvas.scale_factor();
    let physical_x = (x as f32 * scale).round() as usize;
    let physical_y = (y as f32 * scale).round() as usize;
    canvas.pixels()[physical_y * canvas.width() + physical_x]
}

pub fn first_difference(left: &Canvas, right: &Canvas) -> Option<(usize, usize)> {
    left.pixels()
        .iter()
        .zip(right.pixels())
        .position(|(left, right)| left != right)
        .map(|index| (index % left.width(), index / left.width()))
}

fn card_common(spec: CardSpec) -> UiCommonProps {
    UiCommonProps::default()
        .child_indent(0)
        .padding(UiEdgeInsets::all(UiDimension::px(spec.padding)))
        .border(UiBorder::solid(
            spec.border_width,
            spec.radius,
            "control.border",
        ))
        .hover_border(UiBorder::solid(3, spec.radius, "control.border"))
}

fn card(variant: UiVariant, spec: CardSpec) -> UiNode {
    let common = card_common(spec)
        .width(UiDimension::px(spec.width))
        .height(UiDimension::px(spec.height));
    UiNode::new(UiNodeKind::Card, "受入カード")
        .variant(variant)
        .disabled(spec.disabled)
        .interaction(UiInteractionState {
            hovered: spec.hovered,
            ..UiInteractionState::default()
        })
        .common(common)
        .child(card_child(spec.disabled))
}

fn card_child(disabled: bool) -> UiNode {
    UiNode::new(UiNodeKind::Button, "日本語の長い操作ラベルを保持する")
        .stable_node_id(CHILD_ID)
        .disabled(disabled)
        .width(UiDimension::Fill)
        .height(UiDimension::px(44))
        .interaction(UiInteractionState {
            value: RAW_VALUE.to_owned(),
            ..UiInteractionState::default()
        })
        .host_action(UiHostActionSpec::task_control(
            "進捗を更新",
            "issue-161-row",
            7,
        ))
        .host_action(UiHostActionSpec::command(ACTION_ID, "カード操作"))
}
