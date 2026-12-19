use super::*;

pub(super) fn presentation() -> EguiTextCommandSurfacePresentation {
    let text = TextSurface::new(
        TextSurfaceProps::new(
            katana_ui_core::atom::TextArea::new("context-enabled-text").value("本文"),
            Vec::<UiTextSpan>::new(),
            TextSurfaceViewport::new(0, 0, 640, 360),
        )
        .accessibility_label("Context enabled text")
        .context_target_label("Context target"),
    );
    EguiTextCommandSurfacePresentation {
        text_state_id: Some(UiStateId::new("context-enabled-text")),
        text: TextSurfacePresentation::from_props(text.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: Some(ContextMenuPresentation {
            visible: true,
            items: vec![
                ContextMenuPresentationItem::action("context.toggle", "Toggle"),
                ContextMenuPresentationItem {
                    id: "context.divider".into(),
                    label: "Divider".into(),
                    accessibility_label: String::new(),
                    icon: None,
                    enabled: false,
                    checked: false,
                    kind: ContextMenuItemKind::Divider,
                    children: Vec::new(),
                },
                ContextMenuPresentationItem::action("context.parent", "Parent").child(
                    ContextMenuPresentationItem::action("context.child", "Child"),
                ),
            ],
        }),
    }
}

pub(super) fn lease<F>(
    revision: u64,
    resolver: F,
    router_events: Rc<RefCell<usize>>,
) -> EguiTextCommandSurfaceHostProjectionLease
where
    F: FnMut(&str, bool) -> Result<bool, KucContextMenuEnabledResolverError> + 'static,
{
    lease_for_target_with_presentation(
        revision,
        b"context-enabled-root",
        presentation(),
        resolver,
        router_events,
    )
}

pub(super) fn lease_for_target<F>(
    revision: u64,
    target: &[u8],
    resolver: F,
    router_events: Rc<RefCell<usize>>,
) -> EguiTextCommandSurfaceHostProjectionLease
where
    F: FnMut(&str, bool) -> Result<bool, KucContextMenuEnabledResolverError> + 'static,
{
    lease_for_target_with_presentation(revision, target, presentation(), resolver, router_events)
}

pub(super) fn lease_for_target_with_presentation<F>(
    revision: u64,
    target: &[u8],
    presentation: EguiTextCommandSurfacePresentation,
    resolver: F,
    router_events: Rc<RefCell<usize>>,
) -> EguiTextCommandSurfaceHostProjectionLease
where
    F: FnMut(&str, bool) -> Result<bool, KucContextMenuEnabledResolverError> + 'static,
{
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        target.to_vec(),
        presentation,
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        move |context: KucRootEventBatchContext| {
            if !context.context_menu_events().is_empty() {
                *router_events.borrow_mut() += context.context_menu_events().len();
                Ok(Some(KucOpaqueHostEffectBatch::from_handler(|| Ok(()))))
            } else {
                Ok(None)
            }
        },
    )
    .with_context_menu_enabled_resolver(resolver)
}

pub(super) fn lease_with_actions<F>(
    revision: u64,
    resolver: F,
    host_actions: Rc<RefCell<Vec<String>>>,
) -> EguiTextCommandSurfaceHostProjectionLease
where
    F: FnMut(&str, bool) -> Result<bool, KucContextMenuEnabledResolverError> + 'static,
{
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"context-enabled-root".to_vec(),
        presentation(),
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        move |context: KucRootEventBatchContext| {
            let commands = context
                .context_menu_events()
                .iter()
                .filter_map(|event| {
                    if let ContextMenuEvent::ItemSelected { command, .. } = event {
                        Some(command.clone())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            if commands.is_empty() {
                Ok(None)
            } else {
                let actions_for_effect = Rc::clone(&host_actions);
                Ok(Some(KucOpaqueHostEffectBatch::from_handler(move || {
                    actions_for_effect.borrow_mut().extend(commands);
                    Ok(())
                })))
            }
        },
    )
    .with_context_menu_enabled_resolver(resolver)
}
