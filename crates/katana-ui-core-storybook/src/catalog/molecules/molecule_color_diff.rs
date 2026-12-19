use super::super::{StoryCatalog, StoryExample};

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::{UiAction, UiCallbackLog};

use katana_ui_core::molecule::{
    CodeDiffLine, CodeDiffLineKind, CodeDiffMode, CodeDiffSource, CollapsedBlock,
    ColorBlendingMode, HighlightRange, RgbaColor,
};

use katana_ui_core::{atom, molecule, render_model::UiSize};

const OLD_LINE_NUMBER: usize = 1;

const NEW_LINE_NUMBER: usize = 1;

const HIGHLIGHT_END_LINE: usize = 2;

const COLLAPSED_START_LINE: usize = 3;

const COLLAPSED_LINE_COUNT: usize = 4;

const COLOR_RED: u8 = 64;

const COLOR_GREEN: u8 = 128;

const COLOR_BLUE: u8 = 255;

const COLOR_ALPHA: u8 = 204;

const COLOR_HUE: u16 = 214;

fn color_picker_boundary_logs(
    target: &katana_ui_core::render_model::UiStateId,
) -> Vec<UiCallbackLog> {
    vec![
        color_picker_log(
            target,
            "color_picker_readonly_blocked",
            "readonly=true",
            "ReadonlySuppressed value=rgba(64,128,255,204)",
        ),
        color_picker_log(
            target,
            "color_picker_disabled_blocked",
            "disabled=true",
            "DisabledSuppressed value=rgba(64,128,255,204)",
        ),
    ]
}

fn color_picker_log(
    target: &katana_ui_core::render_model::UiStateId,
    action: &str,
    before: &str,
    after: &str,
) -> UiCallbackLog {
    UiCallbackLog::new(target.clone(), action, before, after)
}

#[path = "molecule_color_diff/color_picker_story.rs"]
mod color_picker_story;
pub(super) use color_picker_story::examples;
