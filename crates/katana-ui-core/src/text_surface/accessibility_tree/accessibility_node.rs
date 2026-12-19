use super::{
    AccessibilityLabel, AccessibilityNodeInput, AccessibilityRole, TextAreaState,
    TextSurfaceAccessibilityAction, TextSurfaceAccessibilityActionKind,
    TextSurfaceAccessibilityLabels, TextSurfaceAccessibilityNode, TextSurfaceAccessibilityTarget,
    TextSurfaceAccessibilityTree, TextSurfaceAccessibilityTreeInput, UiRect, UiTextSelectionRange,
    accessibility_action_enabled, gutter_accessibility_targets,
};

pub(in super::super) fn accessibility_tree(
    input: TextSurfaceAccessibilityTreeInput<'_>,
) -> TextSurfaceAccessibilityTree {
    let TextSurfaceAccessibilityTreeInput {
        layout,
        state,
        label,
        labels,
        context_target_label,
        disabled_reason,
        gutter,
        gutter_width,
        surface_bounds,
        active_row,
        hovered_rows,
    } = input;
    let selection =
        layout.grapheme_range_for_byte_offsets(state.selection.start, state.selection.end);
    let root =
        surface_accessibility_node(label, surface_bounds, state, &disabled_reason, selection);
    let gutter_targets = gutter_accessibility_targets(
        layout,
        gutter,
        gutter_width,
        active_row,
        hovered_rows,
        state,
        disabled_reason.clone(),
    );
    let context_target = context_accessibility_node(
        context_target_label,
        surface_bounds,
        state,
        &disabled_reason,
        selection,
    );
    TextSurfaceAccessibilityTree {
        root,
        gutter_targets,
        context_target,
        actions: accessibility_actions(labels, state),
    }
}

pub(super) fn surface_accessibility_node(
    label: String,
    bounds: UiRect,
    state: &TextAreaState,
    disabled_reason: &Option<String>,
    selection: UiTextSelectionRange,
) -> TextSurfaceAccessibilityNode {
    accessibility_node(AccessibilityNodeInput {
        target: TextSurfaceAccessibilityTarget::Surface,
        role: AccessibilityRole::Input,
        label,
        bounds,
        active: false,
        hovered: false,
        state,
        disabled_reason: disabled_reason.clone(),
        selection: Some(selection),
        description: None,
    })
}

pub(super) fn context_accessibility_node(
    label: Option<&str>,
    bounds: UiRect,
    state: &TextAreaState,
    disabled_reason: &Option<String>,
    selection: UiTextSelectionRange,
) -> Option<TextSurfaceAccessibilityNode> {
    label.filter(|value| !value.is_empty()).map(|value| {
        accessibility_node(AccessibilityNodeInput {
            target: TextSurfaceAccessibilityTarget::ContextSelection,
            role: AccessibilityRole::Button,
            label: value.to_string(),
            bounds,
            active: false,
            hovered: false,
            state,
            disabled_reason: disabled_reason.clone(),
            selection: Some(selection),
            description: None,
        })
    })
}

pub(super) fn accessibility_node(
    input: AccessibilityNodeInput<'_>,
) -> TextSurfaceAccessibilityNode {
    let AccessibilityNodeInput {
        target,
        role,
        label,
        bounds,
        active,
        hovered,
        state,
        disabled_reason,
        selection,
        description,
    } = input;
    TextSurfaceAccessibilityNode {
        target,
        role,
        label: AccessibilityLabel::new(label),
        bounds,
        active,
        hovered,
        focused: state.focused,
        editable: !state.readonly && !state.disabled,
        readonly: state.readonly,
        disabled: state.disabled,
        disabled_reason: state.disabled.then_some(disabled_reason).flatten(),
        description,
        selection,
    }
}

pub(super) fn accessibility_actions(
    labels: &TextSurfaceAccessibilityLabels,
    state: &TextAreaState,
) -> Vec<TextSurfaceAccessibilityAction> {
    [
        TextSurfaceAccessibilityActionKind::Copy,
        TextSurfaceAccessibilityActionKind::Cut,
        TextSurfaceAccessibilityActionKind::Paste,
        TextSurfaceAccessibilityActionKind::Undo,
        TextSurfaceAccessibilityActionKind::Redo,
    ]
    .into_iter()
    .filter_map(|kind| {
        labels
            .label_for(kind)
            .cloned()
            .map(|label| TextSurfaceAccessibilityAction {
                kind,
                label,
                enabled: accessibility_action_enabled(kind, state),
            })
    })
    .collect()
}
