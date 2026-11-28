use super::canvas::Canvas;
use super::text::TextRenderer;
use super::ui_tree_canvas_hit_metrics::dimension_px;
use super::ui_tree_canvas_hover::UiTreeCanvasHover;
use super::ui_tree_canvas_palette::UiTreeCanvasPalette;
use katana_ui_core::render_model::UiNode;

const TEXT_HEIGHT: usize = 20;
const TEXT_SIZE: f32 = 14.0;
const INPUT_WIDTH: usize = 132;
const CONTROL_HEIGHT: usize = 18;
const INPUT_TEXT_X_PADDING: usize = 6;
const INPUT_TEXT_Y_PADDING: usize = 3;
const SELECT_ARROW_RIGHT_INSET: usize = 14;
const SELECT_ARROW_SIZE: usize = 6;
const LABEL_COLUMN_WIDTH: usize = 112;

pub(super) struct UiTreeEntryRenderer;

impl UiTreeEntryRenderer {
    pub(super) fn draw_text_entry(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        palette: UiTreeCanvasPalette,
        show_label: bool,
    ) {
        let input_x = input_x(canvas, text, node, x, *y, palette, show_label);
        let (width, control_height, row_height) = entry_dimensions(node);
        Self::draw_entry_surface(canvas, node, input_x, *y, width, control_height, palette);
        Self::draw_entry_value(
            canvas,
            text,
            node,
            input_x,
            *y,
            width,
            control_height,
            palette,
        );
        *y = y.saturating_add(row_height);
    }

    fn draw_entry_surface(
        canvas: &mut Canvas,
        node: &UiNode,
        input_x: usize,
        input_y: usize,
        width: usize,
        control_height: usize,
        palette: UiTreeCanvasPalette,
    ) {
        let background = if node.props().disabled {
            palette.background
        } else {
            palette.code_background
        };
        canvas.fill_rect(input_x, input_y, width, control_height, background);
        canvas.fill_rect(input_x, input_y, width, 1, palette.muted_border);
        canvas.fill_rect(
            input_x,
            input_y + control_height.saturating_sub(1),
            width,
            1,
            palette.muted_border,
        );
        UiTreeCanvasHover::draw_border(
            canvas,
            &node.props().common.border,
            input_x,
            input_y,
            width,
            control_height,
            palette,
        );
        UiTreeCanvasHover::draw_node_border(
            canvas,
            node,
            input_x,
            input_y,
            width,
            control_height,
            palette,
        );
    }

    fn draw_entry_value(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        input_x: usize,
        input_y: usize,
        width: usize,
        control_height: usize,
        palette: UiTreeCanvasPalette,
    ) {
        let text_x = input_x.saturating_add(INPUT_TEXT_X_PADDING);
        let text_y = input_y.saturating_add(
            control_height
                .saturating_sub(TEXT_HEIGHT)
                .saturating_div(2)
                .saturating_add(INPUT_TEXT_Y_PADDING),
        );
        canvas.with_clip(
            text_x,
            input_y,
            width.saturating_sub(INPUT_TEXT_X_PADDING.saturating_mul(2)),
            control_height,
            &mut |canvas| {
                text.draw(
                    canvas,
                    &entry_value(node),
                    text_x,
                    text_y,
                    TEXT_SIZE,
                    if node.props().disabled {
                        palette.visual.muted
                    } else {
                        palette.text
                    },
                )
            },
        );
    }

    pub(super) fn draw_select(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        palette: UiTreeCanvasPalette,
        show_label: bool,
    ) {
        let input_y = *y;
        let input_x = input_x(canvas, text, node, x, input_y, palette, show_label);
        let (width, control_height, _) = entry_dimensions(node);
        Self::draw_text_entry(canvas, text, node, x, y, palette, show_label);
        canvas.fill_rect(
            input_x + width.saturating_sub(SELECT_ARROW_RIGHT_INSET),
            input_y.saturating_add(
                control_height
                    .saturating_sub(SELECT_ARROW_SIZE)
                    .saturating_div(2),
            ),
            SELECT_ARROW_SIZE,
            SELECT_ARROW_SIZE,
            palette.selection,
        );
    }
}

fn input_x(
    canvas: &mut Canvas,
    text: &TextRenderer,
    node: &UiNode,
    x: usize,
    y: usize,
    palette: UiTreeCanvasPalette,
    show_label: bool,
) -> usize {
    if !show_label {
        return x;
    }
    text.draw(canvas, &node.props().label, x, y, TEXT_SIZE, palette.text);
    x + LABEL_COLUMN_WIDTH
}

