use super::*;

pub(super) fn fixture() -> (TextSurface, TextSurfaceLayout) {
    let text = "ab\ncd";
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("keyboard-fixture")
            .value(text)
            .ime_enabled(true),
        vec![UiTextSpan::plain(text)],
        TextSurfaceViewport::new(0, 0, 80, 40),
    ));
    let layout = TextSurfaceLayout::from_grapheme_boxes(
        "keyboard-layout",
        UiRect::new(0, 0, 40, 40),
        text,
        vec![
            TextSurfaceGraphemeBox {
                grapheme_index: 0,
                byte_start: 0,
                byte_end: 1,
                bounds: UiRect::new(0, 0, 10, 20),
            },
            TextSurfaceGraphemeBox {
                grapheme_index: 1,
                byte_start: 1,
                byte_end: 2,
                bounds: UiRect::new(10, 0, 10, 20),
            },
            TextSurfaceGraphemeBox {
                grapheme_index: 2,
                byte_start: 2,
                byte_end: 3,
                bounds: UiRect::new(20, 0, 10, 20),
            },
            TextSurfaceGraphemeBox {
                grapheme_index: 3,
                byte_start: 3,
                byte_end: 4,
                bounds: UiRect::new(0, 20, 10, 20),
            },
            TextSurfaceGraphemeBox {
                grapheme_index: 4,
                byte_start: 4,
                byte_end: 5,
                bounds: UiRect::new(10, 20, 10, 20),
            },
        ],
    );
    (surface, layout)
}

pub(super) fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[test]
fn input_events_cover_clipboard_ime_text_history_and_ignored_boundaries() {
    let (mut surface, layout) = fixture();
    let emitted = collected_input_events(&mut surface, &layout);
    assert_ignored_input_events(&mut surface, &layout);
    assert!(
        emitted
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::TextArea(TextAreaEvent::Change(_))))
    );
}

pub(super) fn collected_input_events(
    surface: &mut TextSurface,
    layout: &TextSurfaceLayout,
) -> Vec<TextSurfaceEvent> {
    [
        egui::Event::Copy,
        egui::Event::Cut,
        egui::Event::Paste("x".to_string()),
        egui::Event::Text("x".to_string()),
        egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "かな".to_string(),
            active_range_chars: None,
        }),
        egui::Event::Ime(egui::ImeEvent::Preedit {
            text: String::new(),
            active_range_chars: None,
        }),
        egui::Event::Ime(egui::ImeEvent::Commit("確定".to_string())),
        key(
            egui::Key::A,
            egui::Modifiers {
                command: true,
                ..egui::Modifiers::default()
            },
        ),
        key(
            egui::Key::Z,
            egui::Modifiers {
                command: true,
                ..egui::Modifiers::default()
            },
        ),
        key(
            egui::Key::Z,
            egui::Modifiers {
                command: true,
                shift: true,
                ..egui::Modifiers::default()
            },
        ),
        key(egui::Key::Delete, egui::Modifiers::default()),
        key(egui::Key::Enter, egui::Modifiers::default()),
        key(egui::Key::Tab, egui::Modifiers::default()),
    ]
    .into_iter()
    .flat_map(|event| input_event(surface, layout, event))
    .collect()
}

pub(super) fn assert_ignored_input_events(surface: &mut TextSurface, layout: &TextSurfaceLayout) {
    assert!(input_event(surface, layout, egui::Event::Text("\n".to_string())).is_empty());
    assert!(
        input_event(
            surface,
            layout,
            egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }
        )
        .is_empty()
    );
    assert!(
        input_event(
            surface,
            layout,
            key(egui::Key::Escape, egui::Modifiers::default())
        )
        .is_empty()
    );
}

#[test]
fn left_arrow_collapses_reversed_selection_to_its_start() {
    let (_, layout) = fixture();
    let selection = UiTextSelectionRange::new(3, 1);
    assert_eq!(target_grapheme(&layout, selection, egui::Key::ArrowLeft), 1);
}
