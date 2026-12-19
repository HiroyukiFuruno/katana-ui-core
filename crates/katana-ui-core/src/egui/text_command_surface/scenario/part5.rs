const RICH_AUTHORING_AFFORDANCES: [(CommandChromeIcon, &str, &str); 12] = [
    (
        CommandChromeIcon::EmphasisStrong,
        "Inline emphasis",
        "inline-strong",
    ),
    (
        CommandChromeIcon::EmphasisItalic,
        "Inline slant",
        "inline-italic",
    ),
    (
        CommandChromeIcon::Strike,
        "Inline crossing",
        "inline-strike",
    ),
    (CommandChromeIcon::InlineCode, "Inline code", "inline-code"),
    (
        CommandChromeIcon::HeadingOne,
        "Heading level one",
        "heading-one",
    ),
    (
        CommandChromeIcon::HeadingTwo,
        "Heading level two",
        "heading-two",
    ),
    (
        CommandChromeIcon::HeadingThree,
        "Heading level three",
        "heading-three",
    ),
    (
        CommandChromeIcon::ListUnordered,
        "Unordered list",
        "list-unordered",
    ),
    (
        CommandChromeIcon::ListOrdered,
        "Ordered list",
        "list-ordered",
    ),
    (CommandChromeIcon::Quote, "Block quotation", "blockquote"),
    (CommandChromeIcon::CodeBlock, "Block code", "block-code"),
    (CommandChromeIcon::Image, "Media image", "media-image"),
];

fn search() -> EguiTextCommandSurfaceSearchPresentation {
    let text = |value: &str| CommandChromeText::new(value, value, value);
    EguiTextCommandSurfaceSearchPresentation {
        state_id: UiStateId::new("kuc-scenario-search"),
        label: String::from("Search"),
        query_focus_request: None,
        navigation_focus_scope: Default::default(),
        value: CommandChromeSearchPresentation {
            query: String::from(FIND_FIXTURE_QUERY),
            options: SearchOptions::default(),
            result_count: Some(generic_find_annotations(FIXTURE_TEXT).len()),
            active_index: Some(0),
            replace_mode: ReplaceMode::Disabled,
            replace_value: String::new(),
            strings: SearchControlStrings {
                strip: text("Search"),
                query: text("Query"),
                replace: text("Replace"),
                match_case: text("Match case"),
                whole_word: text("Whole word"),
                use_regex: text("Regex"),
                previous: text("Previous"),
                next: text("Next"),
                replace_one: text("Replace"),
                replace_all: text("Replace all"),
                close: text("Close"),
                result_summary: SearchResultSummaryTemplate {
                    empty: String::new(),
                    zero_results: String::from("0"),
                    single_result: String::from("1 / 1"),
                    indexed_result: String::from("{active} / {count}"),
                    count_results: String::from("{count}"),
                },
            },
            capabilities: SearchControlCapabilities {
                replace: CommandChromeCapability::unavailable("replace unavailable"),
                ..SearchControlCapabilities::default()
            },
            icons: SearchControlIcons::default(),
        },
    }
}

#[path = "part5/presentation_generic.rs"]
mod presentation_generic;
pub(super) use presentation_generic::{consumer_artifact_presentation, presentation};
use presentation_generic::{generic_find_annotations, scenario_style};
