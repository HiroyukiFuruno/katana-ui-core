use super::*;

#[cfg(feature = "native-ime-evidence")]
#[test]
fn live_unicode_observer_tracks_ime_commit_and_text_input_without_changing_state() {
    use katana_ui_core::atom::{TextArea, TextAreaEvent};
    use katana_ui_core::text_surface::{
        TextSurfaceEvent, TextSurfaceFocusRequest, TextSurfaceFocusRequestToken,
    };
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("live-ime-body").value("").ime_enabled(true),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 1280, 720),
    ));
    let mut text = TextSurfacePresentation::from_props(surface.props());
    text.focus_request = Some(TextSurfaceFocusRequest::new(
        TextSurfaceFocusRequestToken::new("live-ime-focus"),
        true,
    ));
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"live-ime-input",
        EguiTextCommandSurfacePresentation {
            text_state_id: Some(UiStateId::new("live-ime-document")),
            text,
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain(token)
        .expect("root");
    let context = egui::Context::default();
    let mut host = live_unicode_support::LiveForwarder::default();
    for _ in 0..3 {
        host_frame(&context, &mut root, vec![])
            .forward_events_once(&mut host)
            .expect("warm forward");
    }
    host.text_events.clear();
    let preedit = host_frame(
        &context,
        &mut root,
        vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "にほんご".into(),
            active_range_chars: None,
        })],
    );
    assert!(
        preedit.observe_unicode((0, "日本語".len())).is_err(),
        "preedit is not committed document text"
    );
    preedit
        .forward_events_once(&mut host)
        .expect("preedit forward");
    let committed = host_frame(
        &context,
        &mut root,
        vec![egui::Event::Ime(egui::ImeEvent::Commit("日本語".into()))],
    );
    committed
        .forward_events_once(&mut host)
        .expect("commit forward");
    let suffix = " ⭐️ / ☆ / 👩‍💻";
    let frame = host_frame(&context, &mut root, vec![egui::Event::Text(suffix.into())]);
    let final_text = format!("日本語{suffix}");
    let saved = frame
        .ui_selection_after_input()
        .snapshot()
        .expect("focused final snapshot")
        .clone();
    let star = final_text.find("⭐️").expect("star");
    let control = final_text.find('☆').expect("control");
    let primary = frame
        .observe_unicode((star, star + "⭐️".len()))
        .expect("actual color observation");
    let contrast = frame
        .observe_unicode((control, control + "☆".len()))
        .expect("actual control observation");
    let zwj = final_text.find("👩‍💻").expect("ZWJ");
    assert!(frame.observe_unicode((zwj, zwj + "👩‍💻".len())).is_ok());
    assert!(frame.observe_unicode((zwj, zwj + '👩'.len_utf8())).is_err());
    assert_eq!(primary.final_text(), final_text);
    assert_eq!(primary.scalars(), [0x2b50, 0xfe0f]);
    assert_eq!(contrast.scalars(), [0x2606]);
    assert!(primary.measurement().width > 0);
    assert!(primary.caret().bounds.height > 0);
    assert!(primary.accesskit().is_some());
    assert_eq!(
        root.ui_selection_before_input().snapshot(),
        Some(&saved),
        "observing must not move selection"
    );
    let receipt = frame
        .forward_events_once(&mut host)
        .expect("real dispatch receipt");
    assert!(frame.forward_events_once(&mut host).is_err());
    let (native, crop, hashes) = primary
        .native_observations(&contrast, &receipt, (0, "日本語".len()))
        .expect("interop");
    assert_eq!(native.committed_text, "日本語");
    assert_eq!(native.final_text, final_text);
    assert_eq!(hashes.root_id, primary.root_id());
    assert_ne!(crop.pixels, crop.control_pixels);
    let values = host
        .text_events
        .iter()
        .filter_map(|event| match event {
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(value)) => Some(value.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(values.contains(&"日本語"));
    assert_eq!(values.last(), Some(&final_text.as_str()));
    let selections = host
        .text_events
        .iter()
        .filter_map(|event| match event {
            TextSurfaceEvent::SelectionChanged {
                selection_start,
                selection_end,
            } => Some((*selection_start, *selection_end)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(
        selections.contains(&(9, 9)),
        "IME commit publishes the final caret"
    );
    assert_eq!(selections.last(), Some(&(36, 36)));
    let mut echo = TextSurfacePresentation::from_props(surface.props());
    echo.value = values.last().expect("host text").to_string();
    (echo.selection_start, echo.selection_end) = *selections.last().expect("host selection");
    root.synchronize(
        EguiTextCommandSurfaceHostProjectionEncoder::token(
            2,
            b"live-ime-input",
            EguiTextCommandSurfacePresentation {
                text_state_id: Some(UiStateId::new("live-ime-document")),
                text: echo,
                toolbar: None,
                floating: None,
                search: None,
                context_menu: None,
            },
            TextCommandSurfaceStyle::standard().expect("style"),
        )
        .expect("controlled echo token"),
    )
    .expect("controlled echo");
    let idle = host_frame(&context, &mut root, vec![]);
    assert_eq!(idle.ui_selection_after_input().snapshot(), Some(&saved));
    assert_eq!(
        idle.observe_unicode((star, star + "⭐️".len()))
            .expect("idle observation")
            .final_text(),
        final_text
    );
}
