use crate::egui::text_command_surface::{
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceSearchPresentation,
};
use crate::molecule::command_chrome::{
    CommandChromeCapability, CommandChromeSearchPresentation, CommandChromeText,
    SearchControlCapabilities, SearchControlIcons, SearchControlStrings,
    SearchResultSummaryTemplate,
};
use crate::molecule::structured::{ReplaceMode, SearchOptions};
use crate::render_model::UiStateId;
use crate::text_surface::{TextSurfaceAccessibilityLabels, TextSurfacePresentation};
pub(super) struct LifecyclePresentation;
impl LifecyclePresentation {
    pub(super) fn root() -> EguiTextCommandSurfacePresentation {
        EguiTextCommandSurfacePresentation {
            text_state_id: Some(UiStateId::new("root-lifecycle-text")),
            text: TextSurfacePresentation {
                value: String::from("body"),
                selection_start: 0,
                selection_end: 0,
                spans: Vec::new(),
                annotations: Vec::new(),
                automatic_gutter: None,
                accessibility_label: String::from("本文"),
                accessibility_actions: TextSurfaceAccessibilityLabels::new(),
                context_target_label: None,
                disabled_reason: None,
                readonly: false,
                disabled: false,
                ime_enabled: true,
                input_policy: crate::text_surface::TextSurfaceInputPolicyPresentation::default(),
                scroll_request: None,
                focus_request: None,
            },
            toolbar: None,
            floating: None,
            search: Some(Self::search_presentation()),
            context_menu: None,
        }
    }
    fn label(value: &str) -> CommandChromeText {
        CommandChromeText::new(value, value, value)
    }
    fn search_presentation() -> EguiTextCommandSurfaceSearchPresentation {
        EguiTextCommandSurfaceSearchPresentation {
            state_id: UiStateId::new("root-lifecycle-search"),
            label: String::from("検索と置換"),
            query_focus_request: None,
            navigation_focus_scope: Default::default(),
            value: CommandChromeSearchPresentation {
                query: String::from("needle"),
                options: SearchOptions::default(),
                result_count: Some(1),
                active_index: Some(0),
                replace_mode: ReplaceMode::Visible,
                replace_value: String::from("replacement"),
                strings: Self::search_strings(),
                capabilities: SearchControlCapabilities {
                    regex: CommandChromeCapability::available(),
                    replace: CommandChromeCapability::available(),
                    navigation: CommandChromeCapability::available(),
                    close: CommandChromeCapability::available(),
                },
                icons: SearchControlIcons::default(),
            },
        }
    }
    fn search_strings() -> SearchControlStrings {
        SearchControlStrings {
            strip: Self::label("検索と置換"),
            query: Self::label("検索語"),
            replace: Self::label("置換"),
            match_case: Self::label("大文字小文字"),
            whole_word: Self::label("単語"),
            use_regex: Self::label("正規表現"),
            previous: Self::label("前へ"),
            next: Self::label("次へ"),
            replace_one: Self::label("置換"),
            replace_all: Self::label("すべて置換"),
            close: Self::label("閉じる"),
            result_summary: SearchResultSummaryTemplate {
                empty: String::from("検索待機"),
                zero_results: String::from("一致なし"),
                single_result: String::from("1件"),
                indexed_result: String::from("{active} / {count}"),
                count_results: String::from("{count}件"),
            },
        }
    }
}
