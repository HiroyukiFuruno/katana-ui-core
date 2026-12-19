use super::{CHECKBOX_SIZE, CheckboxMark, checkbox_mark, checkbox_mark_color, draw_box, draw_mark};
use crate::raster_host::canvas::Canvas;
use crate::raster_host::palette::VisualPalette;
use crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette;
use katana_ui_core::atom::Checkbox;
use katana_ui_core::facade::UiCoreFacade;
use katana_ui_core::render_model::{UiDimension, UiNode};

const BACKGROUND: u32 = 0x010203;
const SELECTION: u32 = 0x264f78;
const BORDER: u32 = 0x30363d;

#[test]
fn checkbox_mark_uses_katana_task_state_value() {
    assert_eq!(None, checkbox_mark(&checkbox("[ ]", false)));
    assert_eq!(
        Some(CheckboxMark::Done),
        checkbox_mark(&checkbox("[x]", true))
    );
    assert_eq!(
        Some(CheckboxMark::Progress),
        checkbox_mark(&checkbox("[/]", true))
    );
    assert_eq!(
        Some(CheckboxMark::Blocked),
        checkbox_mark(&checkbox("[-]", true))
    );
}

#[test]
fn checkbox_without_task_value_keeps_generic_checked_mark() {
    assert_eq!(Some(CheckboxMark::Done), checkbox_mark(&checkbox("", true)));
}

#[test]
fn checked_task_checkbox_uses_selection_fill_and_light_mark() {
    let mut canvas = Canvas::new(24, 24, BACKGROUND);
    draw_box(&mut canvas, 2, 2, CHECKBOX_SIZE, true, palette());
    draw_mark(
        &mut canvas,
        2,
        2,
        CHECKBOX_SIZE,
        CheckboxMark::Done,
        checkbox_mark_color(),
    );

    assert!(count_color(&canvas, SELECTION) > 180);
    assert!(count_color(&canvas, checkbox_mark_color()) > 0);
}

#[test]
fn task_progress_and_blocked_marks_have_visible_distinct_strokes() {
    let mut progress = Canvas::new(24, 24, BACKGROUND);
    let mut blocked = Canvas::new(24, 24, BACKGROUND);

    draw_mark(
        &mut progress,
        2,
        2,
        CHECKBOX_SIZE,
        CheckboxMark::Progress,
        checkbox_mark_color(),
    );
    draw_mark(
        &mut blocked,
        2,
        2,
        CHECKBOX_SIZE,
        CheckboxMark::Blocked,
        checkbox_mark_color(),
    );

    assert!(count_color(&progress, checkbox_mark_color()) > 0);
    assert!(count_color(&blocked, checkbox_mark_color()) > 0);
    assert_ne!(progress.pixels(), blocked.pixels());
}

#[test]
fn empty_task_checkbox_keeps_empty_box() {
    let mut canvas = Canvas::new(24, 24, BACKGROUND);
    draw_box(&mut canvas, 2, 2, CHECKBOX_SIZE, false, palette());

    assert_eq!(0, count_color(&canvas, SELECTION));
    assert!(count_color(&canvas, BORDER) > 0);
    assert!(count_color(&canvas, BACKGROUND) >= CHECKBOX_SIZE);
}

#[test]
fn explicit_checkbox_height_keeps_katana_icon_box_size() {
    let mut canvas = Canvas::new(40, 40, BACKGROUND);
    let node =
        UiNode::from(Checkbox::new("").checked(true).value("[x]")).height(UiDimension::px(32));
    let mut y = 0;

    super::UiTreeCheckboxRenderer::draw(
        &mut canvas,
        &crate::raster_host::text::TextRenderer::load(&UiCoreFacade::default(), "body"),
        &node,
        2,
        &mut y,
        palette(),
    );

    assert_eq!(32, y);
    assert!(count_color(&canvas, SELECTION) <= CHECKBOX_SIZE * CHECKBOX_SIZE);
    assert!(count_color(&canvas, 0xffffff) > 15);
}

fn checkbox(value: &str, checked: bool) -> UiNode {
    UiNode::from(Checkbox::new("").checked(checked).value(value))
}

fn count_color(canvas: &Canvas, color: u32) -> usize {
    canvas
        .pixels()
        .iter()
        .filter(|pixel| **pixel == color)
        .count()
}

fn palette() -> UiTreeCanvasPalette {
    UiTreeCanvasPalette {
        visual: VisualPalette {
            background: BACKGROUND,
            surface: BACKGROUND,
            panel: BACKGROUND,
            code_background: BACKGROUND,
            border: BORDER,
            hover_border: ACCENT_RGB,
            text: TEXT_RGB,
            muted: MUTED_RGB,
            accent: ACCENT_RGB,
            accent_foreground: WHITE_RGB,
            selection: SELECTION,
        },
        background: BACKGROUND,
        preview_background: BACKGROUND,
        selection: SELECTION,
        text: TEXT_RGB,
        link: LINK_RGB,
        code_background: BACKGROUND,
        inline_code_background: BACKGROUND,
        text_highlight_background: BACKGROUND,
        text_highlight_alpha: u8::MAX,
        table_background: BACKGROUND,
        table_header_background: BACKGROUND,
        table_even_row_background: BACKGROUND,
        alert_background: BACKGROUND,
        alert_note_accent: NOTE_RGB,
        alert_tip_accent: TIP_RGB,
        alert_important_accent: IMPORTANT_RGB,
        alert_warning_accent: WARNING_RGB,
        alert_caution_accent: CAUTION_RGB,
        quote_background: BACKGROUND,
        footnote_background: BACKGROUND,
        document_rule_border: BORDER,
        danger_accent: DANGER_RGB,
        muted_border: BORDER,
        pending_background: BACKGROUND,
        hover_background: BACKGROUND,
    }
}

const ACCENT_RGB: u32 = 0x569cd6;
const TEXT_RGB: u32 = 0xd4d4d4;
const MUTED_RGB: u32 = 0x8e8e8e;
const WHITE_RGB: u32 = 0xffffff;
const LINK_RGB: u32 = 0x4da3ff;
const NOTE_RGB: u32 = 0x0969da;
const TIP_RGB: u32 = 0x1a7f37;
const IMPORTANT_RGB: u32 = 0x8250df;
const WARNING_RGB: u32 = 0xbf8700;
const CAUTION_RGB: u32 = 0xd1242f;
const DANGER_RGB: u32 = 0xe05252;
