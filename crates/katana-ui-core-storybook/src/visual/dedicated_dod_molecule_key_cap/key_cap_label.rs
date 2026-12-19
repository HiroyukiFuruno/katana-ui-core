use super::{
    Block, COMBO_PRESET, Canvas, KEY_BLOCK_COUNT, KEY_HEIGHT, KEY_LETTER_X, KEY_RENDER_LABEL_COUNT,
    KEY_TEXT_SIZE, KEY_WIDTH, KEY_X_0, KEY_X_1, KEY_X_2, LABEL_MACOS, LABEL_NON_MACOS, MAC_KEY_Y,
    MAC_LABEL_Y, MAC_MODIFIER_X, MAC_SHIFT_X, NON_MAC_KEY_Y, NON_MAC_LABEL_Y, NON_MAC_MODIFIER_X,
    NON_MAC_SHIFT_X, NON_MACOS_PRESET, Rect, ScenarioContext, THEME_PRESET, TextRenderer, TextSpec,
    VisualPalette, common, draw_status, inactive_platform_fill, m,
};
#[cfg(test)]
use crate::visual::dedicated_dod_molecule_key_cap::KEY_LABEL_COUNT;
#[cfg(test)]
use crate::visual::dedicated_dod_molecule_key_cap::KEY_RECT_COUNT;
#[cfg(test)]
use crate::visual::dedicated_dod_molecule_key_cap::KeyCapLabelFit;
#[cfg(test)]
use crate::visual::dedicated_dod_molecule_key_cap::MAC_KEY_INDEX;
#[cfg(test)]
use crate::visual::dedicated_dod_molecule_key_cap::MAC_MODIFIER_INDEX;
#[cfg(test)]
use crate::visual::dedicated_dod_molecule_key_cap::MAC_SHIFT_INDEX;
#[cfg(test)]
use crate::visual::dedicated_dod_molecule_key_cap::NON_MAC_KEY_INDEX;
#[cfg(test)]
use crate::visual::dedicated_dod_molecule_key_cap::NON_MAC_MODIFIER_INDEX;
#[cfg(test)]
use crate::visual::dedicated_dod_molecule_key_cap::NON_MAC_SHIFT_INDEX;

pub(in super::super) fn key_cap(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let mac_fill = active_platform_fill(palette, scenario);
    let win_fill = inactive_platform_fill(palette, scenario);
    common::preview(
        canvas,
        text,
        palette,
        Rect::new(x, y, m::PX_0, m::PX_0),
        "KeyCap platform",
        &key_blocks(mac_fill, win_fill),
        &key_labels(palette),
    );
    draw_status(canvas, text, palette, scenario, x, y);
}

pub(super) fn key_blocks(mac_fill: u32, non_mac_fill: u32) -> [Block; KEY_BLOCK_COUNT] {
    [
        key_block(KEY_X_0, MAC_KEY_Y, mac_fill),
        key_block(KEY_X_1, MAC_KEY_Y, mac_fill),
        key_block(KEY_X_2, MAC_KEY_Y, mac_fill),
        key_block(KEY_X_0, NON_MAC_KEY_Y, non_mac_fill),
        key_block(KEY_X_1, NON_MAC_KEY_Y, non_mac_fill),
        key_block(KEY_X_2, NON_MAC_KEY_Y, non_mac_fill),
    ]
}

pub(super) fn key_block(x: usize, y: usize, fill: u32) -> Block {
    Block::outlined(x, y, KEY_WIDTH, KEY_HEIGHT, fill)
}

