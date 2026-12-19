use super::*;

pub(super) fn presentation_for(
    read_only: bool,
    document: bool,
) -> EguiTextCommandSurfacePresentation {
    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new(if read_only { "read-only" } else { "editable" }).readonly(read_only),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 800, 480),
    ));
    EguiTextCommandSurfacePresentation {
        text_state_id: document
            .then(|| katana_ui_core::render_model::UiStateId::new("global-action")),
        text: TextSurfacePresentation::from_props(text.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    }
}

pub(super) fn presentation(read_only: bool) -> EguiTextCommandSurfacePresentation {
    presentation_for(read_only, true)
}

pub(super) fn lease(
    revision: u64,
    read_only: bool,
    enabled: bool,
    _seen: Rc<RefCell<Vec<KucGlobalActionTarget>>>,
) -> EguiTextCommandSurfaceHostProjectionLease {
    lease_with_focus_policy(
        revision,
        read_only,
        enabled,
        _seen,
        KucGlobalActionFocusPolicy::Any,
    )
}

pub(super) fn lease_with_focus_policy(
    revision: u64,
    read_only: bool,
    enabled: bool,
    _seen: Rc<RefCell<Vec<KucGlobalActionTarget>>>,
    focus_policy: KucGlobalActionFocusPolicy,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let target = KucGlobalActionTarget::from_opaque_bytes(b"same-global-target");
    let action = KucGlobalAction::new(
        target,
        "Global action",
        KucGlobalShortcut::new(
            egui::Key::F,
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        ),
    )
    .enabled(enabled);
    let action = action.focus_policy(focus_policy);
    let projection = KucGlobalActionsProjection::new("Global actions").action(action);
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"global-action-root",
        presentation(read_only),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("global-action token");
    EguiTextCommandSurfaceHostProjectionLease::new(token, |_context: KucRootEventBatchContext| {
        Ok::<_, katana_ui_core::egui::text_command_surface::KucOpaqueHostEffectError>(None)
    })
    .with_global_actions(projection)
}

pub(super) fn lease_case(
    revision: u64,
    read_only: bool,
    document: bool,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"global-action-root",
        presentation_for(read_only, document),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("global-action token");
    let action = KucGlobalAction::new(
        KucGlobalActionTarget::from_opaque_bytes(b"same-global-target"),
        "Global action",
        KucGlobalShortcut::new(
            egui::Key::F,
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        ),
    );
    EguiTextCommandSurfaceHostProjectionLease::new(token, |_context: KucRootEventBatchContext| {
        Ok(None)
    })
    .with_global_actions(KucGlobalActionsProjection::new("Global actions").action(action))
}

pub(super) fn lease_with_search_action(revision: u64) -> EguiTextCommandSurfaceHostProjectionLease {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"global-action-root",
        presentation_for(false, true),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("global-action token");
    let global = KucGlobalAction::new(
        KucGlobalActionTarget::from_opaque_bytes(b"global-target"),
        "Global action",
        KucGlobalShortcut::new(
            egui::Key::F,
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        ),
    );
    let search = KucGlobalAction::new(
        KucGlobalActionTarget::from_opaque_bytes(b"document-search-target"),
        "Document search",
        KucGlobalShortcut::new(egui::Key::F, egui::Modifiers::COMMAND),
    );
    EguiTextCommandSurfaceHostProjectionLease::new(token, |_context: KucRootEventBatchContext| {
        Ok(None)
    })
    .with_global_actions(
        KucGlobalActionsProjection::new("Global actions")
            .action(global)
            .action(search),
    )
}

pub(super) fn lease_without_global_actions(
    revision: u64,
    read_only: bool,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"global-action-root",
        presentation(read_only),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("global-action token");
    EguiTextCommandSurfaceHostProjectionLease::new(token, |_context: KucRootEventBatchContext| {
        Ok::<_, katana_ui_core::egui::text_command_surface::KucOpaqueHostEffectError>(None)
    })
}

#[test]
fn disabled_root_with_closed_global_menu_settles_without_repaint_requests() {
    let baseline_context = egui::Context::default();
    let mut baseline = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease_without_global_actions(1, false))
        .expect("baseline root");
    assert_idle_repaint_delay(&baseline_context, &mut baseline, true, "baseline root");

    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease_case(1, false, false))
        .expect("global action root without document");
    assert_idle_repaint_delay(&context, &mut root, true, "global root");
}
