use super::*;

#[test]
fn derived_identity_and_root_error_conversions_are_stable() {
    let surface = EguiTextCommandSurface::new(EguiTextSurfaceForTest::surface());
    let root = EguiTextCommandSurfaceRoot::new(surface).expect("derived root identity");
    assert!(root.identity.starts_with("kuc.text-command-root/"));

    let errors = [
        EguiTextCommandSurfaceRootError::from(
            EguiTextCommandSurfaceError::DuplicateCommandFamilyMount {
                family: CommandChromeFamilyId::new("duplicate"),
            },
        ),
        EguiTextCommandSurfaceRootError::from(EguiTextCommandSurfaceArtifactError::MissingToolbar),
        EguiTextCommandSurfaceRootError::from(ArtifactCompositeError::ZeroCanvas),
        EguiTextCommandSurfaceRootError::Serialization("invalid payload".into()),
    ];
    let messages = errors.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert!(messages[0].starts_with("text-command root surface failed:"));
    assert!(messages[1].starts_with("text-command root artifact failed:"));
    assert!(messages[2].starts_with("text-command root composition failed:"));
    assert_eq!(
        messages[3],
        "text-command root serialization failed: invalid payload"
    );
}

#[test]
fn every_root_artifact_error_has_a_stable_child_specific_message() {
    let cases = [
        (
            EguiTextCommandSurfaceArtifactError::MissingSelectionDialog,
            "selection-dialog child requires a paint plan",
        ),
        (
            EguiTextCommandSurfaceArtifactError::MissingToolbar,
            "toolbar child requires a toolbar plan",
        ),
        (
            EguiTextCommandSurfaceArtifactError::MissingSearch,
            "search child requires a search plan",
        ),
        (
            EguiTextCommandSurfaceArtifactError::MissingSourceAddress,
            "source-address child requires a source-address plan",
        ),
        (
            EguiTextCommandSurfaceArtifactError::MissingTabStrip,
            "tab-strip child requires a tab-strip plan",
        ),
        (
            EguiTextCommandSurfaceArtifactError::MissingTabStripOverlay,
            "tab-strip overlay requires an overlay plan",
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(error.to_string(), expected);
    }
}

impl EguiTextSurfaceForTest {
    pub(super) fn surface() -> crate::text_surface::TextSurface {
        let mut props = TextSurfaceProps::new(
            TextArea::new("collision-text").value("本文 ⭐️"),
            Vec::new(),
            TextSurfaceViewport::new(0, 0, 640, 360),
        );
        props.accessibility_label = "collision text".to_owned();
        TextSurface::new(props)
    }
}

pub(super) fn search_strip() -> CommandChromeSearchStrip {
    let text = |label: &str| CommandChromeText::new(label, label, label);
    CommandChromeSearchStrip::new(
        SearchControlStrip::new("検索")
            .query("検索語")
            .replace_mode(crate::molecule::structured::ReplaceMode::Visible)
            .replace_value("置換語")
            .result_position(2, Some(0)),
        SearchControlStrings {
            strip: text("検索"),
            query: text("検索語"),
            replace: text("置換"),
            match_case: text("大文字小文字"),
            whole_word: text("単語"),
            use_regex: text("正規表現"),
            previous: text("前へ"),
            next: text("次へ"),
            replace_one: text("置換"),
            replace_all: text("すべて置換"),
            close: text("閉じる"),
            result_summary: SearchResultSummaryTemplate {
                empty: "検索結果なし".into(),
                zero_results: "0".into(),
                single_result: "1".into(),
                indexed_result: "{active} / {count}".into(),
                count_results: "{count}".into(),
            },
        },
    )
}

#[test]
fn retained_root_shares_one_catalog_across_all_text_children() {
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
    )
    .expect("shared catalog root");
    let context = egui::Context::default();
    let _ = render(&context, &mut root);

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
}
