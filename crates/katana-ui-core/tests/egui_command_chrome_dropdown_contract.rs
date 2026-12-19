#![cfg(feature = "egui")]

use katana_ui_core::egui::command_chrome::{
    CommandChromePaintStyle, CommandChromeRasterStyle, EguiCommandChromeAdapter,
    EguiCommandChromeOutput,
};

use katana_ui_core::molecule::RgbaColor;

use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeDisplayMode, CommandChromeDropdown,
    CommandChromeDropdownCloseReason, CommandChromeDropdownItem, CommandChromeDropdownTrigger,
    CommandChromeToolbar, CommandChromeToolbarEvent,
};

use katana_ui_core::molecule::toolbar::SplitAction;

use katana_ui_core::render_model::UiIconProps;

use katana_ui_core::theme::{FontFamily, FontToken};

const SCREEN_WIDTH: f32 = 640.0;

const SCREEN_HEIGHT: f32 = 240.0;

#[path = "egui_command_chrome_dropdown_contract/dropdown_item_actual.rs"]
mod dropdown_item_actual;
use dropdown_item_actual::{frame, open_dropdown, run_frame};

#[path = "egui_command_chrome_dropdown_contract/actual_command_egui.rs"]
mod actual_command_egui;
use actual_command_egui::{center, contains_bounds, expect_output, key_event, paint_style};

#[path = "egui_command_chrome_dropdown_contract/menu_dropdown_item.rs"]
mod menu_dropdown_item;
use menu_dropdown_item::{menu_only_toolbar, pointer_button};
