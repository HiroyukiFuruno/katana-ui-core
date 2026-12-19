#[path = "status_shortcut_contract/shortcut_cases.rs"]
mod shortcut_cases;

use katana_ui_core::interaction::placement::{AnchorKind, Placement, PlacementRequest, Rect, Size};

use katana_ui_core::molecule::{
    ProgressMeterShape, ProgressMeterSpec, StatusBar, StatusBarAction, StatusBarContractViolation,
    StatusBarDensity, StatusBarEvent, StatusBarMode, StatusBarPopoverSpec, StatusBarSegment,
    StatusBarSegmentAlignment,
};

use katana_ui_core::render_model::{
    UiCommonProps, UiDismissAction, UiNodeId, UiNodeKind, UiSize, UiTone, UiTree,
};

#[path = "status_shortcut_contract/bar_status_popover.rs"]
mod bar_status_popover;

#[path = "status_shortcut_contract/bar_status_meter.rs"]
mod bar_status_meter;
