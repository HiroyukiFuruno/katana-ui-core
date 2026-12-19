use unicode_segmentation::UnicodeSegmentation;

pub(super) fn clamp_to_char_boundary(value: &str, offset: usize) -> usize {
    if offset >= value.len() {
        return value.len();
    }
    let mut boundary = offset;
    while boundary > 0 && !value.is_char_boundary(boundary) {
        boundary -= 1;
    }
    boundary
}

pub(super) fn previous_grapheme_start(value: &str, caret: usize) -> usize {
    let caret = clamp_to_char_boundary(value, caret);
    grapheme_ranges(value)
        .find(|(_, end)| *end >= caret)
        .map_or(0, |(start, _)| start)
}

pub(super) fn next_grapheme_end(value: &str, caret: usize) -> usize {
    let caret = clamp_to_char_boundary(value, caret);
    grapheme_ranges(value)
        .find(|(_, end)| *end > caret)
        .map_or(value.len(), |(_, end)| end)
}

pub(super) fn delete_previous_grapheme(value: &mut String, caret: usize) -> usize {
    let caret = clamp_to_char_boundary(value, caret);
    if caret == 0 {
        return 0;
    }
    let start = previous_grapheme_start(value, caret);
    value.replace_range(start..caret, "");
    start
}

pub(super) fn count_graphemes(value: &str) -> usize {
    value.graphemes(true).count()
}

fn grapheme_ranges(value: &str) -> impl Iterator<Item = (usize, usize)> + '_ {
    value
        .grapheme_indices(true)
        .map(|(start, text)| (start, start + text.len()))
}
