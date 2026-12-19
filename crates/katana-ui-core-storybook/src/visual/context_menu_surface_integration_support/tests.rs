use super::*;
use katana_ui_core::render_model::UiRect;

#[test]
fn item_bounds_rejects_unknown_item_id() {
    let record = katana_ui_core::egui::context_menu::EguiContextMenuFrameRecord {
        bounds: UiRect::new(0, 0, 64, 64),
        viewport_bounds: UiRect::new(0, 0, 64, 64),
        highlighted_path: Vec::new(),
        focused: false,
        items: Vec::new(),
    };

    let error = item_bounds(&record, "missing");
    assert_eq!(
        Some(io::ErrorKind::Other),
        error.as_ref().err().map(io::Error::kind)
    );
    assert!(error.is_err_and(|error| {
        error
            .to_string()
            .contains("actual menu item `missing` was absent")
    }));
}

#[test]
fn item_bounds_returns_matching_bounds() -> Result<(), io::Error> {
    let record = katana_ui_core::egui::context_menu::EguiContextMenuFrameRecord {
        bounds: UiRect::new(0, 0, 64, 64),
        viewport_bounds: UiRect::new(0, 0, 64, 64),
        highlighted_path: Vec::new(),
        focused: false,
        items: vec![
            katana_ui_core::egui::context_menu::EguiContextMenuItemFrame {
                id: "target".to_string(),
                bounds: UiRect::new(4, 8, 16, 12),
                disabled: false,
                checked: false,
            },
        ],
    };
    let bounds = item_bounds(&record, "target")?;
    assert_eq!(UiRect::new(4, 8, 16, 12), bounds);
    Ok(())
}

#[test]
fn accesskit_labels_returns_sorted_unique_labels() {
    let mut first = egui::accesskit::Node::new(egui::accesskit::Role::Button);
    first.set_label("一重");
    let mut second = egui::accesskit::Node::new(egui::accesskit::Role::Button);
    second.set_label("二重");
    let update = egui::accesskit::TreeUpdate {
        nodes: vec![
            (egui::accesskit::NodeId(2), second),
            (egui::accesskit::NodeId(1), first),
        ],
        tree: None,
        tree_id: egui::accesskit::TreeId::ROOT,
        focus: egui::accesskit::NodeId(1),
    };
    let mut output = egui::FullOutput::default();
    output.platform_output.accesskit_update = Some(update);

    let labels = accesskit_labels(&output);
    assert_eq!(vec!["一重".to_string(), "二重".to_string()], labels);
}

#[test]
fn accesskit_labels_is_empty_when_update_is_absent() {
    let output = egui::FullOutput::default();
    assert!(accesskit_labels(&output).is_empty());
}

#[test]
fn text_root_id_selects_multiline_text_input_node() -> Result<(), io::Error> {
    let update = egui::accesskit::TreeUpdate {
        nodes: vec![
            (
                egui::accesskit::NodeId(1),
                egui::accesskit::Node::new(egui::accesskit::Role::Button),
            ),
            (
                egui::accesskit::NodeId(2),
                egui::accesskit::Node::new(egui::accesskit::Role::MultilineTextInput),
            ),
        ],
        tree: None,
        tree_id: egui::accesskit::TreeId::ROOT,
        focus: egui::accesskit::NodeId(1),
    };

    let mut output = egui::FullOutput::default();
    output.platform_output.accesskit_update = Some(update);
    assert_eq!(egui::accesskit::NodeId(2), text_root_id(&output)?);
    Ok(())
}
