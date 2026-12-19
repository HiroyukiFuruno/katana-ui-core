use super::*;

pub(super) fn access_bounds(output: &egui::FullOutput, label: &str) -> egui::Rect {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.label() == Some(label))
                    .then(|| node.bounds())
                    .flatten()
                    .map(|rect| {
                        egui::Rect::from_min_max(
                            egui::pos2(rect.x0 as f32, rect.y0 as f32),
                            egui::pos2(rect.x1 as f32, rect.y1 as f32),
                        )
                    })
            })
        })
        .expect(label)
}

pub(super) fn projection_with_on_change_swatch(revision: u64) -> TabStripProjection {
    TabStripProjection::new(
        revision,
        TabStripCorrelation::from_opaque_bytes(b"batch-correlation"),
    )
    .group(
        TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(b"batch-group"),
            TabStripText::new("確定名"),
        )
        .capabilities(
            TabStripGroupCapabilities::new()
                .renamable(true)
                .recolorable(true),
        )
        .swatch(
            TabStripSwatchDescriptor::new(
                TabStripSwatchTarget::from_opaque_bytes(b"batch-swatch"),
                katana_ui_core::molecule::RgbaColor::new(40, 120, 220, 255),
            )
            .accessibility_label(TabStripText::new("青")),
        )
        .popup(
            TabStripGroupPopupPresentation::new()
                .rename_placeholder(TabStripText::new("グループ名"))
                .request_inline_rename(true)
                .rename_policy(TabStripRenamePolicy::OnChange),
        ),
    )
}

#[test]
fn public_full_root_batches_same_raw_input_text_and_swatch_release_without_late_rename() {
    let batches = Arc::new(Mutex::new(Vec::new()));
    let individual_names = Arc::new(Mutex::new(Vec::new()));
    let port = || BatchPriorityPort {
        batches: Arc::clone(&batches),
        individual_names: Arc::clone(&individual_names),
    };
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
                token(1),
                |_| Ok(None),
            )
            .with_tab_strip(
                TabStripProjectionLease::new(projection_with_on_change_swatch(1))
                    .with_proposal_port(port()),
            ),
        )
        .unwrap();
    let context = egui::Context::default();
    frame(&context, &mut root, Vec::new());
    let visible = frame(&context, &mut root, Vec::new());
    let swatch = access_bounds(&visible, "青").center();
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::Text("新しい名前".to_owned()),
            egui::Event::PointerMoved(swatch),
            egui::Event::PointerButton {
                pos: swatch,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: swatch,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());

    assert_eq!(
        batches.lock().unwrap().as_slice(),
        &[vec!["rename", "recolor"]]
    );
    assert!(
        individual_names.lock().unwrap().is_empty(),
        "no delayed rename is delivered"
    );

    root.synchronize_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
            token(2),
            |_| Ok(None),
        )
        .with_tab_strip(
            TabStripProjectionLease::new(projection_with_on_change_swatch(2))
                .with_proposal_port(port()),
        ),
    )
    .unwrap();
    let synchronized = frame(&context, &mut root, Vec::new());
    assert!(
        synchronized
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .any(|(_, node)| node.value() == Some("確定名"))
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::Ime(egui::ImeEvent::Commit("続き".to_owned()))],
    );
    frame(&context, &mut root, Vec::new());
    assert_eq!(individual_names.lock().unwrap().as_slice(), ["確定名続き"]);
}
