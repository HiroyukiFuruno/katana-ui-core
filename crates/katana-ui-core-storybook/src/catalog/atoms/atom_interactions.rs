use super::{StoryCatalog, StoryExample};

use katana_ui_core::atom;

use katana_ui_core::atom::{ChipAction, ChipKeyboardInput, ChipTone, ChipVariant};

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

use katana_ui_core::interaction::UiCallbackLog;

use katana_ui_core::render_model::{UiSize, UiTone, UiVariant, UiVisualRole};

use crate::storybook_svg_fixtures;

macro_rules! click_story {
    ($name:ident, $page:literal, $component:expr) => {
        pub(super) fn $name() -> StoryExample {
            let mut component = $component;
            let target = component.state_id().clone();
            let result = component.apply_action(&UiAction::click(target));
            StoryCatalog::interactive_story($page, component, result.callback_log)
        }
    };
}

macro_rules! button_story {
    ($name:ident, $page:literal, $component:expr) => {
        pub(super) fn $name() -> StoryExample {
            let mut component = $component;
            let target = component.state_id().clone();
            let result = component.apply_action(&UiAction::button_press(target));
            StoryCatalog::interactive_story($page, component, result.callback_log)
        }
    };
}

click_story!(
    text,
    "text",
    atom::Text::new("日本語 Text 🔷")
        .accessibility_label("Text")
        .visual_role(UiVisualRole::Content)
        .font_role("body")
);

click_story!(
    icon,
    "icon",
    atom::Icon::new("Icon")
        .accessibility_label("Icon")
        .visual_role(UiVisualRole::Icon)
        .variant(UiVariant::Icon)
);

button_story!(
    button,
    "button",
    atom::Button::new("Button")
        .focusable(true)
        .visual_role(UiVisualRole::Control)
        .variant(UiVariant::Filled)
        .tone(UiTone::Accent)
);

button_story!(
    text_button,
    "text-button",
    atom::TextButton::new("Text button")
        .visual_role(UiVisualRole::Control)
        .variant(UiVariant::Text)
);

button_story!(
    svg_button,
    "svg-button",
    atom::SvgButton::new("Svg button")
        .visual_role(UiVisualRole::Control)
        .variant(UiVariant::Icon)
);

button_story!(
    icon_text_button,
    "icon-text-button",
    atom::IconTextButton::new("Icon text")
        .visual_role(UiVisualRole::Control)
        .variant(UiVariant::IconText)
);

click_story!(
    key_cap,
    "key-cap",
    atom::KeyCap::new("⌘ K")
        .accessibility_label("Shortcut")
        .visual_role(UiVisualRole::Shortcut)
        .font_role("code")
        .variant(UiVariant::Outline)
);

#[path = "atom_interactions/chip.rs"]
mod chip;
pub(super) use chip::{badge, checkbox, chip, input, radio};
