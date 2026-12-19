use super::{
    DisclosureTypedModel, MoleculeState, UiAction, UiActionResult, UiActionSource, UiNodeKind,
    accepts_accordion_trigger, dismiss_if_allowed, focus_return_value, handled,
    is_accordion_trigger_action, is_accordion_trigger_source, is_modal_lifecycle_action,
    popover_focus_return,
};

pub(in super::super) fn apply_disclosure_action(
    state: &mut MoleculeState,
    model: &DisclosureTypedModel,
    kind: UiNodeKind,
    action: &UiAction,
) -> UiActionResult {
    let before = state.interaction();
    if action.target() != &state.state_id || state.disabled {
        return UiActionResult::ignored(state.state_id.clone(), before);
    }
    if apply_kind_action(state, model, kind, action) {
        return handled(state.state_id.clone(), action, before, state.interaction());
    }
    if kind == UiNodeKind::Accordion && is_accordion_trigger_action(action) {
        return UiActionResult::ignored(state.state_id.clone(), before);
    }
    if kind == UiNodeKind::Modal && is_modal_lifecycle_action(action) {
        return UiActionResult::ignored(state.state_id.clone(), before);
    }
    state.apply_action(action, false)
}

pub(super) fn apply_kind_action(
    state: &mut MoleculeState,
    model: &DisclosureTypedModel,
    kind: UiNodeKind,
    action: &UiAction,
) -> bool {
    match kind {
        UiNodeKind::Tooltip => apply_tooltip_action(state, model, action),
        UiNodeKind::Accordion => apply_toggle_action(state, model, action),
        UiNodeKind::Modal => apply_modal_action(state, model, action),
        UiNodeKind::Popover => apply_popover_action(state, model, action),
        _ => false,
    }
}

pub(super) fn apply_tooltip_action(
    state: &mut MoleculeState,
    model: &DisclosureTypedModel,
    action: &UiAction,
) -> bool {
    match action {
        UiAction::SetHover { hovered, .. } if model.hover_trigger => {
            state.transient.hovered = *hovered;
            state.open = *hovered;
            true
        }
        UiAction::SetFocus { focused, .. } if model.focus_trigger => {
            state.transient.focused = *focused;
            state.open = *focused;
            true
        }
        UiAction::Press {
            source: UiActionSource::Tooltip,
            ..
        } => toggle_open(state),
        _ => false,
    }
}

pub(super) fn apply_toggle_action(
    state: &mut MoleculeState,
    model: &DisclosureTypedModel,
    action: &UiAction,
) -> bool {
    match action {
        UiAction::Press { source, .. } if accepts_accordion_trigger(model, *source) => {
            if model.controlled {
                state.value = format!("requested_open={}", !state.open);
                return true;
            }
            toggle_open(state)
        }
        UiAction::Press { source, .. } if is_accordion_trigger_source(*source) => false,
        _ => false,
    }
}

pub(super) fn apply_modal_action(
    state: &mut MoleculeState,
    model: &DisclosureTypedModel,
    action: &UiAction,
) -> bool {
    match action {
        UiAction::Press {
            source: UiActionSource::ModalEscape,
            ..
        } => dismiss_if_allowed(
            state,
            model.escape_dismiss,
            "escape",
            focus_return_value(&model.focus_return),
        ),
        UiAction::Press {
            source: UiActionSource::ModalBackdrop,
            ..
        } => dismiss_if_allowed(
            state,
            model.outside_click_dismiss,
            "backdrop",
            focus_return_value(&model.focus_return),
        ),
        _ => false,
    }
}

pub(super) fn apply_popover_action(
    state: &mut MoleculeState,
    model: &DisclosureTypedModel,
    action: &UiAction,
) -> bool {
    match action {
        UiAction::Press {
            source: UiActionSource::Popover,
            ..
        } => toggle_open(state),
        UiAction::SetFocus { focused, .. } if model.keep_open_on_inner_focus => {
            state.transient.focused = *focused;
            if *focused {
                state.open = true;
            }
            true
        }
        UiAction::Dismiss { .. } if model.keep_open_on_inner_focus && state.transient.focused => {
            true
        }
        UiAction::Dismiss { .. } => {
            dismiss_if_allowed(state, true, "dismiss", popover_focus_return(model))
        }
        UiAction::Press {
            source: UiActionSource::ModalBackdrop,
            ..
        } => dismiss_if_allowed(
            state,
            model.outside_click_dismiss,
            "outside",
            popover_focus_return(model),
        ),
        UiAction::Press {
            source: UiActionSource::ModalEscape,
            ..
        } => dismiss_if_allowed(
            state,
            model.escape_dismiss,
            "escape",
            popover_focus_return(model),
        ),
        _ => false,
    }
}

pub(super) fn toggle_open(state: &mut MoleculeState) -> bool {
    state.open = !state.open;
    true
}
