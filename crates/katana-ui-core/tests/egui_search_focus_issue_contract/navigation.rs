use super::*;

pub(super) fn strings() -> SearchControlStrings {
    let text = |value: &str| CommandChromeText::new(value, value, value);
    SearchControlStrings {
        strip: text("Search"),
        query: text("Find"),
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
            empty: "0".into(),
            zero_results: "0".into(),
            single_result: "1".into(),
            indexed_result: "{active}/{count}".into(),
            count_results: "{count}".into(),
        },
    }
}

pub(super) fn lease_with_navigation_scope(
    revision: u64,
    owner: Rc<RefCell<SearchOwner>>,
    result_count: Option<usize>,
    active_index: Option<usize>,
    navigation_focus_scope: katana_ui_core::egui::text_command_surface::SearchNavigationFocusScope,
    replace_mode: ReplaceMode,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("Body").value("日x本x\n⭐️ / ☆\n"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 1280, 720),
    ));
    let model = owner.borrow();
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: Some(UiStateId::new("search-body")),
        text: TextSurfacePresentation::from_props(text.props()),
        toolbar: None,
        floating: None,
        context_menu: None,
        search: Some(EguiTextCommandSurfaceSearchPresentation {
            state_id: UiStateId::new("search-fixture"),
            label: "Search".into(),
            value: CommandChromeSearchPresentation {
                query: model.query.clone(),
                options: SearchOptions {
                    use_regex: true,
                    ..Default::default()
                },
                result_count,
                active_index,
                replace_mode,
                replace_value: "replacement".to_owned(),
                strings: strings(),
                capabilities: Default::default(),
                icons: SearchControlIcons::default(),
            },
            navigation_focus_scope,
            query_focus_request: None,
        }),
    };
    drop(model);
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"search-focus-root",
        presentation,
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        move |context: KucRootEventBatchContext| {
            let mut owner = owner.borrow_mut();
            for event in context.search_events() {
                if let CommandChromeSearchEvent::Strip { event } = event {
                    match event {
                        SearchControlStripEvent::SearchQueryChanged(query) => {
                            owner.query = query.clone()
                        }
                        SearchControlStripEvent::SearchNavigationRequested { direction } => {
                            if let Some(count) = result_count.filter(|count| *count > 0) {
                                owner.active = match direction {
                                    SearchNavigationDirection::Previous => {
                                        (owner.active + count - 1) % count
                                    }
                                    SearchNavigationDirection::Next => (owner.active + 1) % count,
                                };
                            }
                            owner.navigations += 1;
                        }
                        SearchControlStripEvent::ReplaceValueChanged(_) => {
                            owner.replace_changes += 1;
                        }
                        _ => {}
                    }
                }
            }
            owner.document_changes += context
                .text_events()
                .iter()
                .filter(|event| {
                    matches!(
                        event,
                        TextSurfaceEvent::TextArea(katana_ui_core::atom::TextAreaEvent::Change(_))
                    )
                })
                .count();
            Ok(None)
        },
    )
}

#[test]
fn full_root_body_focus_does_not_route_search_navigation() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let owner = Rc::new(RefCell::new(SearchOwner::default()));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, Rc::clone(&owner)))
        .expect("root");
    frame(&context, &mut root, Vec::new());
    let body_click = vec![
        egui::Event::PointerMoved(egui::pos2(120.0, 300.0)),
        egui::Event::PointerButton {
            pos: egui::pos2(120.0, 300.0),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: egui::pos2(120.0, 300.0),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ];
    frame(&context, &mut root, body_click);
    frame(&context, &mut root, key(egui::Key::ArrowUp, false));
    frame(&context, &mut root, key(egui::Key::Enter, false));
    assert_eq!(owner.borrow().navigations, 0);
}
