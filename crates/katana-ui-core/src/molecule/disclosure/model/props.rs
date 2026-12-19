use super::{
    DisclosureTriggerArea, DisclosureTypedModel, UiDisclosureIndicatorPosition, UiDisclosureProps,
    UiDisclosureTriggerArea, UiNodeKind, native_modal_props, popover_props,
};

pub(super) fn disclosure_props(model: &DisclosureTypedModel) -> UiDisclosureProps {
    UiDisclosureProps {
        controlled: model.controlled,
        multiple: model.multiple,
        indicator_position: indicator_position(&model.indicator_position),
        trigger_area: trigger_area(model.trigger_area),
        toggle_icon: model.toggle_icon.clone(),
        tree_mode: model.tree_mode,
        reduced_motion: model.reduced_motion,
        body_border: model.body_border,
        selected: model.selected,
        depth: model.depth,
        show_lines: model.show_lines,
    }
}

pub(super) fn modal_props(
    kind: UiNodeKind,
    model: &DisclosureTypedModel,
) -> crate::render_model::UiModalProps {
    if kind == UiNodeKind::Modal {
        return native_modal_props(model);
    }
    crate::render_model::UiModalProps::default()
}

pub(super) fn render_popover_props(
    kind: UiNodeKind,
    model: &DisclosureTypedModel,
) -> crate::render_model::UiPopoverProps {
    if kind == UiNodeKind::Popover {
        return popover_props(model);
    }
    crate::render_model::UiPopoverProps::default()
}

pub(super) fn indicator_position(value: &str) -> UiDisclosureIndicatorPosition {
    match value {
        "leading" | "start" => UiDisclosureIndicatorPosition::Leading,
        "none" => UiDisclosureIndicatorPosition::None,
        _ => UiDisclosureIndicatorPosition::Trailing,
    }
}

pub(super) fn trigger_area(value: DisclosureTriggerArea) -> UiDisclosureTriggerArea {
    match value {
        DisclosureTriggerArea::IconOnly => UiDisclosureTriggerArea::IconOnly,
        DisclosureTriggerArea::IconAndText => UiDisclosureTriggerArea::IconAndText,
        DisclosureTriggerArea::WholeElement => UiDisclosureTriggerArea::WholeElement,
        DisclosureTriggerArea::TextOnly => UiDisclosureTriggerArea::TextOnly,
    }
}
