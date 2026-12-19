use crate::catalog::{StoryCatalog, StoryExample};

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::{UiAction, UiCallbackLog};

use katana_ui_core::render_model::UiStateId;

use katana_ui_core::{atom, molecule};

const DRAG_AND_DROP_PRESET_COUNT: usize = 5;

struct DragAndDropHarness {
    source: atom::Badge,
    target: atom::Badge,
}

fn reorder_list_preset() -> DragAndDropPreset {
    DragAndDropPreset {
        name: "reorder list",
        payload: "katana-ui-core/list-row:item-02",
        target: "list:item-04",
        policy: DropPolicy::MoveAfter,
        autoscroll: "edge=24 speed=medium",
        keyboard_draggable: true,
        target_enabled: true,
        outcome: DragAndDropOutcome::Drop("reorder_list_drop"),
    }
}

fn tab_reorder_preset() -> DragAndDropPreset {
    DragAndDropPreset {
        name: "tab reorder",
        payload: molecule::CLOSEABLE_TAB_DRAG_TAG,
        target: "tab:settings",
        policy: DropPolicy::MoveBefore,
        autoscroll: "edge=16 speed=slow",
        keyboard_draggable: true,
        target_enabled: true,
        outcome: DragAndDropOutcome::Drop("tab_reorder_drop"),
    }
}

fn attachment_drop_preset() -> DragAndDropPreset {
    DragAndDropPreset {
        name: "attachment drop",
        payload: "consumer/chat-attachment:image.png",
        target: "composer:attachments",
        policy: DropPolicy::CopyInside,
        autoscroll: "edge=32 speed=fast",
        keyboard_draggable: false,
        target_enabled: true,
        outcome: DragAndDropOutcome::Drop("attachment_drop_accept"),
    }
}

fn keyboard_drag_preset() -> DragAndDropPreset {
    DragAndDropPreset {
        name: "keyboard drag",
        payload: "katana-ui-core/list-row:item-01",
        target: "list:item-03",
        policy: DropPolicy::MoveAfter,
        autoscroll: "edge=24 speed=keyboard",
        keyboard_draggable: true,
        target_enabled: false,
        outcome: DragAndDropOutcome::Cancel("keyboard_drag_cancel"),
    }
}

struct DragAndDropPreset {
    name: &'static str,
    payload: &'static str,
    target: &'static str,
    policy: DropPolicy,
    autoscroll: &'static str,
    keyboard_draggable: bool,
    target_enabled: bool,
    outcome: DragAndDropOutcome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DropPolicy {
    MoveAfter,
    MoveBefore,
    CopyOutline,
    CopyInside,
}

impl DropPolicy {
    const fn label(self) -> &'static str {
        match self {
            Self::MoveAfter => "Accept(move, indicator=after)",
            Self::MoveBefore => "Accept(move, indicator=before)",
            Self::CopyOutline => "Accept(copy, indicator=outline)",
            Self::CopyInside => "Accept(copy, indicator=inside)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DragAndDropOutcome {
    Drop(&'static str),
    Cancel(&'static str),
}

impl DragAndDropOutcome {
    const fn action(self) -> &'static str {
        match self {
            Self::Drop(action) | Self::Cancel(action) => action,
        }
    }

    const fn committed(self) -> bool {
        matches!(self, Self::Drop(_))
    }

    const fn final_event(self) -> DragAndDropEvent {
        match self {
            Self::Drop(_) => DragAndDropEvent::Drop,
            Self::Cancel(_) => DragAndDropEvent::DragCancel,
        }
    }

    const fn event_sequence(self) -> &'static str {
        match self {
            Self::Drop(_) => "DragStart > DragMove > DragEnter > Drop > DragEnd(committed=true)",
            Self::Cancel(_) => {
                "DragStart(Space) > DragMove(ArrowDown) > DragEnter > DragCancel(Esc) > DragEnd(committed=false)"
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DragAndDropEvent {
    DragStart,
    DragEnter,
    Drop,
    DragCancel,
}

fn log(
    target: &UiStateId,
    action: &str,
    before: impl Into<String>,
    after: impl Into<String>,
) -> UiCallbackLog {
    UiCallbackLog::new(target.clone(), action, before, after)
}

#[path = "drag_and_drop_story/drop_drag_preset.rs"]
mod drop_drag_preset;
pub(super) use drop_drag_preset::story;
