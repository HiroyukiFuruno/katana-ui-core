use super::*;

#[test]
fn long_source_address_label_uploads_only_backend_sized_tiles() {
    let context = egui::Context::default();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-texture-limit").expect("adapter");
    let long = "長いソースアドレス ".repeat(40);
    let mut source = SourceAddressStrip::new(SourceAddressPresentation::new(
        long.clone(),
        long.clone(),
        "source address",
    ));
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            max_texture_side: Some(1024),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 120.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            result = Some(adapter.show(ui, &mut source));
        },
    );
    let source_result = result.expect("source address output");
    let uploaded = output
        .textures_delta
        .set
        .values()
        .flat_map(|deltas| deltas.iter().map(|delta| delta.image.resolution()))
        .collect::<Vec<_>>();
    output.textures_delta.clear();
    assert!(source_result.is_ok());
    assert!(!uploaded.is_empty(), "source address emitted no textures");
    assert!(
        uploaded
            .iter()
            .all(|size| size.iter().all(|side| *side <= 1024)),
        "source-address texture upload exceeded backend limit"
    );
}

pub(super) fn accesskit_click(node: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: node,
        data: None,
    })
}

pub(super) fn accesskit_button(
    output: &egui::FullOutput,
    label: &str,
) -> Result<egui::accesskit::NodeId, String> {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(node_id, node)| {
                (node.role() == egui::accesskit::Role::Button && node.label() == Some(label))
                    .then_some(*node_id)
            })
        })
        .ok_or_else(|| format!("AccessKit button `{label}` was not published"))
}

#[test]
fn accesskit_activation_reaches_only_generic_event_classes() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-accesskit-contract")
        .map_err(|error| error.to_string())?;
    let mut strip = strip();

    let (initial, _) = frame(&context, &mut adapter, &mut strip)?;
    let history = accesskit_button(&initial, "履歴を開く")?;
    let (_, receipt) = frame_with_events(
        &context,
        &mut adapter,
        &mut strip,
        vec![accesskit_click(history)],
    )?;

    assert_eq!(
        receipt.event_classes(),
        &[SourceAddressFrameEventClass::HistoryOpened]
    );
    assert!(strip.history_open());
    Ok(())
}

#[test]
fn source_address_error_display_reaches_raster_and_test_only_variants() -> Result<(), String> {
    let config = katana_ui_core::text_raster::PlatformTextRasterConfig::default();
    let catalog = Arc::new(katana_ui_core::text_raster::PlatformFontCatalog::new(
        config.catalog_policy(),
    ));
    let mismatched_config = config.clone().with_emoji_candidate_sha256([
        katana_ui_core::text_raster::PlatformFontSha256::from_bytes([0; 32]),
    ]);
    if mismatched_config.catalog_policy() == *catalog.policy() {
        return Err("test setup did not create a mismatched catalog policy".to_owned());
    }
    let metrics = Rc::new(RefCell::new(
        katana_ui_core::text_raster::PlatformTextMetricsFrame::new(),
    ));
    let catalog_error = EguiSourceAddressStripAdapter::with_catalog_and_metrics(
        "source-address-mismatch-message-contract",
        catalog,
        mismatched_config,
        metrics,
    )
    .err()
    .ok_or_else(|| "mismatched catalog policy should fail".to_owned())?;
    assert_eq!(
        EguiSourceAddressStripError::PaintPlanNotProduced.to_string(),
        "source-address did not produce a paint plan"
    );
    assert_eq!(
        EguiSourceAddressStripError::FrameNotProduced.to_string(),
        "source-address did not produce an input frame"
    );
    match &catalog_error {
        EguiSourceAddressStripError::Raster(error) => {
            let display = format!("{catalog_error}");
            assert!(display.contains("source-address raster failed"));
            let detail = format!("{error}");
            assert!(detail.to_lowercase().contains("catalog"));
        }
        _ => return Err("mismatched catalog policy should fail with raster variant".to_owned()),
    }

    Ok(())
}
