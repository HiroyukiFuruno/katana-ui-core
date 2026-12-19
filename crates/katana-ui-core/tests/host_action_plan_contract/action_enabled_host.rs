use super::node_surface_task::{
    secondary_surface_fit_node, secondary_surface_zoom_node, surface_controls_node,
    surface_fit_node, surface_fullscreen_node, surface_zoom_node,
};
use super::*;

#[test]
fn generic_host_action_plan_collects_action_ids_and_enabled_state() -> Result<(), String> {
    let tree = UiTree::new(
        Column::new()
            .child(Toolbar::new("Media").child(Button::new("Copy").command(APP_TOOLBAR_COPY)))
            .child(Input::new("Search").trailing_svg_icon_button(
                "Clear",
                "<svg />",
                APP_SEARCH_CLEAR,
            ))
            .child(Text::new("Link").text_spans(vec![link_span()]))
            .child(Accordion::new("Details").open(true))
            .child(image_surface()?)
            .child(surface_controls_node())
            .child(surface_zoom_node())
            .child(surface_fit_node())
            .child(secondary_surface_fit_node())
            .child(secondary_surface_zoom_node())
            .child(surface_fullscreen_node()),
    );

    let actions = UiHostActionPlan::collect_from_tree(&tree);

    assert!(has_enabled(&actions, APP_TOOLBAR_COPY));
    assert!(has_enabled(&actions, APP_SEARCH_CLEAR));
    assert!(has_enabled(&actions, UI_LINK_OPEN_ACTION_ID));
    assert!(has_enabled(&actions, UI_DISCLOSURE_TOGGLE_ACTION_ID));
    assert!(has_enabled(&actions, UI_IMAGE_HIGHLIGHT_ACTION_ID));
    assert!(has_disabled(&actions, UI_SURFACE_PRIMARY));
    assert!(has_enabled_kind(
        &actions,
        UI_SURFACE_ZOOM_IN,
        UiHostActionKind::SurfaceControl
    ));
    assert!(has_enabled_kind(
        &actions,
        UI_SURFACE_FIT,
        UiHostActionKind::SurfaceControl
    ));
    assert!(has_enabled_kind(
        &actions,
        UI_SURFACE_SECONDARY_FIT,
        UiHostActionKind::SurfaceControl
    ));
    assert!(has_enabled_kind(
        &actions,
        UI_SURFACE_SECONDARY_ZOOM,
        UiHostActionKind::SurfaceControl
    ));
    assert!(has_enabled_kind(
        &actions,
        UI_SURFACE_FULLSCREEN,
        UiHostActionKind::SurfaceControl
    ));
    Ok(())
}

#[test]
fn text_span_action_is_typed_from_host_action_plan() {
    let tree = UiTree::new(
        Column::new()
            .child(Text::new("Link").text_spans(vec![link_span()]))
            .child(Accordion::new("Details").open(true))
            .child(
                UiNode::from(Stack::new().child(Text::new("code"))).host_action(
                    UiHostActionSpec::surface_control("ui.code.copy", "Copy").payload("code-node"),
                ),
            ),
    );

    let actions = UiHostActionPlan::collect_from_tree(&tree)
        .into_iter()
        .filter_map(|action| action.text_span_action())
        .collect::<Vec<_>>();

    assert!(actions.contains(&UiTextSpanAction::OpenLink {
        target: "https://example.test/release".to_string(),
    }));
    assert!(actions.iter().any(|action| {
        matches!(
            action,
            UiTextSpanAction::ToggleAccordion { node_id, open: true }
                if !node_id.is_empty()
        )
    }));
    assert!(actions.iter().any(|action| {
        action
            .accordion_toggle_action()
            .is_some_and(|toggle| !toggle.node_id.is_empty() && !toggle.requested_open)
    }));
    assert!(actions.contains(&UiTextSpanAction::CopyCode {
        node_id: "code-node".to_string(),
    }));
}

#[test]
fn accordion_text_action_exposes_requested_open_without_consumer_inversion() -> Result<(), String> {
    let closed = UiTree::new(Accordion::new("Closed").open(false));
    let open = UiTree::new(Accordion::new("Open").open(true));

    let closed_action = accordion_toggle_action(&closed)?;
    let open_action = accordion_toggle_action(&open)?;

    assert!(closed_action.requested_open);
    assert!(!open_action.requested_open);
    Ok(())
}

pub(super) fn link_span() -> UiTextSpan {
    UiTextSpan {
        text: "release notes".to_string(),
        style: UiTextSpanStyle {
            underline: true,
            ..UiTextSpanStyle::default()
        },
        link_target: "https://example.test/release".to_string(),
    }
}

pub(super) fn accordion_toggle_action(
    tree: &UiTree,
) -> Result<katana_ui_core::render_model::UiAccordionToggleAction, String> {
    UiHostActionPlan::collect_from_tree(tree)
        .into_iter()
        .filter_map(|action| action.text_span_action())
        .find_map(|action| action.accordion_toggle_action())
        .ok_or_else(|| "accordion toggle action missing".to_string())
}

pub(super) fn image_surface() -> Result<ImageSurface, String> {
    ImageSurface::from_rgba("Preview", "sha", 1, 1, vec![0, 0, 0, 255])
        .map(|surface| {
            surface.highlight_rect(UiImageSurfaceHighlight::current_search_hit(
                UiRect::new(1, 2, 3, 4),
                "current search hit",
            ))
        })
        .map_err(|error| error.to_string())
}

pub(super) fn has_enabled(actions: &[UiHostActionPlan], action_id: &str) -> bool {
    actions
        .iter()
        .any(|action| action.action_id == action_id && action.enabled)
}

pub(super) fn has_enabled_kind(
    actions: &[UiHostActionPlan],
    action_id: &str,
    kind: UiHostActionKind,
) -> bool {
    actions
        .iter()
        .any(|action| action.action_id == action_id && action.enabled && action.kind == kind)
}
