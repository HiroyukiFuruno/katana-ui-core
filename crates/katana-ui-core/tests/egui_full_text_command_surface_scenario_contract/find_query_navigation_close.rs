use super::*;

#[test]
fn find_query_navigation_close_and_disabled_replace_use_only_kuc_opaque_targets() {
    use katana_ui_core::molecule::command_chrome::CommandChromeSearchEvent;
    use katana_ui_core::molecule::structured::{
        SearchControlStripEvent, SearchNavigationDirection,
    };

    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue(FullTextCommandSurfaceScenarioId::Find)
        .expect("find scenario issues");
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(scenario.into_lease().expect("find lease"))
        .expect("find root retains");
    let context = egui::Context::default();

    let initial = render_frame(&context, &mut root, egui::RawInput::default());
    let query_request = initial
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "kuc-scenario-search:query",
            KucInteractionActionClass::TextInput,
        ))
        .expect("query input has a generic AccessKit-backed opaque target");
    let mut focus_input = egui::RawInput::default();
    initial
        .interaction_locator()
        .queue_request(query_request, &mut focus_input)
        .expect("query focus request queues once");
    let focused = render_frame(&context, &mut root, focus_input);
    assert_eq!(dispatch_events(&focused).search.len(), 0);

    let committed = render_frame(
        &context,
        &mut root,
        egui::RawInput {
            events: vec![egui::Event::Ime(egui::ImeEvent::Commit(String::from(
                "追加入力 ⭐️",
            )))],
            ..egui::RawInput::default()
        },
    );
    let committed_events = dispatch_events(&committed).search;
    assert!(committed_events.iter().any(|event| matches!(
        event,
        CommandChromeSearchEvent::Strip {
            event: SearchControlStripEvent::SearchQueryChanged(value)
        } if value.contains("日本語") && value.contains("追加入力 ⭐️")
    )));
    assert!(matches!(
        committed
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "kuc-scenario-search:replace-one",
                KucInteractionActionClass::SearchControl,
            )),
        Err(katana_ui_core::egui::text_command_surface::KucInteractionLocatorError::Disabled)
    ));
    assert!(matches!(
        committed
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "kuc-scenario-search:replace-all",
                KucInteractionActionClass::SearchControl,
            )),
        Err(katana_ui_core::egui::text_command_surface::KucInteractionLocatorError::Disabled)
    ));

    let next_request = committed
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "kuc-scenario-search:next",
            KucInteractionActionClass::SearchControl,
        ))
        .expect("next control has an opaque target");
    let mut next_input = egui::RawInput::default();
    committed
        .interaction_locator()
        .queue_request(next_request, &mut next_input)
        .expect("next request queues once");
    let next = render_frame(&context, &mut root, next_input);
    assert!(dispatch_events(&next).search.iter().any(|event| matches!(
        event,
        CommandChromeSearchEvent::Strip {
            event: SearchControlStripEvent::SearchNavigationRequested {
                direction: SearchNavigationDirection::Next
            }
        }
    )));

    let previous_request = next
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "kuc-scenario-search:previous",
            KucInteractionActionClass::SearchControl,
        ))
        .expect("previous control has an opaque target");
    let mut previous_input = egui::RawInput::default();
    next.interaction_locator()
        .queue_request(previous_request, &mut previous_input)
        .expect("previous request queues once");
    let previous = render_frame(&context, &mut root, previous_input);
    assert!(
        dispatch_events(&previous)
            .search
            .iter()
            .any(|event| matches!(
                event,
                CommandChromeSearchEvent::Strip {
                    event: SearchControlStripEvent::SearchNavigationRequested {
                        direction: SearchNavigationDirection::Previous
                    }
                }
            ))
    );

    let close_request = previous
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "kuc-scenario-search:close",
            KucInteractionActionClass::SearchControl,
        ))
        .expect("close control has an opaque target");
    let mut close_input = egui::RawInput::default();
    previous
        .interaction_locator()
        .queue_request(close_request, &mut close_input)
        .expect("close request queues once");
    let closed = render_frame(&context, &mut root, close_input);
    assert_eq!(
        dispatch_events(&closed).search,
        [CommandChromeSearchEvent::CloseRequested]
    );
    let after_close = render_frame(&context, &mut root, egui::RawInput::default());
    assert!(matches!(
        after_close
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "kuc-scenario-search:close",
                KucInteractionActionClass::SearchControl,
            )),
        Err(katana_ui_core::egui::text_command_surface::KucInteractionLocatorError::Missing)
    ));
}
