use super::*;

#[path = "full_root_modal_open/finish_drag_case.rs"]
mod finish_drag_case;
use finish_drag_case::finish_drag_case;

#[test]
fn full_root_modal_open_frame_blocks_background_release_and_keeps_dialog_input() {
    for search in [false, true] {
        for drag in [false, true] {
            run_modal_case(search, drag);
        }
    }
}

fn run_modal_case(search: bool, drag: bool) {
    let tab_a = katana_ui_core::egui::text_command_surface::TabStripTabTarget::from_opaque_bytes(
        b"drag-first",
    );
    let tab_b = katana_ui_core::egui::text_command_surface::TabStripTabTarget::from_opaque_bytes(
        b"drag-second",
    );
    let tab_host = Arc::new(Mutex::new(modal_tab_host::HostState::default()));
    if drag {
        tab_host.lock().unwrap().tab_order = vec![tab_a.clone(), tab_b.clone()];
    }
    let mut root = modal_tab_host::root_with_host(
        if drag {
            modal_tab_host::projection_with_draggable_tabs(1, tab_a.clone(), tab_b.clone())
        } else {
            modal_tab_host::projection(1, tab_a.clone(), tab_b.clone())
        },
        Arc::clone(&tab_host),
    );
    let context = egui::Context::default();
    let mut host = Host::default();
    let initial = frame(&context, &mut root, Vec::new(), &mut host).1;
    let label = if drag {
        "ドラッグタブ"
    } else {
        "同じ名前"
    };
    let mut tabs = modal_tab_host::button_bounds_all(&initial, label);
    tabs.sort_by(|left, right| left.min.x.total_cmp(&right.min.x));
    let background_point = tabs[0].center();
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(background_point),
            egui::Event::PointerButton {
                pos: background_point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        &mut host,
    );
    if drag {
        frame(
            &context,
            &mut root,
            vec![egui::Event::PointerMoved(egui::pos2(
                background_point.x + 10.0,
                background_point.y,
            ))],
            &mut host,
        );
        assert!(tab_host.lock().unwrap().active_drag.is_some());
    }
    let projection = if search {
        SelectionDialogProjection::Search(SearchResultProjection {
            modes: vec![mode(1)],
            active_mode: target(1),
        })
    } else {
        SelectionDialogProjection::File(FileSelectionProjection {
            items: vec![FileSelectionItem {
                target: target(7),
                label: "選択対象".into(),
                depth: 0,
                navigable: false,
                selectable: true,
                disabled: false,
            }],
            failure: None,
        })
    };
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(
            1,
            if search {
                "検索結果"
            } else {
                "ファイル選択"
            },
            controls(),
            projection,
        )
        .expect("lease"),
    )
    .expect("attach");
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: background_point,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
        &mut host,
    );
    assert!(tab_host.lock().unwrap().selected.is_none());
    let tab_state = tab_host.lock().unwrap();
    assert!(tab_state.active_drag.is_none());
    assert_eq!(tab_state.operations, if drag { 2 } else { 0 });
    drop(tab_state);
    if search {
        frame(
            &context,
            &mut root,
            vec![egui::Event::Text("modal query".to_owned())],
            &mut host,
        );
        assert!(host.operations.iter().any(|operation| matches!(
            operation,
            SelectionDialogOperation::QueryChanged { mode, value }
                if mode == &target(1) && value.contains("modal query")
        )));
        assert!(host.text_changes.is_empty());
        frame(&context, &mut root, key(egui::Key::Enter), &mut host);
        assert!(host.operations.iter().any(|operation| matches!(
            operation,
            SelectionDialogOperation::SearchRequested { .. }
        )));
        frame(&context, &mut root, key(egui::Key::Escape), &mut host);
    } else {
        frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
        frame(&context, &mut root, key(egui::Key::Enter), &mut host);
        assert_eq!(
            host.operations.last(),
            Some(&SelectionDialogOperation::FileSelected { target: target(7) })
        );
    }
    for _ in 0..2 {
        frame(&context, &mut root, Vec::new(), &mut host);
    }
    let tab_click = vec![
        egui::Event::PointerMoved(background_point),
        egui::Event::PointerButton {
            pos: background_point,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: background_point,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ];
    frame(&context, &mut root, tab_click, &mut host);
    assert_eq!(tab_host.lock().unwrap().selected, Some(tab_a.clone()));
    if drag {
        finish_drag_case(&context, &mut root, &mut host, &tab_host, &tab_a, &tab_b);
    }
}
