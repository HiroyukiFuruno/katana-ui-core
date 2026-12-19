use super::*;

#[test]
fn consumer_default_and_binary_report_the_rendered_public_root()
-> Result<(), Box<dyn std::error::Error>> {
    let app = ConsumerApp::default();
    let tree = app.render();
    assert_eq!(UiNodeKind::Panel, root_kind(&tree));

    let output = Command::new(env!("CARGO_BIN_EXE_kuc-consumer-app")).output()?;
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout)?;
    assert!(stdout.contains("KUC consumer app: root=Panel children=1"));
    Ok(())
}

#[test]
fn consumer_app_public_shell_contains_real_toolbar_controls() {
    let app = ConsumerApp::new();
    let tree = app.render();
    let split = &tree.root().children()[0];
    let content = &split.children()[1];
    let toolbar = &content.children()[1];
    let toolbar_kinds = toolbar
        .children()
        .iter()
        .map(|node| node.kind())
        .collect::<Vec<_>>();

    assert_eq!(UiNodeKind::Toolbar, toolbar.kind());
    assert_eq!(
        vec![
            UiNodeKind::Icon,
            UiNodeKind::Input,
            UiNodeKind::SearchBox,
            UiNodeKind::SelectBox,
            UiNodeKind::ComboBox,
            UiNodeKind::SvgButton,
            UiNodeKind::TextButton,
            UiNodeKind::IconTextButton,
            UiNodeKind::MenuButton,
            UiNodeKind::Button,
            UiNodeKind::Button,
        ],
        toolbar_kinds
    );
    assert_eq!("Search files", toolbar.children()[1].props().placeholder);
    assert_eq!("main", toolbar.children()[2].props().interaction.value);
    assert_eq!(3, toolbar.children()[3].props().interaction.item_count);
    assert_eq!(3, toolbar.children()[4].props().interaction.item_count);
}

#[test]
fn public_selection_controls_emit_ordered_state_action_contract() {
    let mut quick_search = SearchBox::new("Quick search")
        .value("main")
        .submit_on_enter(true);
    let mut workspace = SelectBox::new("Workspace")
        .item(ChoiceItem::new("source", "Source"))
        .item(ChoiceItem::new("tests", "Tests"))
        .item(ChoiceItem::new("docs", "Docs"))
        .selected_index(0)
        .open(true);
    let mut symbol = ComboBox::new("Symbol")
        .item(ChoiceItem::new("main", "main"))
        .item(ChoiceItem::new("render", "render"))
        .item(ChoiceItem::new("tests", "tests"))
        .input_value("ma")
        .free_input(true)
        .open(true);

    let quick_input = quick_search.apply_action(&UiAction::input_value(
        quick_search.state_id().clone(),
        "render",
    ));
    let quick_submit =
        quick_search.apply_action(&UiAction::search_submitted(quick_search.state_id().clone()));
    let workspace_select = workspace.apply_action(&UiAction::select_box_selected(
        workspace.state_id().clone(),
        2,
    ));
    let symbol_input =
        symbol.apply_action(&UiAction::input_value(symbol.state_id().clone(), "ren"));
    let symbol_select =
        symbol.apply_action(&UiAction::select_box_selected(symbol.state_id().clone(), 1));
    let action_names = [
        &quick_input,
        &quick_submit,
        &workspace_select,
        &symbol_input,
        &symbol_select,
    ]
    .into_iter()
    .map(|result| result.callback_log[0].action.as_str())
    .collect::<Vec<_>>();

    assert_eq!(
        vec![
            "input_value",
            "search_submitted",
            "select_box_selected",
            "input_value",
            "select_box_selected",
        ],
        action_names
    );
    assert_eq!("render", quick_submit.after.value);
    assert_eq!("docs", workspace_select.after.value);
    assert_eq!("render", symbol_select.after.value);
    assert!(!workspace_select.after.open);
    assert!(!symbol_select.after.open);
}

#[test]
fn public_grid_contract_bounds_one_hundred_thousand_cell_model()
-> Result<(), Box<dyn std::error::Error>> {
    let grid = GenericGrid::new("Data", 1_000, 100)
        .row_tracks(GridTrackSizeProvider::fixed(24))
        .column_tracks(GridTrackSizeProvider::fixed(96))
        .viewport(GridViewport::new(480, 240).scroll(288, 2_400))
        .overscan(2, 1)
        .frozen(1, 1)
        .active_cell(GridCoordinate::new(100, 3));
    let coordinates = grid.visible_coordinates();
    let content = coordinates
        .iter()
        .copied()
        .map(|coordinate| {
            GridCellContent::new(
                coordinate,
                format!("r{}c{}", coordinate.row, coordinate.column),
            )
        })
        .collect::<Vec<_>>();
    let rendered = katana_ui_core::render_model::UiNode::from(grid.with_visible_cells(content)?);

    assert_eq!(UiNodeKind::Grid, rendered.kind());
    assert_eq!(1_000, rendered.props().grid.row_count);
    assert_eq!(100, rendered.props().grid.column_count);
    assert_eq!(288, rendered.props().grid.viewport.scroll_x);
    assert_eq!(2_400, rendered.props().grid.viewport.scroll_y);
    assert!(coordinates.len() < 150);
    assert_eq!(coordinates.len(), rendered.props().grid.cells.len());
    assert!(rendered.props().grid.validate().is_ok());
    Ok(())
}
