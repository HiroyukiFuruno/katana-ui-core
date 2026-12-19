use super::{
    SettingsControl, SettingsDirtyVisualization, SettingsField, SettingsList, SettingsListDensity,
    SettingsSection, SettingsValue, state,
};

use crate::atom::{Button, Chip, Icon, Input, Radio, Text, TextArea, Toggle};

use crate::molecule::{
    ChipGroup, ColorPicker, ComboBox, EmptyState, FormField, RgbaColor, SearchBox, SelectBox,
};

use crate::render_model::{UiCommonProps, UiHostActionSpec, UiInteractivePreset};

use crate::render_model::{UiNode, UiNodeId, UiNodeKind, UiSize, UiStateId, UiVariant};

const DEFAULT_CHIP_WIDTH: u16 = 64;

fn render_section_header(section: &SettingsSection) -> UiNode {
    let section_id = SettingsList::section_interaction_id(&section.id);
    let mut header = UiNode::new(UiNodeKind::Panel, section.label.clone())
        .common(interactive_common())
        .stable_node_id(UiNodeId::new(section_id.clone()))
        .stable_state_id(UiStateId::new(section_id))
        .host_action(UiHostActionSpec::settings_section_toggle(
            section.label.clone(),
            section.id.clone(),
        ));
    if let Some(icon) = &section.icon {
        header = header.child(Icon::new(icon.clone()));
    }
    header.child(Text::new(section.label.clone()))
}

fn render_color(field: &SettingsField, value: &SettingsValue) -> UiNode {
    let color = match value {
        SettingsValue::Color {
            red,
            green,
            blue,
            alpha,
        } => RgbaColor::new(*red, *green, *blue, *alpha),
        _ => RgbaColor::new(0, 0, 0, 0),
    };
    ColorPicker::new(field.label.clone())
        .rgba(color)
        .child(Text::new(color.css_rgba()))
        .into()
}

fn size(value: SettingsListDensity) -> UiSize {
    match value {
        SettingsListDensity::Compact => UiSize::Small,
        SettingsListDensity::Default => UiSize::Medium,
        SettingsListDensity::Spacious => UiSize::Large,
    }
}

fn density_class(value: SettingsListDensity) -> &'static str {
    match value {
        SettingsListDensity::Compact => "settings-density-compact",
        SettingsListDensity::Default => "settings-density-default",
        SettingsListDensity::Spacious => "settings-density-spacious",
    }
}

#[path = "render/control_layout.rs"]
mod control_layout;
use control_layout::interactive_common;
pub(super) use control_layout::render;
