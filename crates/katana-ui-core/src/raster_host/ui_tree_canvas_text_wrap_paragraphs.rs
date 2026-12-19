use super::super::wrap_state::WrappedTextLine;

use super::is_paragraph_separator;

use super::{ALERT_BODY_MAX_CHARS, ALERT_TITLE_MAX_CHARS};

use katana_ui_core::render_model::UiTextSpan;

fn push_separator_line(lines: &mut Vec<WrappedTextLine<Vec<UiTextSpan>>>, separator: &str) {
    if separator == "\n"
        && let Some(last) = lines.last_mut()
        && last.content.is_empty()
        && last.separator_is_explicit
        && last.separator_before == "\r"
    {
        last.separator_before.push('\n');
        return;
    }
    lines.push(WrappedTextLine {
        content: Vec::new(),
        separator_before: separator.to_owned(),
        separator_is_explicit: true,
    });
}

fn push_no_wrap_part(
    lines: &mut [WrappedTextLine<Vec<UiTextSpan>>],
    span: &UiTextSpan,
    part: &str,
) {
    if part.is_empty() {
        return;
    }
    let mut segment = span.clone();
    segment.text = part.to_string();
    assert!(!lines.is_empty(), "text wrapping always has a line");
    let last_index = lines.len() - 1;
    lines[last_index].content.push(segment);
}

fn missing_trailing_source_whitespace<'a>(
    source_line: &'a str,
    wrapped_lines: &[WrappedTextLine<String>],
) -> &'a str {
    let trimmed = source_line.trim_end_matches(char::is_whitespace);
    let source_trailing_whitespace = &source_line[trimmed.len()..];
    let retained_trailing_whitespace = wrapped_lines
        .iter()
        .rev()
        .flat_map(|line| line.content.chars().rev())
        .take_while(|character| character.is_whitespace())
        .collect::<String>();
    let retained_trailing_whitespace = retained_trailing_whitespace
        .chars()
        .rev()
        .collect::<String>();

    for (offset, _) in source_trailing_whitespace.char_indices() {
        let candidate = &source_trailing_whitespace[offset..];
        if retained_trailing_whitespace.ends_with(candidate) {
            return &source_trailing_whitespace[..offset];
        }
    }
    source_trailing_whitespace
}

#[path = "ui_tree_canvas_text_wrap_paragraphs/lines_metadata_plain.rs"]
mod lines_metadata_plain;
#[cfg(test)]
pub(super) use lines_metadata_plain::fixed_char_chunks;
#[cfg(test)]
pub(super) use lines_metadata_plain::{alert_plain_lines, span_no_wrap_lines};
pub(super) use lines_metadata_plain::{
    alert_plain_lines_with_metadata, paragraph_lines, plain_lines_with_separator_metadata,
    span_no_wrap_lines_with_metadata,
};
