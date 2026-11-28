use super::SpanWrapState;

impl SpanWrapState {
    pub(super) fn push_separator(
        &mut self,
        separator: &str,
        source_adjacent_to_carriage_return: bool,
        whitespace_before_separator: &str,
    ) {
        let separator_prefix = if !source_adjacent_to_carriage_return
            && self.current_separator_is_explicit
            && self.current_separator_before.ends_with('\r')
            && separator == "\n"
        {
            /* WHY: CR と LF の間にある空白は既存の段落区切り正規化に従ってコピーへ含めない。 */
            ""
        } else {
            whitespace_before_separator
        };
        let source_separator = if self.current_line.is_empty()
            && self.current_separator_is_automatic_wrap
            && self.current_separator_before != "\n"
        {
            format!(
                "{}{separator_prefix}{separator}",
                self.current_separator_before
            )
        } else {
            format!("{separator_prefix}{separator}")
        };
        self.start_new_line_with_source_adjacency(
            source_separator.as_str(),
            true,
            source_adjacent_to_carriage_return,
        );
    }
}