pub(super) fn entry_dimensions(node: &UiNode) -> (usize, usize, usize) {
    let requested_width = dimension_px(&node.props().common.width);
    let requested_height = dimension_px(&node.props().common.height);
    let width = if requested_width > 0 {
        requested_width
    } else {
        INPUT_WIDTH
    };
    let control_height = if requested_height > 0 {
        requested_height
    } else {
        CONTROL_HEIGHT
    };
    let row_height = if requested_height > 0 {
        requested_height
    } else {
        TEXT_HEIGHT
    };
    (width, control_height, row_height)
}

fn entry_value(node: &UiNode) -> String {
    if !node.props().interaction.value.is_empty() {
        return node.props().interaction.value.clone();
    }
    if !node.props().placeholder.is_empty() {
        return node.props().placeholder.clone();
    }
    node.props().label.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use katana_ui_core::facade::UiCoreFacade;
    use katana_ui_core::render_model::{UiInteractionState, UiNodeKind};
    use katana_ui_core::theme::ThemeSnapshot;

    #[test]
    fn entry_text_prefers_value_then_placeholder_then_label() {
        let interaction = UiInteractionState {
            value: "typed".to_string(),
            ..UiInteractionState::default()
        };
        let value = UiNode::new(UiNodeKind::Input, "Label")
            .placeholder("Placeholder")
            .interaction(interaction);
        let placeholder = UiNode::new(UiNodeKind::Input, "Label").placeholder("Placeholder");
        let label = UiNode::new(UiNodeKind::Input, "Label");

        assert_eq!("typed", entry_value(&value));
        assert_eq!("Placeholder", entry_value(&placeholder));
        assert_eq!("Label", entry_value(&label));
    }

    #[test]
    fn labeled_entry_reserves_the_label_column() {
        let theme = ThemeSnapshot::light();
        let facade = UiCoreFacade::new(theme.clone());
        let text = TextRenderer::load(&facade, "body");
        let node = UiNode::new(UiNodeKind::Input, "Label");
        let mut canvas = Canvas::new(320, 80, 0);

        assert_eq!(
            12 + LABEL_COLUMN_WIDTH,
            input_x(
                &mut canvas,
                &text,
                &node,
                12,
                8,
                UiTreeCanvasPalette::from_theme(&theme),
                true,
            )
        );
    }

    #[test]
    fn entry_and_select_renderers_preserve_label_value_and_selector_geometry() {
        let theme = ThemeSnapshot::dark();
        let facade = UiCoreFacade::new(theme.clone());
        let text = TextRenderer::load(&facade, "body");
        let palette = UiTreeCanvasPalette::from_theme(&theme);
        let mut canvas = Canvas::new(320, 80, palette.background);
        let input = UiNode::new(UiNodeKind::Input, "Input label")
            .placeholder("placeholder")
            .interaction(UiInteractionState {
                value: "typed value".to_string(),
                ..UiInteractionState::default()
            });
        let mut input_y = 4;

        UiTreeEntryRenderer::draw_text_entry(
            &mut canvas,
            &text,
            &input,
            8,
            &mut input_y,
            palette,
            true,
        );

        assert_input_evidence(&canvas, input_y);

        let select = UiNode::new(UiNodeKind::SelectBox, "Choose").placeholder("choice");
        let mut select_y = input_y;
        UiTreeEntryRenderer::draw_select(
            &mut canvas,
            &text,
            &select,
            8,
            &mut select_y,
            palette,
            false,
        );

        assert_eq!(input_y + TEXT_HEIGHT, select_y);
        assert!(canvas.pixels().contains(&palette.selection));
    }

    #[test]
    fn disabled_entry_uses_background_surface_and_muted_value_ink() {
        let theme = ThemeSnapshot::dark();
        let facade = UiCoreFacade::new(theme.clone());
        let text = TextRenderer::load(&facade, "body");
        let palette = UiTreeCanvasPalette::from_theme(&theme);
        let node = UiNode::new(UiNodeKind::Input, "Disabled")
            .disabled(true)
            .interaction(UiInteractionState {
                value: "disabled value".to_owned(),
                ..UiInteractionState::default()
            });
        let mut canvas = Canvas::new(INPUT_WIDTH, TEXT_HEIGHT, 0);
        let mut y = 0;

        UiTreeEntryRenderer::draw_text_entry(&mut canvas, &text, &node, 0, &mut y, palette, false);

        assert_eq!(TEXT_HEIGHT, y);
        assert_eq!(palette.background, canvas.pixels()[INPUT_WIDTH + 1]);
        assert!(canvas.pixels().contains(&palette.visual.muted));
    }

    fn assert_input_evidence(canvas: &Canvas, input_y: usize) {
        assert_eq!(4 + TEXT_HEIGHT, input_y);
        for expected in ["Input label", "typed value"] {
            assert!(canvas.text_runs().iter().any(|run| run.text() == expected));
        }
    }
}
