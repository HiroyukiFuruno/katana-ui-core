use super::{Canvas, RenderContext, ScenarioContext, draw_tab};
use crate::visual::palette::VisualPalette;
use crate::visual::screen_state::StorybookScreenState;
use crate::visual::text::TextRenderer;
use katana_ui_core::facade::UiCoreFacade;
use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn invalid_tab_index_does_not_draw() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let text = TextRenderer::load(&facade, facade.default_font_role());
    let palette = VisualPalette::from_theme(facade.theme());
    let render = RenderContext {
        text: &text,
        code_text: &text,
        examples: &[],
        palette: &palette,
    };
    let state = StorybookScreenState::default();
    let mut canvas = Canvas::new(320, 80, palette.background);

    draw_tab(
        &mut canvas,
        render,
        "invalid",
        false,
        usize::MAX,
        false,
        ScenarioContext::for_test("button", 0, &state),
    );

    assert!(
        canvas
            .pixels()
            .iter()
            .all(|pixel| *pixel == palette.background)
    );
}
