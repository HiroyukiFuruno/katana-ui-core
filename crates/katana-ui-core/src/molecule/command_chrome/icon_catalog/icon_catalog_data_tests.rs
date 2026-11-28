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
