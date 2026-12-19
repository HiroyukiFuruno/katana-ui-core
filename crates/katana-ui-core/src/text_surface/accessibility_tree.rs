use super::accessibility::{
    TextSurfaceAccessibilityAction, TextSurfaceAccessibilityActionKind,
    TextSurfaceAccessibilityLabels, TextSurfaceAccessibilityNode, TextSurfaceAccessibilityTarget,
    TextSurfaceAccessibilityTree,
};

use super::frame::gutter_frames;

use super::gutter::TextSurfaceGutter;

use super::layout_model::TextSurfaceLayout;

use crate::accessibility::{AccessibilityLabel, AccessibilityRole};

use crate::atom::TextAreaState;

use crate::render_model::UiRect;

use crate::text_selection::UiTextSelectionRange;

pub(super) struct TextSurfaceAccessibilityTreeInput<'a> {
    pub(super) layout: &'a TextSurfaceLayout,
    pub(super) state: &'a TextAreaState,
    pub(super) label: String,
    pub(super) labels: &'a TextSurfaceAccessibilityLabels,
    pub(super) context_target_label: Option<&'a str>,
    pub(super) disabled_reason: Option<String>,
    pub(super) gutter: Option<&'a TextSurfaceGutter>,
    pub(super) gutter_width: u32,
    pub(super) surface_bounds: UiRect,
    pub(super) active_row: Option<usize>,
    pub(super) hovered_rows: Vec<usize>,
}

fn gutter_accessibility_targets(
    layout: &TextSurfaceLayout,
    gutter: Option<&TextSurfaceGutter>,
    gutter_width: u32,
    active_row: Option<usize>,
    hovered_rows: Vec<usize>,
    state: &TextAreaState,
    disabled_reason: Option<String>,
) -> Vec<TextSurfaceAccessibilityNode> {
    gutter_frames(layout, gutter, gutter_width, active_row, hovered_rows)
        .into_iter()
        .flat_map(|frame| {
            let label = if frame.accessibility_label.is_empty() {
                frame.display_label.clone()
            } else {
                frame.accessibility_label.clone()
            };
            let row = accessibility_node(AccessibilityNodeInput {
                target: TextSurfaceAccessibilityTarget::GutterRow {
                    logical_row: frame.logical_row,
                },
                role: AccessibilityRole::Button,
                label: label.clone(),
                bounds: frame.bounds,
                active: frame.active,
                hovered: frame.hovered,
                state,
                disabled_reason: disabled_reason.clone(),
                selection: None,
                description: frame.accessibility_description.clone(),
            });
            let marker = frame.marker_id.map(|marker_id| {
                let bounds = frame.marker_bounds.unwrap_or(frame.bounds);
                accessibility_node(AccessibilityNodeInput {
                    target: TextSurfaceAccessibilityTarget::GutterMarker {
                        logical_row: frame.logical_row,
                        marker_id,
                    },
                    role: AccessibilityRole::Button,
                    label,
                    bounds,
                    active: frame.active,
                    hovered: frame.hovered,
                    state,
                    disabled_reason: disabled_reason.clone(),
                    selection: None,
                    description: frame.accessibility_description,
                })
            });
            std::iter::once(row).chain(marker).collect::<Vec<_>>()
        })
        .collect()
}

struct AccessibilityNodeInput<'a> {
    target: TextSurfaceAccessibilityTarget,
    role: AccessibilityRole,
    label: String,
    bounds: UiRect,
    active: bool,
    hovered: bool,
    state: &'a TextAreaState,
    disabled_reason: Option<String>,
    selection: Option<UiTextSelectionRange>,
    description: Option<String>,
}

fn accessibility_action_enabled(
    kind: TextSurfaceAccessibilityActionKind,
    state: &TextAreaState,
) -> bool {
    let has_selection = state.selection.start != state.selection.end;
    match kind {
        TextSurfaceAccessibilityActionKind::Copy => !state.disabled && has_selection,
        TextSurfaceAccessibilityActionKind::Cut => {
            !state.disabled && !state.readonly && has_selection
        }
        TextSurfaceAccessibilityActionKind::Paste
        | TextSurfaceAccessibilityActionKind::Undo
        | TextSurfaceAccessibilityActionKind::Redo => !state.disabled && !state.readonly,
    }
}

#[path = "accessibility_tree/accessibility_node.rs"]
mod accessibility_node;
use accessibility_node::accessibility_node;
pub(super) use accessibility_node::accessibility_tree;
