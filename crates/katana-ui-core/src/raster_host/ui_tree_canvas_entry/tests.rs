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
