use crate::raster_host::text::RichTextBidiContext;
use std::ops::Range;

#[derive(Clone, Copy)]
enum BidiControl {
    Embedding(char),
    Isolate(char),
}

pub(super) fn bidi_context_for_fragment(
    text: &str,
    levels: &[unicode_bidi::Level],
    fragment_range: &Range<usize>,
) -> Option<RichTextBidiContext> {
    let mut start_stack = Vec::new();
    let paragraph_start = paragraph_start_for_fragment(text, fragment_range.start);
    apply_bidi_controls(
        &mut start_stack,
        &text[paragraph_start..fragment_range.start],
        levels,
        paragraph_start,
    );
    let mut end_stack = start_stack.clone();
    apply_bidi_controls(
        &mut end_stack,
        &text[fragment_range.clone()],
        levels,
        fragment_range.start,
    );
    let mut prefix: String = start_stack
        .iter()
        .map(|control| control.character())
        .collect();
    let mut suffix: String = end_stack
        .iter()
        .rev()
        .map(|control| control.closing_character())
        .collect();
    let resolved_rtl = levels
        .get(fragment_range.start)
        .is_some_and(unicode_bidi::Level::is_rtl);
    if !fragment_has_strong_direction(&text[fragment_range.clone()])
        && (resolved_rtl || !prefix.is_empty() || !suffix.is_empty())
    {
        prefix.push(if resolved_rtl { '\u{2067}' } else { '\u{2066}' });
        suffix.insert(0, '\u{2069}');
    }
    (!prefix.is_empty() || !suffix.is_empty()).then_some(RichTextBidiContext { prefix, suffix })
}

fn paragraph_start_for_fragment(text: &str, fragment_start: usize) -> usize {
    text[..fragment_start]
        .char_indices()
        .filter(|(_, character)| unicode_bidi::bidi_class(*character) == unicode_bidi::BidiClass::B)
        .map(|(offset, character)| offset + character.len_utf8())
        .next_back()
        .unwrap_or(0)
}

pub(super) fn fragment_has_strong_direction(text: &str) -> bool {
    text.chars().any(|character| {
        matches!(
            unicode_bidi::bidi_class(character),
            unicode_bidi::BidiClass::L | unicode_bidi::BidiClass::R | unicode_bidi::BidiClass::AL
        )
    })
}

fn apply_bidi_controls(
    stack: &mut Vec<BidiControl>,
    text: &str,
    levels: &[unicode_bidi::Level],
    byte_offset: usize,
) {
    for (offset, character) in text.char_indices() {
        let byte_index = byte_offset + offset;
        match character {
            '\u{202a}' | '\u{202b}' | '\u{202d}' | '\u{202e}' => {
                stack.push(BidiControl::Embedding(character));
            }
            '\u{2066}' | '\u{2067}' => stack.push(BidiControl::Isolate(character)),
            '\u{2068}' => {
                let next_level = levels.get(byte_index + character.len_utf8());
                let isolate = if next_level.is_some_and(unicode_bidi::Level::is_rtl) {
                    '\u{2067}'
                } else {
                    '\u{2066}'
                };
                stack.push(BidiControl::Isolate(isolate));
            }
            '\u{202c}' => {
                if let Some(index) = stack
                    .iter()
                    .rposition(|control| matches!(control, BidiControl::Embedding(_)))
                    && !stack[index + 1..]
                        .iter()
                        .any(|control| matches!(control, BidiControl::Isolate(_)))
                {
                    stack.remove(index);
                }
            }
            '\u{2069}' => {
                if let Some(index) = stack
                    .iter()
                    .rposition(|control| matches!(control, BidiControl::Isolate(_)))
                {
                    stack.truncate(index);
                }
            }
            _ => {}
        }
    }
}

impl BidiControl {
    const fn character(self) -> char {
        match self {
            Self::Embedding(character) | Self::Isolate(character) => character,
        }
    }

    const fn closing_character(self) -> char {
        match self {
            Self::Embedding(_) => '\u{202c}',
            Self::Isolate(_) => '\u{2069}',
        }
    }
}

#[cfg(test)]
#[path = "ui_tree_canvas_text_lines_bidi_context/tests.rs"]
mod tests;
