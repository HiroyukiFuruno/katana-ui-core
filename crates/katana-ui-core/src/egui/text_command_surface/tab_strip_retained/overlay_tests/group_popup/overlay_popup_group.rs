use super::*;

#[test]
fn render_overlay_group_popup_submits_rename_when_text_is_entered() {
    let (mut state, rename_path) = rename_popup_state();

    let context = egui::Context::default();
    let mut warm_output = context.run_ui(egui::RawInput::default(), |ui| {
        state
            .show(ui)
            .expect("rename overlay should mount before receiving input");
    });
    warm_output.textures_delta.clear();

    let mut root_output = None;
    let mut platform_output = context.run_ui(
        egui::RawInput {
            events: vec![
                egui::Event::Text("Renamed".to_owned()),
                egui::Event::Key {
                    key: egui::Key::Enter,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            ..egui::RawInput::default()
        },
        |ui| {
            root_output = Some(
                state
                    .show(ui)
                    .expect("rename overlay should render and submit"),
            );
        },
    );
    platform_output.textures_delta.clear();

    assert!(
        root_output
            .expect("root output should be produced")
            .overlay_paint_plan
            .is_none()
    );
    assert!(matches!(state.overlay, TabStripOverlayState::Closed));
    let operations = rename_path.borrow();
    assert!(operations.contains(&TabStripProposalOperationClass::RenameGroup));
}

pub(super) fn rename_popup_state() -> (
    TabStripRetainedState,
    Rc<std::cell::RefCell<Vec<TabStripProposalOperationClass>>>,
) {
    let rename_path = Rc::new(std::cell::RefCell::new(Vec::new()));
    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .group(
            TabStripGroupDescriptor::new(
                TabStripGroupTarget::from_opaque_bytes(b"group-popup"),
                TabStripText::new("group"),
            )
            .capabilities(
                TabStripGroupCapabilities::new()
                    .menu_available(true)
                    .renamable(true),
            )
            .popup(
                TabStripGroupPopupPresentation::new()
                    .rename_placeholder(TabStripText::new("rename group")),
            ),
        );
    let mut state = build_state_from_lease(
        TabStripProjectionLease::new(projection)
            .with_proposal_port(RecordingPort::new(Rc::clone(&rename_path))),
    );
    state.overlay = TabStripOverlayState::GroupPopup {
        path: "root-group-0".to_string(),
        anchor: GROUP_POPUP_ANCHOR,
        submenu_path: Vec::new(),
        rename: Some(Box::new(TabStripRenameDraft::new("before", "rename group"))),
    };
    (state, rename_path)
}

#[test]
fn render_overlay_is_fail_closed_when_group_popup_path_is_missing() {
    let mut state = build_state();
    state.overlay = TabStripOverlayState::GroupPopup {
        path: "missing-path".to_string(),
        anchor: egui::pos2(10.0, 10.0),
        submenu_path: Vec::new(),
        rename: None,
    };

    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .group(
            TabStripGroupDescriptor::new(
                TabStripGroupTarget::from_opaque_bytes(b"group-no-path"),
                TabStripText::new("group"),
            )
            .tab(TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(b"group-tab"),
                TabStripText::new("tab"),
            )),
        );

    let context = egui::Context::default();
    let mut output = None;
    let mut platform_output = context.run_ui(egui::RawInput::default(), |ui| {
        output = state
            .render_overlay(ui, &projection)
            .expect("overlay render should fail-closed when path is missing");
    });
    platform_output.textures_delta.clear();

    assert!(output.is_none());
}

#[test]
fn render_overlay_is_fail_closed_when_group_popup_missing_popup_presentation() {
    let mut state = build_state();
    state.overlay = TabStripOverlayState::GroupPopup {
        path: "root-group-0".to_string(),
        anchor: egui::pos2(10.0, 10.0),
        submenu_path: Vec::new(),
        rename: None,
    };

    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .group(TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(b"group-missing-popup"),
            TabStripText::new("group"),
        ));

    let context = egui::Context::default();
    let mut output = None;
    let mut platform_output = context.run_ui(egui::RawInput::default(), |ui| {
        output = state
            .render_overlay(ui, &projection)
            .expect("overlay render should fail-closed when popup is missing");
    });
    platform_output.textures_delta.clear();

    assert!(output.is_none());
}

pub(super) fn open_missing_port_overlay(state: &mut TabStripRetainedState) {
    state.overlay = TabStripOverlayState::TabMenu {
        path: "root-tab-0".to_owned(),
        anchor: GROUP_POPUP_ANCHOR,
        submenu_path: Vec::new(),
    };
}