pub(super) fn key_labels(palette: &VisualPalette) -> [TextSpec; KEY_RENDER_LABEL_COUNT] {
    [
        platform_label(m::PX_18, m::PX_38, m::FONT_8, palette.muted, LABEL_MACOS),
        platform_label(
            MAC_MODIFIER_X,
            MAC_LABEL_Y,
            KEY_TEXT_SIZE,
            palette.text,
            "⌘",
        ),
        platform_label(MAC_SHIFT_X, MAC_LABEL_Y, KEY_TEXT_SIZE, palette.text, "⇧"),
        platform_label(KEY_LETTER_X, MAC_LABEL_Y, KEY_TEXT_SIZE, palette.text, "K"),
        platform_label(
            m::PX_18,
            m::PX_68,
            m::FONT_8,
            palette.muted,
            LABEL_NON_MACOS,
        ),
        platform_label(
            NON_MAC_MODIFIER_X,
            NON_MAC_LABEL_Y,
            KEY_TEXT_SIZE,
            palette.text,
            "Ctrl",
        ),
        platform_label(
            NON_MAC_SHIFT_X,
            NON_MAC_LABEL_Y,
            KEY_TEXT_SIZE,
            palette.text,
            "Shift",
        ),
        platform_label(
            KEY_LETTER_X,
            NON_MAC_LABEL_Y,
            KEY_TEXT_SIZE,
            palette.text,
            "K",
        ),
    ]
}

pub(super) fn platform_label(
    x: usize,
    y: usize,
    size: f32,
    color: u32,
    value: &'static str,
) -> TextSpec {
    TextSpec::new(x, y, size, color, value)
}

#[cfg(test)]
pub(in super::super) fn key_cap_rects_for_test() -> [Rect; KEY_RECT_COUNT] {
    [
        Rect::new(KEY_X_0, MAC_KEY_Y, KEY_WIDTH, KEY_HEIGHT),
        Rect::new(KEY_X_1, MAC_KEY_Y, KEY_WIDTH, KEY_HEIGHT),
        Rect::new(KEY_X_2, MAC_KEY_Y, KEY_WIDTH, KEY_HEIGHT),
        Rect::new(KEY_X_0, NON_MAC_KEY_Y, KEY_WIDTH, KEY_HEIGHT),
        Rect::new(KEY_X_1, NON_MAC_KEY_Y, KEY_WIDTH, KEY_HEIGHT),
        Rect::new(KEY_X_2, NON_MAC_KEY_Y, KEY_WIDTH, KEY_HEIGHT),
    ]
}

#[cfg(test)]
pub(in super::super) fn key_cap_label_fits_for_test() -> [KeyCapLabelFit; KEY_LABEL_COUNT] {
    let rects = key_cap_rects_for_test();
    [
        KeyCapLabelFit {
            value: "⌘",
            rect: rects[MAC_MODIFIER_INDEX],
            text_x: MAC_MODIFIER_X,
            size: KEY_TEXT_SIZE,
        },
        KeyCapLabelFit {
            value: "⇧",
            rect: rects[MAC_SHIFT_INDEX],
            text_x: MAC_SHIFT_X,
            size: KEY_TEXT_SIZE,
        },
        KeyCapLabelFit {
            value: "K",
            rect: rects[MAC_KEY_INDEX],
            text_x: KEY_LETTER_X,
            size: KEY_TEXT_SIZE,
        },
        KeyCapLabelFit {
            value: "Ctrl",
            rect: rects[NON_MAC_MODIFIER_INDEX],
            text_x: NON_MAC_MODIFIER_X,
            size: KEY_TEXT_SIZE,
        },
        KeyCapLabelFit {
            value: "Shift",
            rect: rects[NON_MAC_SHIFT_INDEX],
            text_x: NON_MAC_SHIFT_X,
            size: KEY_TEXT_SIZE,
        },
        KeyCapLabelFit {
            value: "K",
            rect: rects[NON_MAC_KEY_INDEX],
            text_x: KEY_LETTER_X,
            size: KEY_TEXT_SIZE,
        },
    ]
}

pub(super) fn active_platform_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.has_settings_override() {
        return common::SUCCESS;
    }
    if scenario.preset_index == NON_MACOS_PRESET {
        return palette.panel;
    }
    if scenario.screen_state.has_widget_action() || scenario.preset_index == COMBO_PRESET {
        return palette.accent;
    }
    if scenario.preset_index == THEME_PRESET {
        return common::TOKEN;
    }
    palette.surface
}
