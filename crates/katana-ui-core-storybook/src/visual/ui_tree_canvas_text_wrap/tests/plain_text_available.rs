use super::*;

#[test]
fn alert_plain_text_wraps_body_like_export_surface() {
    let theme = ThemeSnapshot::light();
    let facade = UiCoreFacade::new(theme);
    let renderer = TextRenderer::load(&facade, "body");
    let node = UiNode::new(
        UiNodeKind::Text,
        concat!(
            "Note\n",
            "Highlights information that users should take into account, even when skimming."
        ),
    )
    .text(UiTextProps {
        role: "alert".to_string(),
        wrap: UiTextWrapMode::Wrap,
        ..UiTextProps::default()
    });
    let metrics = UiTreeTextMetrics::for_node(&node);

    let lines = UiTreeTextWrap::plain_lines(
        &renderer,
        &node,
        56,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 1280,
            height: 160,
            scroll_y: 0.0,
        },
        metrics,
    );

    assert_eq!(3, lines.len(), "lines={lines:?}");
    assert_eq!("Note", lines[0]);
    assert_eq!(
        "Highlights information that users should take into account",
        lines[1]
    );
    assert_eq!(", even when skimming.", lines[2]);
}

#[test]
fn plain_wrap_text_subtracts_right_padding_from_available_width() {
    let theme = ThemeSnapshot::light();
    let facade = UiCoreFacade::new(theme);
    let renderer = TextRenderer::load(&facade, "body");
    let text = "This line wraps more aggressively when right padding reserves controls.";
    let no_padding: UiNode = Text::new(text)
        .text_role("body")
        .wrap(UiTextWrapMode::Wrap)
        .into();
    let padded: UiNode = Text::new(text)
        .text_role("body")
        .wrap(UiTextWrapMode::Wrap)
        .common(UiCommonProps::default().padding(UiEdgeInsets {
            right: UiDimension::Px(180),
            ..UiEdgeInsets::default()
        }))
        .into();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 320,
        height: 160,
        scroll_y: 0.0,
    };

    let no_padding_lines = UiTreeTextWrap::plain_lines(
        &renderer,
        &no_padding,
        0,
        area,
        UiTreeTextMetrics::for_node(&no_padding),
    );
    let padded_lines = UiTreeTextWrap::plain_lines(
        &renderer,
        &padded,
        0,
        area,
        UiTreeTextMetrics::for_node(&padded),
    );

    assert!(padded_lines.len() > no_padding_lines.len());
}

#[test]
fn explicit_width_subtracts_left_margin_from_available_width() {
    let theme = ThemeSnapshot::light();
    let facade = UiCoreFacade::new(theme);
    let renderer = TextRenderer::load(&facade, "body");
    let text = "This line wraps when html margin-left consumes row width.";
    let no_margin: UiNode = Text::new(text)
        .text_role("html-left")
        .wrap(UiTextWrapMode::Wrap)
        .common(UiCommonProps::default().width(UiDimension::Px(320)))
        .into();
    let with_margin: UiNode = Text::new(text)
        .text_role("html-left")
        .wrap(UiTextWrapMode::Wrap)
        .common(
            UiCommonProps::default()
                .width(UiDimension::Px(320))
                .margin(UiEdgeInsets {
                    left: UiDimension::Px(180),
                    ..UiEdgeInsets::default()
                }),
        )
        .into();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 640,
        height: 160,
        scroll_y: 0.0,
    };

    let no_margin_lines = UiTreeTextWrap::plain_lines(
        &renderer,
        &no_margin,
        0,
        area,
        UiTreeTextMetrics::for_node(&no_margin),
    );
    let with_margin_lines = UiTreeTextWrap::plain_lines(
        &renderer,
        &with_margin,
        0,
        area,
        UiTreeTextMetrics::for_node(&with_margin),
    );

    assert!(
        with_margin_lines.len() > no_margin_lines.len(),
        "html margin-left must reserve width before wrapping: no_margin={no_margin_lines:?} with_margin={with_margin_lines:?}"
    );
}
