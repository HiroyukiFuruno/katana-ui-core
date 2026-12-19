use super::super::super::super::types::TextCommandSurfaceStyle;

use super::super::super::model::{
    FileSelectionItem, FileSelectionProjection, KucDialogTarget, SearchResultMode, SearchResultRow,
    SelectionDialogProjection, SelectionDialogProjectionLease,
};

use super::super::SelectionDialogRetainedState;

use super::{controls, file_lease, mode_with_row, search_lease, show_rejects};

use crate::text_raster::{PlatformTextRasterConfig, PlatformTextRasterResources};

#[test]
fn arrow_up_from_no_selection_selects_last_selectable_file() {
    let first = KucDialogTarget::from_opaque_bytes(b"first");
    let last = KucDialogTarget::from_opaque_bytes(b"last");
    let lease = file_lease(
        controls(),
        vec![
            FileSelectionItem {
                target: first,
                label: "first".into(),
                depth: 0,
                navigable: false,
                selectable: true,
                disabled: false,
            },
            FileSelectionItem {
                target: KucDialogTarget::from_opaque_bytes(b"disabled"),
                label: "disabled".into(),
                depth: 0,
                navigable: false,
                selectable: true,
                disabled: true,
            },
            FileSelectionItem {
                target: last.clone(),
                label: "last".into(),
                depth: 0,
                navigable: false,
                selectable: true,
                disabled: false,
            },
        ],
    );
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(lease, &resources);
    let before = state.lease.projection.clone();
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let mut input = egui::RawInput::default();
    input.events.push(egui::Event::Key {
        key: egui::Key::ArrowUp,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    let (mut output, dialog) = context_with_input(input, &mut state, &style);
    output.textures_delta.clear();
    assert!(dialog.events.is_empty());
    assert_eq!(state.selected.as_ref(), Some(&last));
    assert_eq!(state.lease.projection, before);
}

#[test]
fn ime_composition_defers_search_result_navigation() {
    let result = KucDialogTarget::from_opaque_bytes(b"result");
    let lease = search_lease(
        controls(),
        mode_with_row(SearchResultRow {
            target: result,
            label: "result".into(),
            auxiliary_label: None,
            snippet: None,
            highlights: Vec::new(),
            disabled: false,
        }),
    );
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(lease, &resources);
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let mut input = egui::RawInput::default();
    input.events.extend([
        egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "入力".into(),
            active_range_chars: None,
        }),
        egui::Event::Key {
            key: egui::Key::ArrowDown,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]);

    let (mut output, dialog) = context_with_input(input, &mut state, &style);
    output.textures_delta.clear();

    assert!(dialog.events.is_empty());
    assert!(state.selected.is_none());
}

#[path = "edges/paint_empty_real.rs"]
mod paint_empty_real;
use paint_empty_real::context_with_input;
