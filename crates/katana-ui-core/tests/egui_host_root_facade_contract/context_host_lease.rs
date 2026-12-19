use super::*;

pub(super) fn host_context_presentation() -> EguiTextCommandSurfacePresentation {
    let text = TextSurface::new(
        TextSurfaceProps::new(
            katana_ui_core::atom::TextArea::new("host-root-context-text")
                .value("# API / KUC\n\n日本語 ⭐️"),
            Vec::<UiTextSpan>::new(),
            TextSurfaceViewport::new(0, 0, 1280, 720),
        )
        .accessibility_label("KUC text surface")
        .context_target_label("KUC context target"),
    );
    let mut text = TextSurfacePresentation::from_props(text.props());
    text.selection_start = "# API / KUC\n\n".len();
    text.selection_end = text.selection_start + "日本語 ⭐️".len();
    EguiTextCommandSurfacePresentation {
        text_state_id: Some(UiStateId::new("host-root-context-text")),
        text,
        toolbar: Some(CommandChromeToolbarPresentation {
            actions: vec![CommandChromeAction::new(
                "generic-command",
                "Generic command",
            )],
            groups: Vec::new(),
            display_mode: Default::default(),
            density: Default::default(),
            overflow_strategy: Default::default(),
        }),
        floating: Some(EguiTextCommandSurfaceFloatingPresentation {
            toolbar: CommandChromeToolbarPresentation {
                actions: vec![CommandChromeAction::new(
                    "generic-selection",
                    "Generic selection",
                )],
                groups: Vec::new(),
                display_mode: Default::default(),
                density: Default::default(),
                overflow_strategy: Default::default(),
            },
            visibility: FloatingCommandToolbarVisibility::Visible,
        }),
        search: Some(EguiTextCommandSurfaceSearchPresentation {
            state_id: UiStateId::new("generic-search"),
            label: String::from("Generic search"),
            value: CommandChromeSearchPresentation {
                query: String::from("query"),
                options: SearchOptions::default(),
                result_count: Some(0),
                active_index: None,
                replace_mode: ReplaceMode::Hidden,
                replace_value: String::from("replacement"),
                strings: generic_search_strings(),
                capabilities: Default::default(),
                icons: SearchControlIcons::default(),
            },
            navigation_focus_scope: Default::default(),
            query_focus_request: None,
        }),
        context_menu: Some(ContextMenuPresentation {
            visible: true,
            items: vec![
                ContextMenuPresentationItem::action("context.save", "保存 ⭐️"),
                ContextMenuPresentationItem {
                    id: String::from("context.authoring"),
                    label: String::from("Markdown editing ⭐️"),
                    accessibility_label: String::new(),
                    icon: None,
                    enabled: true,
                    checked: false,
                    kind: ContextMenuItemKind::Submenu,
                    children: vec![
                        ContextMenuPresentationItem::action("context.author.bold", "Bold ⭐️"),
                        ContextMenuPresentationItem::action(
                            "context.author.code-block",
                            "Code block ⭐️",
                        )
                        .child(ContextMenuPresentationItem::action(
                            "context.author.code-block.markdown",
                            "Markdown ⭐️",
                        )),
                    ],
                },
                ContextMenuPresentationItem {
                    id: String::from("context.ingest"),
                    label: String::from("Image ingest ⭐️"),
                    accessibility_label: String::new(),
                    icon: None,
                    enabled: true,
                    checked: false,
                    kind: ContextMenuItemKind::Submenu,
                    children: vec![ContextMenuPresentationItem::action(
                        "context.ingest.image-file",
                        "Image file ⭐️",
                    )],
                },
            ],
        }),
    }
}

pub(super) fn host_context_lease(
    revision: u64,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"host-root-context-target".to_vec(),
        host_context_presentation(),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("host context token");
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        |context: KucRootEventBatchContext| {
            if context.context_menu_events().is_empty() {
                Ok(None)
            } else {
                Ok(Some(KucOpaqueHostEffectBatch::from_handler(|| Ok(()))))
            }
        },
    )
}

pub(super) fn complex_host_context_lease(
    revision: u64,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"complex-host-root-context-target".to_vec(),
        complex_host_context_presentation(),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("complex host context token");
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        |context: KucRootEventBatchContext| {
            if context.context_menu_events().is_empty() {
                Ok(None)
            } else {
                Ok(Some(KucOpaqueHostEffectBatch::from_handler(|| Ok(()))))
            }
        },
    )
}
