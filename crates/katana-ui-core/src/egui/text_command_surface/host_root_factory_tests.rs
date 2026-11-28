use super::*;
use crate::egui::text_command_surface::{
    TabStripControlPresentation, TabStripCorrelation, TabStripNavigationPresentation,
    TabStripProjection, TabStripScrollPresentation, TabStripText,
};
use crate::molecule::command_chrome::{
    CommandChromeAction, CommandChromeToolbarPresentation, FloatingCommandToolbarVisibility,
};
use crate::molecule::structured::source_address_strip::{
    SourceAddressPresentation, SourceAddressStrip,
};
use crate::molecule::{DiagnosticsList, StatusBar, StatusBarSegment};
use crate::render_model::UiTextSpan;
use crate::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};
use egui::RawInput;

#[path = "host_root_factory_tests/lease_contract.rs"]
mod lease_contract;
#[path = "host_root_factory_tests/lease_identity.rs"]
mod lease_identity;
#[path = "host_root_factory_tests/preserving_state_drag.rs"]
mod preserving_state_drag;
#[path = "host_root_factory_tests/synchronization_contract.rs"]
mod synchronization_contract;
#[path = "host_root_factory_tests/token_contract.rs"]
mod token_contract;

#[path = "host_root_factory_tests/navigation_contract.rs"]
mod navigation_contract;
#[path = "host_root_factory_tests/navigation_discard_contract.rs"]
mod navigation_discard_contract;
#[path = "host_root_factory_tests/navigation_input_contract.rs"]
mod navigation_input_contract;

#[path = "host_root_factory_tests/preview_controls_contract.rs"]
mod preview_controls_contract;

#[path = "host_root_factory_tests/ordered_history_contract.rs"]
mod ordered_history_contract;

#[path = "host_root_factory_tests/discard_delivery_contract.rs"]
mod discard_delivery_contract;

#[path = "host_root_factory_tests/search_focus_contract.rs"]
mod search_focus_contract;

#[path = "host_root_factory_tests/input_policy_contract.rs"]
mod input_policy_contract;

#[path = "host_root_factory_tests/diagnostics_controls_contract.rs"]
mod diagnostics_controls_contract;

#[path = "host_root_factory_tests/input_actions.rs"]
mod input_actions;

#[path = "host_root_factory_tests/preview_controls_hover_contract.rs"]
mod preview_controls_hover_contract;

#[path = "host_root_factory_tests/gutter_click_contract.rs"]
mod gutter_click_contract;

#[path = "host_root_factory_tests/control_navigation_contract.rs"]
mod control_navigation_contract;
#[path = "host_root_factory_tests/discard_text_contract.rs"]
mod discard_text_contract;
#[path = "host_root_factory_tests/history_menu_contract.rs"]
mod history_menu_contract;
#[path = "host_root_factory_tests/history_menu_support.rs"]
mod history_menu_support;
