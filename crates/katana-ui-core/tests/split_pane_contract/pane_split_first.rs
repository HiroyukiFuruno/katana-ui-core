use super::*;

#[test]
fn split_pane_render_props_expose_axis_ratio_bounds_and_handle() {
    let tree = UiTree::new(
        SplitPane::new()
            .axis(SplitPaneAxis::Vertical)
            .ratio_percent(42)
            .min_percent(20)
            .max_percent(80)
            .reset_percent(50)
            .handle_width_px(10)
            .resize_mode(SplitPaneResizeMode::PointerAndKeyboard)
            .gap(Length::px(8.0))
            .align(Alignment::Center)
            .overflow(OverflowBehavior::Scroll)
            .child(Text::new("Top"))
            .child(Text::new("Bottom")),
    );
    let props = tree.root().props();

    assert_eq!(UiNodeKind::SplitPane, tree.root().kind());
    assert_eq!(UiSplitPaneAxis::Vertical, props.split_pane.axis);
    assert_eq!(42, props.split_pane.ratio_percent);
    assert_eq!(20, props.split_pane.min_percent);
    assert_eq!(80, props.split_pane.max_percent);
    assert_eq!(50, props.split_pane.reset_percent);
    assert_eq!(10, props.split_pane.handle_width_px);
    assert_eq!(
        UiSplitPaneResizeMode::PointerAndKeyboard,
        props.split_pane.resize_mode
    );
    assert_eq!(2, tree.root().children().len());
    assert_eq!(UiDisplay::Flex, props.common.display);
    assert_eq!(UiLayoutAxis::Vertical, props.common.layout_axis);
    assert_eq!(UiDimension::Px(8), props.common.gap);
    assert_eq!(UiAlignItems::Center, props.common.align_items);
    assert_eq!(UiJustifyContent::Center, props.common.justify_content);
    assert_eq!(UiOverflow::Scroll, props.common.overflow);
}

#[test]
fn split_pane_second_slot_materializes_a_stable_empty_first_slot() {
    let tree = UiTree::new(SplitPane::new().second(Text::new("Second")));

    assert_eq!(2, tree.root().children().len());
    assert_eq!(UiNodeKind::Spacer, tree.root().children()[0].kind());
    assert_eq!("Second", tree.root().children()[1].props().label);
}

#[test]
fn split_pane_default_and_value_accessors_round_trip() {
    let split = SplitPane::default()
        .stable_state_id("stable-split")
        .axis(SplitPaneAxis::Vertical)
        .ratio_percent(44)
        .min_percent(12)
        .max_percent(88)
        .handle_width_px(9)
        .reset_percent(50)
        .resize_mode(SplitPaneResizeMode::KeyboardOnly)
        .overflow(OverflowBehavior::Hidden)
        .child(Text::new("First"));

    assert_eq!("stable-split", split.state_id().as_str());
    assert_eq!(SplitPaneAxis::Vertical, split.axis_value());
    assert_eq!(44, split.ratio_percent_value());
    assert_eq!(12, split.min_percent_value());
    assert_eq!(88, split.max_percent_value());
    assert_eq!(9, split.handle_width_px_value());
    assert_eq!(50, split.reset_percent_value());
    assert_eq!(SplitPaneResizeMode::KeyboardOnly, split.resize_mode_value());
    assert_eq!(OverflowBehavior::Hidden, split.overflow_value());
    assert_eq!(1, split.children().len());
}

#[test]
fn split_pane_rejects_extra_primary_panes_in_render_contract() {
    let tree = UiTree::new(
        SplitPane::new()
            .child(Text::new("One"))
            .child(Text::new("Two"))
            .child(Text::new("Three")),
    );

    assert_eq!(2, tree.root().children().len());
    assert_eq!(
        "ignored_extra_children=1",
        tree.root().props().interaction.dismiss_reason
    );
}

#[test]
fn split_pane_first_second_slots_are_the_only_primary_panes() {
    let tree = UiTree::new(
        SplitPane::new()
            .first(Text::new("Editor"))
            .second(Text::new("Preview"))
            .child(Text::new("Ignored")),
    );

    let child_labels: Vec<&str> = tree
        .root()
        .children()
        .iter()
        .map(|it| it.props().label.as_str())
        .collect();
    assert_eq!(["Editor", "Preview"], child_labels.as_slice());
    assert_eq!(
        "ignored_extra_children=1",
        tree.root().props().interaction.dismiss_reason
    );
}

#[test]
fn split_pane_second_slot_inserts_stable_empty_first_pane() {
    let tree = UiTree::new(SplitPane::new().second(Text::new("Preview")));

    assert_eq!(2, tree.root().children().len());
    assert_eq!(UiNodeKind::Spacer, tree.root().children()[0].kind());
    assert_eq!("Preview", tree.root().children()[1].props().label);
}

#[test]
fn split_pane_keyboard_resize_uses_axis_step_and_reset_ratio() {
    let mut split = SplitPane::new()
        .axis(SplitPaneAxis::Vertical)
        .ratio_percent(40)
        .reset_percent(55);
    let target = split.state_id().clone();

    let resized = split.apply_split_action(SplitPaneAction::ResizeBy {
        delta_percent: 6,
        source: SplitPaneResizeSource::Keyboard,
    });
    let reset = split.apply_split_action(SplitPaneAction::ResetRatio);

    assert_eq!(
        vec![SplitPaneEvent::RatioChanged {
            target: target.clone(),
            ratio_percent: 46,
            clamped: false,
            source: SplitPaneResizeSource::Keyboard,
        }],
        resized
    );
    assert_eq!(
        vec![SplitPaneEvent::RatioChanged {
            target,
            ratio_percent: 55,
            clamped: false,
            source: SplitPaneResizeSource::Pointer,
        }],
        reset
    );
    assert_eq!(SplitPaneAxis::Vertical, split.axis_value());
    assert_eq!(55, split.ratio_percent_value());
}
