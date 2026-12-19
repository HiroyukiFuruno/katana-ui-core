use super::*;
use unicode_bidi::BidiInfo;

#[test]
fn bidi_context_preserves_open_embeddings_and_isolates() {
    for (opening, expected_prefix, closing) in [
        ('\u{202a}', '\u{202a}', '\u{202c}'),
        ('\u{202b}', '\u{202b}', '\u{202c}'),
        ('\u{202d}', '\u{202d}', '\u{202c}'),
        ('\u{202e}', '\u{202e}', '\u{202c}'),
        ('\u{2066}', '\u{2066}', '\u{2069}'),
        ('\u{2067}', '\u{2067}', '\u{2069}'),
        ('\u{2068}', '\u{2066}', '\u{2069}'),
    ] {
        let text = format!("{opening}CODE{closing}");
        let bidi = BidiInfo::new(&text, None);
        let start = opening.len_utf8();
        let context = bidi_context_for_fragment(&text, &bidi.levels, &(start..start + 4))
            .expect("open bidi control must shape the fragment");

        assert_eq!(expected_prefix.to_string(), context.prefix);
        assert_eq!(closing.to_string(), context.suffix);
    }
}

#[test]
fn fsi_resolves_to_rtl_isolate_and_pdi_does_not_leak_to_following_fragment() {
    let text = "\u{2068}אבג\u{2069}CODE";
    let bidi = BidiInfo::new(text, None);
    let hebrew_start = '\u{2068}'.len_utf8();
    let hebrew_end = hebrew_start + "אבג".len();
    let code_start = hebrew_end + '\u{2069}'.len_utf8();

    let hebrew_context = bidi_context_for_fragment(text, &bidi.levels, &(hebrew_start..hebrew_end))
        .expect("FSI must retain the resolved RTL isolate while rendering its fragment");
    assert_eq!("\u{2067}", hebrew_context.prefix);
    assert_eq!("\u{2069}", hebrew_context.suffix);
    assert!(
        bidi_context_for_fragment(text, &bidi.levels, &(code_start..text.len())).is_none(),
        "PDI must close the isolate before the next fragment",
    );
}

#[test]
fn neutral_fragment_in_an_implicit_rtl_run_gets_a_synthetic_rtl_isolate() {
    let text = "אבג [] דהו";
    let bidi = BidiInfo::new(text, None);
    let start = "אבג ".len();
    let fragment_range = start..start + "[]".len();

    assert!(bidi.levels[fragment_range.start].is_rtl());
    let context = bidi_context_for_fragment(text, &bidi.levels, &fragment_range)
        .expect("an implicit RTL fragment must retain its resolved direction");
    assert_eq!("\u{2067}", context.prefix);
    assert_eq!("\u{2069}", context.suffix);
}

#[test]
fn explicit_embedding_preserves_resolved_level_for_neutral_fragment() {
    let text = "\u{202b}abc(def\u{202c}";
    let bidi = BidiInfo::new(text, None);
    let start = "\u{202b}abc".len();
    let fragment_range = start..start + "(".len();

    assert!(!bidi.levels[fragment_range.start].is_rtl());
    let context = bidi_context_for_fragment(text, &bidi.levels, &fragment_range)
        .expect("explicit embedding must preserve the resolved neutral level");
    assert_eq!("\u{202b}\u{2066}", context.prefix);
    assert_eq!("\u{2069}\u{202c}", context.suffix);
}

#[test]
fn pdf_does_not_pop_an_embedding_across_an_isolate() {
    let text = "\u{202e}\u{2066}text\u{202c}\u{2069}CODE\u{202c}";
    let bidi = BidiInfo::new(text, None);
    let text_start = "\u{202e}\u{2066}".len();
    let code_start = "\u{202e}\u{2066}text\u{202c}\u{2069}".len();

    let text_context = bidi_context_for_fragment(text, &bidi.levels, &(text_start..text_start + 4))
        .expect("the isolate must preserve its outer override");
    assert_eq!("\u{202e}\u{2066}", text_context.prefix);
    assert_eq!("\u{2069}\u{202c}", text_context.suffix);

    let code_context = bidi_context_for_fragment(text, &bidi.levels, &(code_start..code_start + 4))
        .expect("the outer override must survive the closed isolate");
    assert_eq!("\u{202e}", code_context.prefix);
    assert_eq!("\u{202c}", code_context.suffix);
}

#[test]
fn paragraph_boundary_resets_unmatched_embedding_context() {
    for separator in ['\u{2029}', '\r'] {
        let text = format!("\u{202e}abc{separator}[]");
        let bidi = BidiInfo::new(&text, None);
        let fragment_start = text.len() - "[]".len();

        assert_eq!(2, bidi.paragraphs.len());
        assert!(
            bidi_context_for_fragment(&text, &bidi.levels, &(fragment_start..text.len())).is_none(),
            "an unmatched embedding must not cross the {separator:?} paragraph boundary",
        );
    }
}
