use super::types::DisclosureTypedModel;

use crate::interaction::{UiAction, UiActionResult, UiActionSource};

use crate::molecule::state::MoleculeState;

use crate::render_model::{UiNodeKind, UiStateId};

pub(super) fn is_accordion_trigger_action(action: &UiAction) -> bool {
    matches!(
        action,
        UiAction::Press { source, .. } if is_accordion_trigger_source(*source)
    )
}

fn is_modal_lifecycle_action(action: &UiAction) -> bool {
    matches!(
        action,
        UiAction::Press {
            source: UiActionSource::ModalEscape | UiActionSource::ModalBackdrop,
            ..
        }
    )
}

fn is_accordion_trigger_source(source: UiActionSource) -> bool {
    matches!(
        source,
        UiActionSource::Accordion
            | UiActionSource::Click
            | UiActionSource::Generic
            | UiActionSource::AccordionRow
            | UiActionSource::AccordionIcon
            | UiActionSource::AccordionText
    )
}

fn accepts_accordion_trigger(model: &DisclosureTypedModel, source: UiActionSource) -> bool {
    match source {
        UiActionSource::Accordion => true,
        UiActionSource::Click | UiActionSource::Generic | UiActionSource::AccordionRow => {
            model.trigger_area == crate::molecule::DisclosureTriggerArea::WholeElement
        }
        UiActionSource::AccordionIcon => match model.trigger_area {
            crate::molecule::DisclosureTriggerArea::IconOnly
            | crate::molecule::DisclosureTriggerArea::IconAndText
            | crate::molecule::DisclosureTriggerArea::WholeElement => true,
            crate::molecule::DisclosureTriggerArea::TextOnly => false,
        },
        UiActionSource::AccordionText => match model.trigger_area {
            crate::molecule::DisclosureTriggerArea::IconAndText
            | crate::molecule::DisclosureTriggerArea::WholeElement
            | crate::molecule::DisclosureTriggerArea::TextOnly => true,
            crate::molecule::DisclosureTriggerArea::IconOnly => false,
        },
        _ => false,
    }
}

fn focus_return_value(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_string())
}

fn popover_focus_return(model: &DisclosureTypedModel) -> Option<String> {
    model
        .focus_return_target
        .as_ref()
        .map(|target| target.as_str().to_string())
        .or_else(|| focus_return_value(&model.focus_return))
}

fn dismiss_if_allowed(
    state: &mut MoleculeState,
    allowed: bool,
    reason: &str,
    focus_return: Option<String>,
) -> bool {
    if !allowed {
        return false;
    }
    state.open = false;
    state.transient.dismiss_reason = reason.to_string();
    if let Some(focus_return) = focus_return {
        state.value = format!("focus_return={focus_return}");
    }
    true
}

fn handled(
    state_id: UiStateId,
    action: &UiAction,
    before: crate::render_model::UiInteractionState,
    after: crate::render_model::UiInteractionState,
) -> UiActionResult {
    UiActionResult::handled(state_id, action, before, after)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unrelated_actions_and_sources_are_not_disclosure_triggers() {
        let mut state = MoleculeState::new(UiNodeKind::Tooltip);
        let action = UiAction::set_value(state.state_id.clone(), "value");
        let model = DisclosureTypedModel::default();

        assert!(!apply_tooltip_action(&mut state, &model, &action));
        assert!(!is_modal_lifecycle_action(&action));
        assert!(!is_accordion_trigger_source(UiActionSource::Tooltip));
        assert!(!accepts_accordion_trigger(&model, UiActionSource::Tooltip));
    }
}

#[path = "actions/action_apply_toggle.rs"]
mod action_apply_toggle;
pub(super) use action_apply_toggle::apply_disclosure_action;
#[cfg(test)]
use action_apply_toggle::apply_tooltip_action;
