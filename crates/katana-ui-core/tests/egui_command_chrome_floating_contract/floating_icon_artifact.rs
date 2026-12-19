use super::*;

#[test]
fn floating_toolbar_fails_closed_when_its_action_icon_is_invalid() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let toolbar = CommandChromeToolbar::new().action(
        CommandChromeAction::new("invalid", "Invalid").icon(UiIconProps::new("not-an-svg")),
    );
    let mut floating = FloatingCommandToolbar::new(
        toolbar,
        FloatingCommandToolbarLayout::new(
            Rect::new(32, 32, 8, 8),
            Size::new(160, 48),
            Rect::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
        ),
    );
    let _ = floating.apply_action(FloatingCommandToolbarAction::Open);
    let mut output = None;

    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        Vec::new(),
        &mut output,
    );

    assert!(output.is_some_and(|result| result.is_err()));
}

#[test]
fn controlled_floating_raw_input_sequence_has_deterministic_adapter_artifact_hashes() {
    assert_eq!(
        controlled_floating_artifact_hashes(),
        controlled_floating_artifact_hashes()
    );
}

pub(super) fn controlled_floating_artifact_hashes() -> Vec<(String, String)> {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let toolbar = CommandChromeToolbar::new()
        .display_mode(CommandChromeDisplayMode::IconLeading)
        .action(CommandChromeAction::new("controlled", "制御 ⭐️").icon(icon()));
    let mut floating = FloatingCommandToolbar::new_adapter_measured(
        toolbar,
        Rect::new(520, 120, 8, 8),
        Rect::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
    );
    let _ = floating.synchronize_presentation(FloatingCommandToolbarPresentation::new(
        Rect::new(520, 120, 8, 8),
        Rect::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
        FloatingCommandToolbarVisibility::Visible,
    ));
    let mut first = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        Vec::new(),
        &mut first,
    );
    let first = expect_output(first)
        .artifact
        .expect("controlled initial frame must have an adapter artifact");
    let _ = floating.synchronize_presentation(FloatingCommandToolbarPresentation::new(
        Rect::new(104, 40, 8, 8),
        Rect::new(0, 0, 160, 100),
        FloatingCommandToolbarVisibility::Visible,
    ));
    let mut resized = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        Vec::new(),
        &mut resized,
    );
    let resized = expect_output(resized)
        .artifact
        .expect("controlled resized frame must have an adapter artifact");
    vec![
        (first.frame_record_hash, first.paint_plan_hash),
        (resized.frame_record_hash, resized.paint_plan_hash),
    ]
}

pub(super) fn floating(disabled: bool) -> FloatingCommandToolbar {
    let toolbar = CommandChromeToolbar::new()
        .display_mode(CommandChromeDisplayMode::IconLeading)
        .action(
            CommandChromeAction::new("bold", "太字 ⭐️")
                .icon(icon())
                .tooltip("太字 ⭐️")
                .disabled(disabled),
        );
    FloatingCommandToolbar::new(
        toolbar,
        FloatingCommandToolbarLayout::new(
            Rect::new(630, 130, 8, 8),
            Size::new(160, 48),
            Rect::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
        ),
    )
    .focus_return_target(UiNodeId::new("editor-surface"))
}

pub(super) fn floating_menu() -> FloatingCommandToolbar {
    let toolbar = CommandChromeToolbar::new()
        .display_mode(CommandChromeDisplayMode::LabelOnly)
        .action(
            CommandChromeAction::new("code-block", "Code block").dropdown(
                CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary)
                    .item(CommandChromeDropdownItem::new("rust", "⭐️ Rust")),
            ),
        );
    FloatingCommandToolbar::new(
        toolbar,
        FloatingCommandToolbarLayout::new(
            Rect::new(64, 64, 16, 16),
            Size::new(160, 48),
            Rect::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
        ),
    )
}

pub(super) fn icon() -> UiIconProps {
    UiIconProps::new("<svg viewBox=\"0 0 16 16\"><path d=\"M2 1h8a3 3 0 0 1 0 6H2z\"/></svg>")
}

pub(super) fn raster_style() -> CommandChromeRasterStyle {
    CommandChromeRasterStyle {
        font: FontToken {
            name: "command".to_string(),
            family: FontFamily::Monospace,
            size: 16.0,
            weight: 400,
        },
        text_color_rgba: [235, 235, 235, 255],
        icon_color: RgbaColor::new(235, 235, 235, 255),
        line_height_px: 24.0,
        icon_size_px: 16,
    }
}

pub(super) fn expect_output(
    output: Option<
        Result<
            EguiCommandChromeFloatingOutput,
            katana_ui_core::egui::command_chrome::EguiCommandChromeError,
        >,
    >,
) -> EguiCommandChromeFloatingOutput {
    output
        .expect("the floating toolbar did not produce an adapter result")
        .expect("the floating toolbar adapter returned an error")
}
