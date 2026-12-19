use super::*;

#[test]
fn rendered_input_and_labels_use_kuc_raster_artifacts_with_exact_emoji_variants()
-> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let config = katana_ui_core::text_raster::PlatformTextRasterConfig::default();
    let catalog = Arc::new(katana_ui_core::text_raster::PlatformFontCatalog::new(
        config.catalog_policy(),
    ));
    let metrics = Rc::new(RefCell::new(
        katana_ui_core::text_raster::PlatformTextMetricsFrame::new(),
    ));
    let mut adapter = EguiSourceAddressStripAdapter::with_catalog_and_metrics(
        "source-address-raster-contract",
        catalog,
        config,
        metrics,
    )
    .map_err(|error| error.to_string())?;
    let mut strip = SourceAddressStrip::new(SourceAddressPresentation::new(
        "ソースアドレス",
        "入力",
        "ソースアドレス入力",
    ));
    strip.set_history(vec![
        SourceAddressEntry::new(
            SourceAddressPresentation::new("⭐️", "color emoji", "⭐️"),
            b"opaque-star-emoji",
        ),
        SourceAddressEntry::new(
            SourceAddressPresentation::new("☆", "text star", "☆"),
            b"opaque-star-control",
        ),
    ]);
    strip
        .apply_action(SourceAddressAction::SetDraft("日本語⭐️".to_owned()))
        .ok_or_else(|| "draft update was rejected".to_owned())?;
    strip
        .apply_action(SourceAddressAction::OpenHistory)
        .ok_or_else(|| "history open was rejected".to_owned())?;

    let (_, _) = frame(&context, &mut adapter, &mut strip)?;
    let evidence = adapter
        .raster_evidence()
        .ok_or_else(|| "input must be produced by EguiTextSurfaceAdapter".to_owned())?;
    assert!(evidence.input_has_text_texture());
    assert_eq!(evidence.input_paint_plan_hash().len(), 64);

    let fingerprint = |value: &str| hex::encode(Sha256::digest(value.as_bytes()));
    let emoji = evidence
        .label_rasters()
        .iter()
        .find(|raster| raster.label_fingerprint == fingerprint("⭐️"))
        .ok_or_else(|| "VS16 emoji label raster was not produced".to_owned())?;
    let control = evidence
        .label_rasters()
        .iter()
        .find(|raster| raster.label_fingerprint == fingerprint("☆"))
        .ok_or_else(|| "text-star label raster was not produced".to_owned())?;
    assert!(emoji.chromatic_pixel_count > 0);
    assert_eq!(control.chromatic_pixel_count, 0);
    assert_ne!(emoji.sha256, control.sha256);
    assert!(
        evidence
            .label_rasters()
            .iter()
            .any(|raster| raster.label_fingerprint == fingerprint("履歴を閉じる"))
    );
    Ok(())
}

#[test]
fn source_address_artifact_plan_is_closed_and_preserves_vs16_raster_difference()
-> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-plan-leak")
        .map_err(|error| error.to_string())?;
    let mut source =
        SourceAddressStrip::new(SourceAddressPresentation::new("入力⭐️", "入力", "入力⭐️"));
    source.set_history(vec![
        SourceAddressEntry::new(
            SourceAddressPresentation::new("⭐️", "star", "⭐️"),
            b"opaque-target",
        ),
        SourceAddressEntry::new(
            SourceAddressPresentation::new("☆", "star-control", "☆"),
            b"opaque-target-2",
        ),
    ]);
    source
        .apply_action(SourceAddressAction::SetDraft("日本語⭐️".to_owned()))
        .ok_or_else(|| "draft was rejected".to_owned())?;
    source
        .apply_action(SourceAddressAction::OpenHistory)
        .ok_or_else(|| "history was rejected".to_owned())?;
    let (_, _) = frame(&context, &mut adapter, &mut source)?;
    let plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "artifact plan was not produced".to_owned())?;
    let encoded = serde_json::to_string(plan).map_err(|error| error.to_string())?;
    for forbidden in [
        "日本語⭐️",
        "入力⭐️",
        "opaque-target",
        "opaque-target-2",
        "⭐️",
        "☆",
    ] {
        assert!(
            !encoded.contains(forbidden),
            "raw value leaked: {forbidden}"
        );
    }
    let chromatic_counts: Vec<_> = plan
        .operations
        .iter()
        .filter_map(|operation| match &operation.kind {
            SourceAddressPaintOperationKind::Texture { texture, .. } => {
                Some(chromatic_pixels(&texture.rgba_pixels))
            }
            SourceAddressPaintOperationKind::Input(
                katana_ui_core::egui::text_surface::TextSurfacePaintOperationKind::Texture {
                    texture,
                    ..
                },
            ) => Some(chromatic_pixels(&texture.rgba_pixels)),
            _ => None,
        })
        .collect();
    assert!(chromatic_counts.iter().any(|count| *count > 0));
    assert!(chromatic_counts.contains(&0));
    Ok(())
}

pub(super) fn chromatic_pixels(rgba: &[u8]) -> usize {
    let (pixels, remainder) = rgba.as_chunks::<4>();
    assert!(remainder.is_empty());
    pixels
        .iter()
        .filter(|pixel| pixel[3] > 0 && (pixel[0] != pixel[1] || pixel[1] != pixel[2]))
        .count()
}

pub(super) fn source_key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}
