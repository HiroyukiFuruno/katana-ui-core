use super::*;

pub fn toolbar_fixture() -> CommandChromeToolbar {
    let mut dropdown = CommandChromeDropdown::new(CommandChromeDropdownTrigger::SplitSecondary);
    for index in 1..=CODE_DROPDOWN_ITEM_COUNT {
        dropdown = dropdown.item(CommandChromeDropdownItem::new(
            format!("code-{index:02}"),
            format!("候補 {index:02} ⭐️"),
        ));
    }
    CommandChromeToolbar::new()
        .command_family(CommandChromeFamilyId::new("fixture-primary"))
        .action(action("inline-bold", "太字", false))
        .action(action("inline-italic", "斜体", false))
        .action(action("inline-strike", "取り消し", false))
        .action(action("inline-code", "コード", false))
        .action(action("heading-1", "見出し 1", false))
        .action(action("heading-2", "見出し 2", false))
        .action(action("heading-3", "見出し 3", false))
        .action(action("list-bullet", "箇条書き", false))
        .action(action("list-numbered", "番号付き", false))
        .action(action("quote", "引用", false))
        .action(
            action("code-block", "コード候補", false)
                .split(katana_ui_core::molecule::toolbar::SplitAction::new(
                    katana_ui_core::molecule::toolbar::SplitActionPart::new(),
                    katana_ui_core::molecule::toolbar::SplitActionPart::new(),
                ))
                .dropdown(dropdown),
        )
        .action(action("image-like", "画像を追加", false))
        .action(action("disabled", "利用不可", true))
}

pub fn floating_toolbar_fixture() -> CommandChromeToolbar {
    let dropdown = CommandChromeDropdown::new(CommandChromeDropdownTrigger::SplitSecondary)
        .item(CommandChromeDropdownItem::new(
            "floating-markdown",
            "選択コード ⭐️",
        ))
        .item(CommandChromeDropdownItem::new(
            "floating-plain",
            "floating Plain",
        ));
    CommandChromeToolbar::new()
        .command_family(CommandChromeFamilyId::new("fixture-floating"))
        .action(
            action("floating-code", "選択コード", false)
                .tooltip("選択コード ⭐️")
                .split(katana_ui_core::molecule::toolbar::SplitAction::new(
                    katana_ui_core::molecule::toolbar::SplitActionPart::new(),
                    katana_ui_core::molecule::toolbar::SplitActionPart::new(),
                ))
                .dropdown(dropdown),
        )
        .action(action("floating-bold", "選択ツール", false).tooltip("選択ツール ⭐️"))
        .action(action("floating-link", "リンク", false).tooltip("リンクを挿入"))
}

pub fn toolbar_presentation() -> CommandChromeToolbarPresentation {
    CommandChromeToolbarPresentation {
        actions: vec![action("inline-bold", "同期太字", false)],
        groups: Vec::new(),
        display_mode: Default::default(),
        density: Default::default(),
        overflow_strategy: Default::default(),
    }
}

pub fn floating_toolbar_presentation() -> CommandChromeToolbarPresentation {
    let toolbar = floating_toolbar_fixture();
    CommandChromeToolbarPresentation {
        actions: toolbar.actions().to_vec(),
        groups: Vec::new(),
        display_mode: toolbar.display_mode_model(),
        density: Default::default(),
        overflow_strategy: Default::default(),
    }
}

pub fn search_presentation_state_id() -> UiStateId {
    UiStateId::new("storybook.command-chrome.search")
}

pub fn raster_style() -> CommandChromeRasterStyle {
    let [red, green, blue, alpha] = TEXT_RGBA;
    CommandChromeRasterStyle {
        font: FontToken {
            name: "storybook-command-chrome".to_string(),
            family: FontFamily::Proportional,
            size: FONT_SIZE_PX,
            weight: FONT_WEIGHT_NORMAL,
        },
        text_color_rgba: TEXT_RGBA,
        icon_color: katana_ui_core::molecule::RgbaColor::new(red, green, blue, alpha),
        line_height_px: TEXT_LINE_HEIGHT_PX,
        icon_size_px: ICON_SIZE_PX,
    }
}

pub const fn paint_style() -> CommandChromePaintStyle {
    CommandChromePaintStyle {
        action_rgba: ACTION_RGBA,
        hovered_action_rgba: HOVERED_ACTION_RGBA,
        disabled_action_rgba: DISABLED_ACTION_RGBA,
    }
}

pub fn raster_style_text() -> TextSurfaceRasterStyle {
    TextSurfaceRasterStyle::new(
        FontToken {
            name: "storybook-text-surface".to_string(),
            family: FontFamily::Monospace,
            size: SURFACE_FONT_SIZE,
            weight: SURFACE_FONT_WEIGHT,
        },
        TEXT_COLOR,
        SURFACE_LINE_HEIGHT_PX,
    )
}

pub fn paint_style_text() -> TextSurfacePaintStyle {
    TextSurfacePaintStyle {
        background_rgba: BACKGROUND_COLOR,
        gutter_background_rgba: GUTTER_COLOR,
        gutter_paints: vec![
            TextSurfaceGutterPaint::new("active", TEXT_COLOR).background(ACTIVE_GUTTER_BACKGROUND),
            TextSurfaceGutterPaint::new("marked", TEXT_COLOR).background(MARKED_GUTTER_BACKGROUND),
        ],
        selection_rgba: SELECTION_COLOR,
        preedit_rgba: PREEDIT_COLOR,
        caret_rgba: CARET_COLOR,
        annotation_paints: vec![TextSurfaceAnnotationPaint::new(
            "storybook-annotation",
            ANNOTATION_COLOR,
        )],
    }
}

pub fn text_raster() -> TextSurfaceRasterStyle {
    raster_style_text()
}

pub fn text_paint() -> TextSurfacePaintStyle {
    paint_style_text()
}

pub(super) fn action(id: &str, label: &str, disabled: bool) -> CommandChromeAction {
    CommandChromeAction::new(id, label)
        .accessibility_label(format!("{label} ⭐️"))
        .disabled(disabled)
}
