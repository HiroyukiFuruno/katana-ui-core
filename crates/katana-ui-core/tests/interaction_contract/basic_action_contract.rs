use katana_ui_core::atom::{
    Badge, Button, Checkbox, ColorSwatch, Input, LoadingDots, ProgressBar, Radio, SlideControl,
    Toggle,
};

use katana_ui_core::component::{ComponentAction, ComponentStateBinding};

use katana_ui_core::interaction::{RgbaActionValue, UiAction, UiActionSource};

use katana_ui_core::render_model::{UiNode, UiProgressMode};

use katana_ui_core::state::UiStateHandle;

const PROGRESS_PERCENT: u8 = 64;

const COLOR_RED: u8 = 64;

const COLOR_GREEN: u8 = 128;

const COLOR_BLUE: u8 = 255;

const COLOR_ALPHA: u8 = 204;

const COLOR_HUE: u16 = 215;

const COLOR_RGBA: &str = "rgba(64, 128, 255, 204)";

#[test]
fn progress_action_updates_typed_progress_props() {
    let mut progress = ProgressBar::new("Sync");
    let result = progress.apply_action(&UiAction::progress_changed(
        progress.state_id().clone(),
        true,
        PROGRESS_PERCENT,
    ));
    let node = UiNode::from(progress);

    assert!(result.handled);
    assert!(node.props().determinate);
    assert_eq!(PROGRESS_PERCENT, node.props().progress_percent);
    assert_eq!("progress_changed", result.callback_log[0].action);

    let mut indeterminate = ProgressBar::new("Pending");
    let result = indeterminate.apply_action(&UiAction::progress_changed(
        indeterminate.state_id().clone(),
        false,
        0,
    ));
    let node = UiNode::from(indeterminate);
    assert!(result.handled);
    assert_eq!(
        UiProgressMode::Indeterminate,
        node.props().loading_indicator.mode
    );
}

#[test]
fn loading_atom_applies_reduced_motion_to_interaction_and_indicator() {
    let mut loading = LoadingDots::new("Loading");
    let result = loading.apply_action(&UiAction::reduced_motion(loading.state_id().clone(), true));
    let node = UiNode::from(loading);

    assert!(result.handled);
    assert!(node.props().interaction.reduced_motion);
    assert!(node.props().loading_indicator.reduced_motion);
}

#[test]
fn color_action_updates_typed_color_swatch_props() {
    let mut swatch = ColorSwatch::new("Accent");
    let result = swatch.apply_action(&UiAction::color_drag(
        swatch.state_id().clone(),
        RgbaActionValue::new(COLOR_RED, COLOR_GREEN, COLOR_BLUE, COLOR_ALPHA),
        COLOR_HUE,
        false,
    ));
    let node = UiNode::from(swatch);

    assert!(result.handled);
    assert_eq!(COLOR_RGBA, node.props().color_swatch.selected_color);
    assert_eq!(COLOR_RGBA, node.props().interaction.value);
    assert_eq!("color_drag", result.callback_log[0].action);
}

#[test]
fn passive_badge_ignores_dismiss_action() {
    let mut badge = Badge::new("Ready");
    let result = badge.apply_action(&UiAction::dismiss(badge.state_id().clone()));

    assert!(!result.handled);
    assert!(result.callback_log.is_empty());
}

#[path = "basic_action_contract/state_component_owned.rs"]
mod state_component_owned;

#[path = "basic_action_contract/press_selection_value.rs"]
mod press_selection_value;
