use super::visual_interaction_test_support::component_body_pixel_diff;

use super::window_interaction::{StorybookWindowState, apply_click};

use super::{layout_metrics, preview_detail, render, storybook_ui_option_contract};

const PAGE: &str = "color-picker-rgba";

const PRIMARY_INSTANCE: &str = "color-picker.primary";

const SECONDARY_INSTANCE: &str = "color-picker.secondary";

const READONLY_PRESET_INDEX: usize = 13;

const DISABLED_PRESET_INDEX: usize = 14;

fn expected_states() -> &'static [(&'static str, &'static str)] {
    &[
        ("color_picker.rgba", "color_picker.rgba=rgba(64,128,255,.8)"),
        (
            "color_picker.value",
            "color_picker.value=rgba(72,136,240,.74)",
        ),
        ("color_picker.open", "color_picker.open=true"),
        ("color_picker.hue", "color_picker.hue=214"),
        ("color_picker.alpha", "color_picker.alpha=204"),
        ("color_picker.blending", "color_picker.blending=Multiply"),
        (
            "color_picker.color_area",
            "color_picker.color_area=saturation/value",
        ),
        (
            "color_picker.trigger_size",
            "color_picker.trigger.size=Large",
        ),
        ("color_picker.title", "color_picker.title=Brand accent"),
        ("color_picker.rgba_mode", "color_picker.rgba_mode=false"),
        (
            "color_picker.panel_scale_percent",
            "color_picker.panel.scale=100",
        ),
        (
            "color_picker.trigger_border",
            "color_picker.trigger.border=false",
        ),
        (
            "color_picker.eyedropper_callback",
            "color_picker.eyedropper=storybook-eyedropper",
        ),
        (
            "color_picker.readonly",
            "color_picker.readonly.blocks_writes",
        ),
        (
            "color_picker.disabled",
            "color_picker.disabled.blocks_focus",
        ),
    ]
}

fn click_component(state: &mut StorybookWindowState) {
    let rect = preview_detail::component_action_hit_rect(PAGE);

    assert!(apply_click(state, rect.x + 1, rect.y + 1));
}

#[path = "visual_interaction_color_picker_options_tests/color_picker_state.rs"]
mod color_picker_state;
