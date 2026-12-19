#![cfg(feature = "egui")]
#[path = "text_command_surface/assertions.rs"]
mod assertions;
#[path = "text_command_surface/fixtures.rs"]
mod fixtures;
#[path = "text_command_surface/harness.rs"]
mod harness;
#[path = "text_command_surface/scenario.rs"]
mod scenario;
#[path = "text_command_surface/support.rs"]
mod support;

#[path = "egui_text_command_surface_contract/text_command_surface_contract.rs"]
mod text_command_surface_contract;

#[test]
fn actual_egui_text_command_surface_scrolls_context_menu_overflow_from_actual_input()
-> Result<(), Box<dyn std::error::Error>> {
    scenario::actual_egui_text_command_surface_scrolls_context_menu_overflow_from_actual_input()
}
