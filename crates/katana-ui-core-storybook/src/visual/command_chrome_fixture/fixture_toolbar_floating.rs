use super::{
    ACTION_RGBA, CODE_DROPDOWN_ITEM_COUNT, CommandChromeAction, CommandChromeCapability,
    CommandChromeDropdown, CommandChromeDropdownItem, CommandChromeDropdownTrigger,
    CommandChromePaintStyle, CommandChromeSearchStrip, CommandChromeText, CommandChromeToolbar,
    CommandChromeToolbarPresentation, DISABLED_ACTION_RGBA, FLOATING_ANCHOR_HEIGHT,
    FLOATING_ANCHOR_WIDTH, FLOATING_ANCHOR_X, FLOATING_ANCHOR_Y, FRAME_HEIGHT, FRAME_WIDTH,
    FloatingCommandToolbar, HOVERED_ACTION_RGBA, Rect, ReplaceMode, SEARCH_ACTIVE_RESULT,
    SEARCH_RESULT_COUNT, SearchControlCapabilities, SearchControlStrings, SearchControlStrip,
    SearchOptions, SearchResultSummaryTemplate, UiNodeId,
};

pub(in super::super) fn toolbar_fixture() -> CommandChromeToolbar {
    let mut dropdown = CommandChromeDropdown::new(CommandChromeDropdownTrigger::SplitSecondary);
    for index in 1..=CODE_DROPDOWN_ITEM_COUNT {
        dropdown = dropdown.item(CommandChromeDropdownItem::new(
            format!("code-{index:02}"),
            format!("候補 {index:02} ⭐️"),
        ));
    }
    CommandChromeToolbar::new()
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

pub(in super::super) fn floating_toolbar_fixture() -> CommandChromeToolbar {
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

pub(in super::super) fn floating_fixture() -> FloatingCommandToolbar {
    FloatingCommandToolbar::new_adapter_measured(
        floating_toolbar_fixture(),
        Rect::new(
            FLOATING_ANCHOR_X,
            FLOATING_ANCHOR_Y,
            FLOATING_ANCHOR_WIDTH,
            FLOATING_ANCHOR_HEIGHT,
        ),
        Rect::new(0, 0, FRAME_WIDTH as u32, FRAME_HEIGHT as u32),
    )
    .initial_visibility(
        katana_ui_core::molecule::command_chrome::FloatingCommandToolbarVisibility::Visible,
    )
    .focus_return_target(UiNodeId::new("storybook-return-target"))
}

pub(in super::super) fn search_fixture(disable_regex: bool) -> CommandChromeSearchStrip {
    let strip = SearchControlStrip::new("検索と置換")
        .stable_state_id("storybook.command-chrome.search")
        .query("日本語 ⭐️")
        .replace_mode(ReplaceMode::Visible)
        .replace_value("置換後 ⭐️")
        .options(SearchOptions::default())
        .result_position(SEARCH_RESULT_COUNT, Some(SEARCH_ACTIVE_RESULT));
    let regex = if disable_regex {
        CommandChromeCapability::unavailable("regex capability unavailable")
    } else {
        CommandChromeCapability::available()
    };
    CommandChromeSearchStrip::new(strip, strings()).capabilities(SearchControlCapabilities {
        regex,
        replace: CommandChromeCapability::available(),
        navigation: CommandChromeCapability::available(),
        close: CommandChromeCapability::available(),
    })
}

pub(in super::super) fn toolbar_presentation() -> CommandChromeToolbarPresentation {
    let toolbar = toolbar_fixture();
    CommandChromeToolbarPresentation {
        actions: toolbar.actions().to_vec(),
        groups: Vec::new(),
        display_mode: toolbar.display_mode_model(),
        density: Default::default(),
        overflow_strategy: Default::default(),
    }
}

pub(in super::super) fn floating_toolbar_presentation() -> CommandChromeToolbarPresentation {
    let toolbar = floating_toolbar_fixture();
    CommandChromeToolbarPresentation {
        actions: toolbar.actions().to_vec(),
        groups: Vec::new(),
        display_mode: toolbar.display_mode_model(),
        density: Default::default(),
        overflow_strategy: Default::default(),
    }
}

pub(in super::super) const fn paint_style() -> CommandChromePaintStyle {
    CommandChromePaintStyle {
        action_rgba: ACTION_RGBA,
        hovered_action_rgba: HOVERED_ACTION_RGBA,
        disabled_action_rgba: DISABLED_ACTION_RGBA,
    }
}

pub(super) fn action(id: &str, label: &str, disabled: bool) -> CommandChromeAction {
    CommandChromeAction::new(id, label)
        .accessibility_label(format!("{label} ⭐️"))
        .disabled(disabled)
}

pub(super) fn strings() -> SearchControlStrings {
    let text = |visible: &str| CommandChromeText::new(visible, visible, format!("{visible} ⭐️"));
    SearchControlStrings {
        strip: text("検索と置換"),
        query: text("検索"),
        replace: text("置換"),
        match_case: text("大文字小文字"),
        whole_word: text("単語全体"),
        use_regex: text("正規表現"),
        previous: text("前へ"),
        next: text("次へ"),
        replace_one: text("置換"),
        replace_all: text("すべて置換"),
        close: text("閉じる"),
        result_summary: SearchResultSummaryTemplate {
            empty: String::new(),
            zero_results: "0".to_string(),
            single_result: "1 / 1".to_string(),
            indexed_result: "{active} / {count}".to_string(),
            count_results: "{count}".to_string(),
        },
    }
}
