#![cfg(feature = "egui")]

use katana_ui_core::atom::{TextArea, TextAreaAction, TextAreaSelection};

use katana_ui_core::egui::text_surface::{
    EguiTextSurfaceAdapter, EguiTextSurfaceError, EguiTextSurfaceOutput, TextSurfacePaintStyle,
    TextSurfaceRasterStyle,
};

use katana_ui_core::render_model::UiTextSpan;

use katana_ui_core::text_raster::PlatformTextRasterConfig;

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceAction, TextSurfaceClipboardOperation, TextSurfaceEvent,
    TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

use katana_ui_core::theme::{FontFamily, FontToken};

#[test]
fn clipboard_request_then_replacement_and_editing_keep_controlled_echo()
-> Result<(), Box<dyn std::error::Error>> {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::new(PlatformTextRasterConfig::default());
    let mut surface = surface("日本語⭐️");
    let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));
    let _ = surface.apply_action(TextSurfaceAction::TextArea(TextAreaAction::Select(
        TextAreaSelection { start: 3, end: 9 },
    )));
    let _ = frame(&context, &mut adapter, &mut surface, Vec::new())?;

    let paste_request = frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Paste("☆".to_owned())],
    )?;
    assert_eq!(surface.state().text_area.value, "日本語⭐️");
    assert_eq!(
        (
            surface.state().text_area.selection.start,
            surface.state().text_area.selection.end
        ),
        (3, 9)
    );
    assert_eq!(last_selection_event(&paste_request), None);
    assert!(paste_request.events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::ClipboardRequested {
            operation: TextSurfaceClipboardOperation::Paste,
            selection_start: 3,
            selection_end: 9,
        }
    )));

    let pasted = frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Text("☆".to_owned())],
    )?;
    assert_eq!(surface.state().text_area.value, "日☆⭐️");
    assert_eq!(
        (
            surface.state().text_area.selection.start,
            surface.state().text_area.selection.end
        ),
        (6, 6)
    );
    assert_eq!(last_selection_event(&pasted), Some((6, 6)));
    echo(&mut surface);
    for _ in 0..2 {
        let idle = frame(&context, &mut adapter, &mut surface, Vec::new())?;
        assert_eq!(surface.state().text_area.value, "日☆⭐️");
        assert_eq!(last_selection_event(&idle), None);
        assert_eq!(
            (
                surface.state().text_area.selection.start,
                surface.state().text_area.selection.end
            ),
            (6, 6)
        );
    }

    let backspace = frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Key {
            key: egui::Key::Backspace,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    )?;
    assert_eq!(surface.state().text_area.value, "日⭐️");
    assert_eq!(
        (
            surface.state().text_area.selection.start,
            surface.state().text_area.selection.end
        ),
        (3, 3)
    );
    assert_eq!(last_selection_event(&backspace), Some((3, 3)));
    echo(&mut surface);

    let text = frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![
            egui::Event::Text("本".to_owned()),
            egui::Event::Text("語".to_owned()),
        ],
    )?;
    assert_eq!(surface.state().text_area.value, "日本語⭐️");
    assert_eq!(
        (
            surface.state().text_area.selection.start,
            surface.state().text_area.selection.end
        ),
        (9, 9)
    );
    assert_eq!(last_selection_event(&text), Some((9, 9)));
    echo(&mut surface);
    for _ in 0..2 {
        let idle = frame(&context, &mut adapter, &mut surface, Vec::new())?;
        assert_eq!(surface.state().text_area.value, "日本語⭐️");
        assert_eq!(last_selection_event(&idle), None);
        assert_eq!(
            (
                surface.state().text_area.selection.start,
                surface.state().text_area.selection.end
            ),
            (9, 9)
        );
    }
    Ok(())
}

#[path = "egui_text_edit_selection_issue_contract/selection.rs"]
mod selection;

#[path = "egui_text_edit_selection_issue_contract/selection_echo_input.rs"]
mod selection_echo_input;
use selection_echo_input::{echo, frame, last_selection_event, surface};
