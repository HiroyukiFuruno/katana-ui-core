use super::{
    STATUS_X, STATUS_Y, SURFACE_TOKEN_X, SURFACE_TOKEN_Y, ScenarioContext, TEXT_X_OFFSET,
    TEXT_Y_OFFSET, TOKEN_TEXT_Y_OFFSET, TextSpec, VisualPalette, m, status_label,
};

pub(super) fn surface_token_label(palette: &VisualPalette) -> TextSpec {
    TextSpec::new(
        SURFACE_TOKEN_X + TEXT_X_OFFSET,
        SURFACE_TOKEN_Y + TOKEN_TEXT_Y_OFFSET,
        m::FONT_7,
        palette.muted,
        "surface token",
    )
}

pub(super) fn status_label_spec(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> TextSpec {
    TextSpec::new(
        STATUS_X + TEXT_X_OFFSET,
        STATUS_Y + TEXT_Y_OFFSET,
        m::FONT_7,
        palette.muted,
        status_label(scenario),
    )
}
