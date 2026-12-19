use super::*;

#[test]
fn actual_egui_search_strip_uses_shared_text_surface_for_placeholder_ime_and_katana_keys() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut strip = strip(SearchControlCapabilities::all_available());

    let (mut first_frame, first) =
        run_frame_preserving_textures(&context, &mut adapter, &mut strip, Vec::new());
    let first = expect_output(first);
    assert!(first.record.query.placeholder_raster_identity.is_some());
    assert!(first.record.replace.is_some());
    assert_eq!(9, first.record.controls.len());
    assert!(first_frame.textures_delta.set.len() >= 3);
    first_frame.textures_delta.clear();
    let Some(update) = first_frame.platform_output.accesskit_update else {
        panic!("the enabled egui context did not emit an AccessKit tree update");
    };
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::TextInput && node.placeholder() == Some("検索語 ⭐️")
    }));
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::Button && node.label() == Some("次へ")
    }));

    let query_point = center(first.record.query.frame.content_bounds);
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(query_point, true)],
    );
    let (_, focused) = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(query_point, false)],
    );
    assert!(expect_output(focused).record.focused_target.is_some());

    let (_, ignored_key) = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![key_event(egui::Key::A, egui::Modifiers::default())],
    );
    let ignored_key = expect_output(ignored_key);
    assert!(ignored_key.events.is_empty());
    assert!(ignored_key.text_events.is_empty());
    assert!(strip.query_model().is_empty());

    let (_, typed) = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![egui::Event::Text("日本語 ⭐️".to_string())],
    );
    let typed = expect_output(typed);
    assert_eq!(
        1,
        query_changes(&typed.events, "日本語 ⭐️").count(),
        "a text input must issue exactly one typed query event",
    );
    assert!(typed.text_events.iter().any(|event| {
        matches!(
            event,
            katana_ui_core::text_surface::TextSurfaceEvent::TextArea(
                katana_ui_core::atom::TextAreaEvent::Change(value)
            ) if value == "日本語 ⭐️"
        )
    }));
    assert_eq!("日本語 ⭐️", strip.query_model());

    let (_, preedit) = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "かな".to_string(),
            active_range_chars: None,
        })],
    );
    assert!(expect_output(preedit).events.is_empty());
    let (_, committed) = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![egui::Event::Ime(egui::ImeEvent::Commit("⭐️".to_string()))],
    );
    let committed = expect_output(committed);
    assert_eq!(1, committed.events.len());
    assert_eq!("日本語 ⭐️⭐️", strip.query_model());

    assert_navigation(
        run_frame(
            &context,
            &mut adapter,
            &mut strip,
            vec![key_event(egui::Key::Enter, egui::Modifiers::default())],
        )
        .1,
        SearchNavigationDirection::Next,
    );
    assert_navigation(
        run_frame(
            &context,
            &mut adapter,
            &mut strip,
            vec![key_event(
                egui::Key::Enter,
                egui::Modifiers {
                    shift: true,
                    ..egui::Modifiers::default()
                },
            )],
        )
        .1,
        SearchNavigationDirection::Previous,
    );
    assert_navigation(
        run_frame(
            &context,
            &mut adapter,
            &mut strip,
            vec![key_event(egui::Key::ArrowDown, egui::Modifiers::default())],
        )
        .1,
        SearchNavigationDirection::Next,
    );
    assert_navigation(
        run_frame(
            &context,
            &mut adapter,
            &mut strip,
            vec![key_event(egui::Key::ArrowUp, egui::Modifiers::default())],
        )
        .1,
        SearchNavigationDirection::Previous,
    );

    let (_, escape_closed) = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![key_event(egui::Key::Escape, egui::Modifiers::default())],
    );
    assert!(
        expect_output(escape_closed)
            .events
            .contains(&CommandChromeSearchEvent::CloseRequested)
    );

    let controls = first.record.controls;
    let close = controls
        .iter()
        .find(|control| control.control_id.ends_with(":close"))
        .map(|control| center(control.bounds));
    let Some(close) = close else {
        panic!("the search strip did not render a close control");
    };
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(close, true)],
    );
    let (_, closed) = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(close, false)],
    );
    assert!(
        expect_output(closed)
            .events
            .contains(&CommandChromeSearchEvent::CloseRequested)
    );
}
