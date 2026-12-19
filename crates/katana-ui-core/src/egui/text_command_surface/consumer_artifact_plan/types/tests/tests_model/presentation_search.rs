use super::*;

pub(super) fn presentation() -> EguiTextCommandSurfacePresentation {
    let scroll_targets = (1..=80)
        .map(|index| format!("scroll target {index:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("consumer-artifact-plan")
            .value(format!("consumer artifact\n{scroll_targets}")),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, TEST_SURFACE_WIDTH, TEST_SURFACE_HEIGHT),
    ));
    EguiTextCommandSurfacePresentation {
        text_state_id: None,
        text: TextSurfacePresentation::from_props(surface.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    }
}

#[cfg(target_os = "linux")]
pub(in super::super) fn semantic_presentation() -> EguiTextCommandSurfacePresentation {
    let toolbar = CommandChromeToolbarPresentation {
        actions: vec![
            CommandChromeAction::new("kuc.consumer-artifact.other", "Other")
                .accessibility_label("Other"),
            CommandChromeAction::new("kuc.consumer-artifact.activate", "Activate")
                .accessibility_label("Activate"),
        ],
        groups: Vec::new(),
        display_mode: Default::default(),
        density: Default::default(),
        overflow_strategy: Default::default(),
    };
    let mut presentation = presentation();
    presentation.toolbar = Some(toolbar.clone());
    presentation.floating = Some(EguiTextCommandSurfaceFloatingPresentation {
        toolbar,
        visibility: FloatingCommandToolbarVisibility::Visible,
    });
    presentation.search = Some(search_presentation());
    presentation.context_menu = Some(ContextMenuPresentation {
        visible: false,
        items: vec![ContextMenuPresentationItem::action(
            "kuc.consumer-artifact.context-action",
            "Context action",
        )],
    });
    presentation
}

#[cfg(target_os = "linux")]
fn search_text(value: &str) -> CommandChromeText {
    CommandChromeText::new(value, value, value)
}

#[cfg(target_os = "linux")]
fn search_presentation() -> EguiTextCommandSurfaceSearchPresentation {
    EguiTextCommandSurfaceSearchPresentation {
        state_id: UiStateId::new("consumer-artifact-search"),
        label: String::from("検索と置換"),
        query_focus_request: None,
        navigation_focus_scope: Default::default(),
        value: CommandChromeSearchPresentation {
            query: String::from("needle"),
            options: SearchOptions::default(),
            result_count: Some(1),
            active_index: Some(0),
            replace_mode: ReplaceMode::Visible,
            replace_value: String::from("replacement"),
            strings: SearchControlStrings {
                strip: search_text("検索と置換"),
                query: search_text("検索語"),
                replace: search_text("置換"),
                match_case: search_text("大文字小文字"),
                whole_word: search_text("単語"),
                use_regex: search_text("正規表現"),
                previous: search_text("前へ"),
                next: search_text("次へ"),
                replace_one: search_text("置換"),
                replace_all: search_text("すべて置換"),
                close: search_text("閉じる"),
                result_summary: SearchResultSummaryTemplate {
                    empty: String::from("検索待機"),
                    zero_results: String::from("一致なし"),
                    single_result: String::from("1件"),
                    indexed_result: String::from("{active} / {count}"),
                    count_results: String::from("{count}件"),
                },
            },
            capabilities: SearchControlCapabilities {
                regex: CommandChromeCapability::available(),
                replace: CommandChromeCapability::available(),
                navigation: CommandChromeCapability::available(),
                close: CommandChromeCapability::available(),
            },
            icons: SearchControlIcons::default(),
        },
    }
}

pub(in super::super) fn temp_dir(tag: &str) -> std::path::PathBuf {
    let pid = std::process::id();
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should work")
        .as_millis();
    let path = std::env::temp_dir().join(format!("kuc-consumer-plan-{tag}-{pid}-{millis}"));
    std::fs::create_dir_all(&path).expect("temp output dir should create");
    path
}
