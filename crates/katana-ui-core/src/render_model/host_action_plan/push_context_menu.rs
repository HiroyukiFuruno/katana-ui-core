use super::{
    UI_DISCLOSURE_TOGGLE_ACTION_ID, UI_IMAGE_HIGHLIGHT_ACTION_ID, UI_LINK_OPEN_ACTION_ID,
    UiContextMenuItemKind, UiHostActionKind, UiHostActionPayload, UiHostActionPlan,
    UiImageSurfaceHighlight, UiNode, UiNodeKind,
};

impl UiHostActionPlan {
    pub(super) fn push_text_entry_icon_buttons(node: &UiNode, plans: &mut Vec<Self>) {
        for slot in &node.props().text_entry.trailing_icon_buttons {
            let Some(action) = &slot.action else {
                continue;
            };
            if action.callback.trim().is_empty() {
                continue;
            }
            plans.push(Self {
                target: node.id().clone(),
                action_id: action.callback.clone(),
                label: action.label.clone(),
                kind: UiHostActionKind::Custom,
                enabled: node_enabled(node),
                payload: String::new(),
                typed_payload: UiHostActionPayload::None,
            });
        }
    }

    pub(super) fn push_text_links(node: &UiNode, plans: &mut Vec<Self>) {
        for span in &node.props().text.spans {
            if span.link_target.trim().is_empty() {
                continue;
            }
            plans.push(Self {
                target: node.id().clone(),
                action_id: UI_LINK_OPEN_ACTION_ID.to_string(),
                label: span.text.clone(),
                kind: UiHostActionKind::Navigation,
                enabled: node_enabled(node),
                payload: span.link_target.clone(),
                typed_payload: UiHostActionPayload::None,
            });
        }
    }

    pub(super) fn push_accordion_toggle(node: &UiNode, plans: &mut Vec<Self>) {
        if node.kind() != UiNodeKind::Accordion {
            return;
        }
        plans.push(Self {
            target: node.id().clone(),
            action_id: UI_DISCLOSURE_TOGGLE_ACTION_ID.to_string(),
            label: node.props().label.clone(),
            kind: UiHostActionKind::Disclosure,
            enabled: node_enabled(node),
            payload: format!("open={}", node.props().interaction.open),
            typed_payload: UiHostActionPayload::None,
        });
    }

    pub(super) fn push_image_highlights(node: &UiNode, plans: &mut Vec<Self>) {
        if node.kind() != UiNodeKind::ImageSurface {
            return;
        }
        for highlight in &node.props().image_surface.highlight_rects {
            plans.push(Self {
                target: node.id().clone(),
                action_id: UI_IMAGE_HIGHLIGHT_ACTION_ID.to_string(),
                label: highlight.label.clone(),
                kind: UiHostActionKind::SurfaceControl,
                enabled: node_enabled(node),
                payload: highlight_payload(highlight),
                typed_payload: UiHostActionPayload::None,
            });
        }
    }
}

pub(super) fn is_button_like(kind: UiNodeKind) -> bool {
    matches!(
        kind,
        UiNodeKind::Button
            | UiNodeKind::TextButton
            | UiNodeKind::SvgButton
            | UiNodeKind::IconTextButton
    )
}

pub(super) fn node_enabled(node: &UiNode) -> bool {
    !node.props().disabled && !node.props().common.disabled
}

pub(super) fn highlight_payload(highlight: &UiImageSurfaceHighlight) -> String {
    format!(
        "rect={},{},{},{} current={}",
        highlight.rect.x,
        highlight.rect.y,
        highlight.rect.width,
        highlight.rect.height,
        highlight.current
    )
}

pub(super) fn context_menu_item_allows_child_dispatch(kind: UiContextMenuItemKind) -> bool {
    !matches!(
        kind,
        UiContextMenuItemKind::Divider | UiContextMenuItemKind::Section
    )
}

pub(super) fn context_menu_host_action_kind(kind: UiContextMenuItemKind) -> UiHostActionKind {
    match kind {
        UiContextMenuItemKind::Action => UiHostActionKind::Command,
        UiContextMenuItemKind::Toggle | UiContextMenuItemKind::Radio => UiHostActionKind::Custom,
        UiContextMenuItemKind::Submenu
        | UiContextMenuItemKind::Section
        | UiContextMenuItemKind::Divider => UiHostActionKind::Custom,
    }
}

pub(super) fn context_menu_kind_name(kind: UiContextMenuItemKind) -> &'static str {
    match kind {
        UiContextMenuItemKind::Action => "action",
        UiContextMenuItemKind::Toggle => "toggle",
        UiContextMenuItemKind::Radio => "radio",
        UiContextMenuItemKind::Submenu => "submenu",
        UiContextMenuItemKind::Section => "section",
        UiContextMenuItemKind::Divider => "divider",
    }
}

pub(super) fn child_path(parent_path: &[usize], child_index: usize) -> Vec<usize> {
    let mut path = parent_path.to_vec();
    path.push(child_index);
    path
}
