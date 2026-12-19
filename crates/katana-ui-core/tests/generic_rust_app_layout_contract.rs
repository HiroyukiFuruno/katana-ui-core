use katana_ui_core::component::{ComponentAction, ComponentTree};

use katana_ui_core::facade::{UiCoreFacade, UiGlobalState};

use katana_ui_core::interaction::UiAction;

use katana_ui_core::layout::{
    AlignCenter, AlignNode, Column, Grid, Length, Row, ScrollArea, ScrollAxis, ScrollbarVisibility,
    SplitPane, SplitPaneAxis, SplitPaneResizeMode, SplitPaneResizeSource, Stack,
};

use katana_ui_core::panel::{Panel, PanelRegion};

use katana_ui_core::render_model::{
    UiNode, UiNodeKind, UiScrollAreaAxis, UiScrollbarVisibility, UiSplitPaneAxis,
    UiSplitPaneResizeMode,
};

use katana_ui_core::theme::{ThemeId, ThemeSnapshot};

use katana_ui_core::widget::atoms::{Button, Text};

#[test]
fn generic_app_redraw_keeps_layout_state_ids_from_caller_contract() {
    let initial_scroll = ScrollArea::new()
        .stable_state_id("generic.nav.scroll")
        .axis(ScrollAxis::Both)
        .viewport(120, 60)
        .content_extent(320, 180);
    let scroll_action = UiAction::scroll_by(initial_scroll.state_id().clone(), 40, 30);
    let mut rebuilt_scroll = ScrollArea::new()
        .stable_state_id("generic.nav.scroll")
        .axis(ScrollAxis::Both)
        .viewport(120, 60)
        .content_extent(320, 180);

    let initial_split = SplitPane::new()
        .stable_state_id("generic.workspace.split")
        .ratio_percent(40)
        .min_percent(20)
        .max_percent(80);
    let split_action = UiAction::split_pane_resize_by(
        initial_split.state_id().clone(),
        10,
        SplitPaneResizeSource::Keyboard,
    );
    let mut rebuilt_split = SplitPane::new()
        .stable_state_id("generic.workspace.split")
        .ratio_percent(40)
        .min_percent(20)
        .max_percent(80);

    let scroll_result = rebuilt_scroll.apply_action(&scroll_action);
    let split_result = rebuilt_split.apply_action(&split_action);

    assert!(scroll_result.handled);
    assert!(split_result.handled);
    assert_eq!("generic.nav.scroll", rebuilt_scroll.state_id().as_str());
    assert_eq!("generic.workspace.split", rebuilt_split.state_id().as_str());
    assert_eq!(40, rebuilt_scroll.offset_x());
    assert_eq!(30, rebuilt_scroll.offset_y());
    assert_eq!(50, rebuilt_split.ratio_percent_value());
}

#[test]
fn generic_layout_models_keep_default_value_children_and_center_contracts() {
    let nodes = [
        UiNode::from(Row::default().value("row").child(Text::new("row child"))),
        UiNode::from(
            Column::default()
                .value("column")
                .child(Text::new("column child")),
        ),
        UiNode::from(
            Stack::default()
                .value("stack")
                .child(Text::new("stack child")),
        ),
        UiNode::from(Grid::default().value("grid").child(Text::new("grid child"))),
        UiNode::from(
            AlignCenter::default()
                .value("center")
                .child(Text::new("center child")),
        ),
    ];

    for (node, value) in nodes
        .iter()
        .zip(["row", "column", "stack", "grid", "center"])
    {
        assert_eq!(value, node.props().interaction.value);
        assert_eq!(1, node.children().len());
    }
    assert_eq!(1, Row::new().child(Text::new("child")).children().len());

    let centered = UiNode::from(AlignNode::center().child(Text::new("centered")));
    assert_eq!(UiNodeKind::AlignNode, centered.kind());
    assert_eq!(1, centered.children().len());
}

#[path = "generic_rust_app_layout_contract/app_generic_public.rs"]
mod app_generic_public;
