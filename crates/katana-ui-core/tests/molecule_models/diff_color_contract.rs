use katana_ui_core::atom::Text;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::{UiAction, UiActionSource};

use katana_ui_core::molecule::{
    CodeDiff, CodeDiffDirection, CodeDiffLine, CodeDiffLineKind, CodeDiffMode, CodeDiffSource,
    CodeDiffWhitespace, CollapsedBlock, ColorBlendingMode, ColorPicker, HighlightRange, RgbaColor,
};

use katana_ui_core::render_model::{UiColorBlendingMode, UiSize, UiTree};

const FIRST_LINE: usize = 1;

const COLLAPSED_START_LINE: usize = 2;

const COLLAPSED_LINE_COUNT: usize = 3;

const LONG_LINE_COLUMN: usize = 80;

const LONG_LINE_COLUMN_JSON: &str = "\"long_line_column\":80";

const DIFF_LANGUAGE_JSON: &str = "\"language\":\"rust\"";

const BRAND_RED: u8 = 64;

const BRAND_GREEN: u8 = 128;

const BRAND_BLUE: u8 = 255;

const BRAND_ALPHA: u8 = 200;

const BRAND_HUE: u16 = 220;

const MODEL_ALPHA: u8 = 180;

const CHILD_COUNT: usize = 3;

#[test]
fn color_blending_parser_and_render_mapping_cover_every_mode() {
    let cases = [
        (
            "normal",
            ColorBlendingMode::Normal,
            UiColorBlendingMode::Normal,
        ),
        (
            "additive",
            ColorBlendingMode::Additive,
            UiColorBlendingMode::Additive,
        ),
        (
            "replace",
            ColorBlendingMode::Replace,
            UiColorBlendingMode::Replace,
        ),
        (
            "multiply",
            ColorBlendingMode::Multiply,
            UiColorBlendingMode::Multiply,
        ),
        (
            "screen",
            ColorBlendingMode::Screen,
            UiColorBlendingMode::Screen,
        ),
    ];

    for (name, mode, rendered) in cases {
        assert_eq!(Some(mode), ColorBlendingMode::parse(name));
        assert_eq!(
            rendered,
            UiTree::new(ColorPicker::new("Color").blending(mode))
                .root()
                .props()
                .color_picker
                .blending
        );
    }
    assert_eq!(None, ColorBlendingMode::parse("unsupported"));
}

#[test]
fn color_picker_rejects_unknown_blending_mode_without_mutation() {
    let mut picker = ColorPicker::new("Color").blending(ColorBlendingMode::Screen);
    let result = picker.apply_action(&UiAction::SetValue {
        target: picker.state_id().clone(),
        value: "unsupported".to_string(),
        source: UiActionSource::ColorPickerBlending,
        progress: None,
        color_drag: None,
    });

    assert!(!result.handled);
    assert_eq!(ColorBlendingMode::Screen, picker.blending_mode());
}

#[path = "diff_color_contract/code_diff_typed.rs"]
mod code_diff_typed;
