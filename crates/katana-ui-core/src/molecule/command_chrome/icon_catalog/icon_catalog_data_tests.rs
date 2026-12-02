use super::*;

#[test]
#[should_panic(expected = "emphasis icon dispatch is exhaustive")]
fn emphasis_dispatch_rejects_non_emphasis_icon() {
    let _ = CommandChromeIconData::emphasis_entry(CommandChromeIcon::Image);
}

#[test]
#[should_panic(expected = "heading icon dispatch is exhaustive")]
fn heading_dispatch_rejects_non_heading_icon() {
    let _ = CommandChromeIconData::heading_entry(CommandChromeIcon::Image);
}

#[test]
#[should_panic(expected = "block icon dispatch is exhaustive")]
fn block_dispatch_rejects_non_block_icon() {
    let _ = CommandChromeIconData::block_entry(CommandChromeIcon::Image);
}

#[test]
#[should_panic(expected = "content icon dispatch is exhaustive")]
fn content_dispatch_rejects_non_content_icon() {
    let _ = CommandChromeIconData::content_entry(CommandChromeIcon::InlineCode);
}

#[test]
fn catalog_entry_preserves_every_public_icon_role() {
    let cases = [
        (
            CommandChromeIcon::EmphasisStrong,
            "command.icon.emphasis-strong",
        ),
        (
            CommandChromeIcon::EmphasisItalic,
            "command.icon.emphasis-italic",
        ),
        (CommandChromeIcon::Strike, "command.icon.strike"),
        (CommandChromeIcon::InlineCode, "command.icon.inline-code"),
        (CommandChromeIcon::HeadingOne, "command.icon.heading-one"),
        (CommandChromeIcon::HeadingTwo, "command.icon.heading-two"),
        (
            CommandChromeIcon::HeadingThree,
            "command.icon.heading-three",
        ),
        (
            CommandChromeIcon::ListUnordered,
            "command.icon.list-unordered",
        ),
        (CommandChromeIcon::ListOrdered, "command.icon.list-ordered"),
        (CommandChromeIcon::Quote, "command.icon.quote"),
        (CommandChromeIcon::Rule, "command.icon.rule"),
        (CommandChromeIcon::CodeBlock, "command.icon.code-block"),
        (CommandChromeIcon::TaskList, "command.icon.task-list"),
        (CommandChromeIcon::Link, "command.icon.link"),
        (CommandChromeIcon::Table, "command.icon.table"),
        (CommandChromeIcon::Image, "command.icon.image"),
    ];

    for (icon, role) in cases {
        let entry = CommandChromeIconData::entry(icon);

        assert_eq!(entry.role, role);
        assert!(entry.svg_source.starts_with("<svg>"));
        assert!(!entry.path_summary.is_empty());
    }
}
