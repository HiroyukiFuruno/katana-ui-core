#[path = "root_catalog/root_catalog_support.rs"]
mod root_catalog_support;
use root_catalog_support::{
    assert_initial_metrics, assert_metric_scale, metrics_root, open_context_menu,
};

#[test]
fn retained_root_shares_one_catalog_across_all_text_children()
-> Result<(), Box<dyn std::error::Error>> {
    let surface = EguiTextCommandSurface::new(EguiTextSurfaceForTest::surface())
        .with_toolbar(
            CommandChromeToolbar::new().action(CommandChromeAction::new("base", "基準 ⭐️")),
        )
        .with_search_strip(search_strip())
        .with_context_menu(ContextMenuPresentation {
            visible: false,
            items: vec![ContextMenuPresentationItem::action("copy", "コピー")],
        });
    let mut root = EguiTextCommandSurfaceRoot::with_text_raster_config(
        "shared-catalog-root",
        surface,
        crate::text_raster::PlatformTextRasterConfig::default(),
    )?;
    let context = egui::Context::default();
    let _ = render(&context, &mut root)?;

    let root_catalog = root.evidence_catalog();
    assert_eq!(root_catalog.stats().font_database_discoveries, 1);
    let text_catalog = root.adapter.text.catalog();
    let chrome_catalog = root.adapter.chrome.catalog();
    let source_address_catalog = root.adapter.source_address.catalog();
    let menu_catalog = root
        .adapter
        .context_menu
        .as_ref()
        .expect("context-menu child is instantiated by the real frame")
        .catalog();
    assert!(std::sync::Arc::ptr_eq(&text_catalog, &chrome_catalog));
    assert!(std::sync::Arc::ptr_eq(
        &text_catalog,
        &source_address_catalog
    ));
    assert!(std::sync::Arc::ptr_eq(&text_catalog, &menu_catalog));
    assert!(std::sync::Arc::ptr_eq(&text_catalog, &root.adapter.catalog));
    assert!(std::sync::Arc::ptr_eq(
        &text_catalog,
        &root.adapter.text_raster_resources.catalog(),
    ));
    assert_eq!(text_catalog.stats().font_database_discoveries, 1);
    assert_eq!(chrome_catalog.stats().font_database_discoveries, 1);
    assert_eq!(source_address_catalog.stats().font_database_discoveries, 1);
    assert_eq!(menu_catalog.stats().font_database_discoveries, 1);
    assert_eq!(text_catalog.fingerprint(), root_catalog.fingerprint());
    assert_eq!(chrome_catalog.fingerprint(), root_catalog.fingerprint());
    assert_eq!(menu_catalog.fingerprint(), root_catalog.fingerprint());

    Ok(())
}

#[test]
fn actual_root_shares_one_metrics_frame_across_text_slots_and_scales()
-> Result<(), Box<dyn std::error::Error>> {
    let value = "本文 日本語 ⭐️\n二行目";
    let mut root = metrics_root(value)?;
    let context = context_for_test();

    let opened = open_context_menu(&context, &mut root)?;
    let first = assert_initial_metrics(&root, value, &opened);

    let _ = render(&context, &mut root)?;
    assert_metric_scale(&root, 1.0);

    context.set_pixels_per_point(2.0);
    let _ = render(&context, &mut root)?;
    let scaled = root.adapter.metrics.borrow().clone();
    assert_metric_scale(&root, 2.0);
    assert_ne!(scaled, first);

    Ok(())
}
