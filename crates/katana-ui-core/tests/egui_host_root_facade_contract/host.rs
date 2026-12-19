use super::*;

pub(super) fn generic_search_strings() -> SearchControlStrings {
    let text = |value: &str| CommandChromeText::new(value, value, value);
    SearchControlStrings {
        strip: text("Generic search"),
        query: text("Query"),
        replace: text("Replace"),
        match_case: text("Match case"),
        whole_word: text("Whole word"),
        use_regex: text("Regex"),
        previous: text("Previous"),
        next: text("Next"),
        replace_one: text("Replace one"),
        replace_all: text("Replace all"),
        close: text("Close"),
        result_summary: SearchResultSummaryTemplate {
            empty: String::new(),
            zero_results: String::from("0"),
            single_result: String::from("1 / 1"),
            indexed_result: String::from("{active} / {count}"),
            count_results: String::from("{count}"),
        },
    }
}

pub(super) fn complex_host_context_presentation() -> EguiTextCommandSurfacePresentation {
    let mut presentation = host_context_presentation();
    presentation.search = None;
    presentation.toolbar.as_mut().expect("toolbar").actions = (0..12)
        .map(|index| {
            CommandChromeAction::new(format!("toolbar.{index}"), format!("Toolbar {index}"))
        })
        .collect();
    presentation
        .floating
        .as_mut()
        .expect("floating toolbar")
        .toolbar
        .actions = (0..12)
        .map(|index| {
            CommandChromeAction::new(format!("floating.{index}"), format!("Floating {index}"))
        })
        .collect();
    presentation.text.automatic_gutter = Some(TextSurfaceAutomaticGutterPresentation::new());

    let authoring_leafs = (0..14)
        .map(|index| {
            ContextMenuPresentationItem::action(
                format!("context.authoring.leaf-{index}"),
                format!("Markdown leaf {index} ⭐️"),
            )
        })
        .collect::<Vec<_>>();
    let code_kinds = [
        "text",
        "markdown",
        "bash",
        "zsh",
        "mermaid",
        "drawio",
        "plantuml",
        "json",
        "yaml",
        "toml",
        "rust",
        "typescript",
        "javascript",
        "python",
        "html",
        "css",
        "sql",
    ]
    .into_iter()
    .map(|kind| {
        ContextMenuPresentationItem::action(
            format!("context.authoring.code.{kind}"),
            format!("{kind} ⭐️"),
        )
    })
    .collect();
    let mut authoring = ContextMenuPresentationItem {
        id: String::from("context.authoring"),
        label: String::from("Markdown authoring ⭐️"),
        accessibility_label: String::new(),
        icon: None,
        enabled: true,
        checked: false,
        kind: ContextMenuItemKind::Submenu,
        children: authoring_leafs,
    };
    authoring.children.push(ContextMenuPresentationItem {
        id: String::from("context.authoring.code"),
        label: String::from("Code kind ⭐️"),
        accessibility_label: String::new(),
        icon: None,
        enabled: true,
        checked: false,
        kind: ContextMenuItemKind::Submenu,
        children: code_kinds,
    });
    presentation.context_menu = Some(ContextMenuPresentation {
        visible: true,
        items: vec![
            ContextMenuPresentationItem::action("context.save", "保存 ⭐️"),
            ContextMenuPresentationItem::action("context.format", "Format ⭐️"),
            authoring,
            ContextMenuPresentationItem {
                id: String::from("context.ingest"),
                label: String::from("Image ingest ⭐️"),
                accessibility_label: String::new(),
                icon: None,
                enabled: true,
                checked: false,
                kind: ContextMenuItemKind::Submenu,
                children: vec![ContextMenuPresentationItem {
                    id: String::from("context.ingest.image-file"),
                    label: String::from("Image file ⭐️"),
                    accessibility_label: String::new(),
                    icon: None,
                    enabled: false,
                    checked: false,
                    kind: ContextMenuItemKind::Action,
                    children: Vec::new(),
                }],
            },
        ],
    });
    presentation
}

pub(super) fn host_frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame {
    let mut frame = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 720.0),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                frame = Some(root.show(ui).expect("host root show"));
            });
        },
    );
    full_output.textures_delta.clear();
    frame.expect("host root frame")
}
