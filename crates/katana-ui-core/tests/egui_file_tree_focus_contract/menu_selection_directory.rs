use super::*;

#[test]
fn discarded_context_menu_input_replays_directory_selection_on_final_pass() -> Result<(), String> {
    for (discard, retained_row, retained_item) in [
        (false, true, true),
        (true, true, true),
        (true, false, true),
        (true, true, false),
    ] {
        assert_directory_selection_across_discard(discard, retained_row, retained_item, None)?;
    }
    Ok(())
}

pub(super) fn assert_directory_selection_across_discard(
    discard: bool,
    retained_row: bool,
    retained_item: bool,
    replacement_kind: Option<katana_ui_core::render_model::UiContextMenuItemKind>,
) -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiFileTreeAdapter::new("file-tree-discard-selection")
        .map_err(|error| error.to_string())?;
    let options = EguiFileTreeOptions::new(vec![FileTreeItem::new(
        "target",
        "opaque-directory/target.md",
    )])
    .context_menu_items(vec![
        ContextMenuPresentationItem::action("open", "Open"),
        ContextMenuPresentationItem::action("delete", "Delete"),
    ]);

    let point = tree_row_point(&context, &mut adapter, &options)?;
    secondary_gesture(&context, &mut adapter, &options, point, false)?;
    let _ = frame(
        &context,
        &mut adapter,
        &options,
        vec![pressed_key(egui::Key::ArrowDown)],
        false,
        false,
    )?;

    let mut final_options = options.clone();
    if !retained_row {
        final_options.items.clear();
    }
    if !retained_item {
        final_options.context_menu_items.pop();
    }
    if let Some(kind) = replacement_kind {
        final_options.context_menu_items[1].kind = kind;
    }
    let enter = vec![pressed_key(egui::Key::Enter)];
    let final_pass = if discard {
        let (discarded_pass, final_pass) =
            discarded_frame(&context, &mut adapter, &options, &final_options, enter)?;
        assert_eq!(
            discarded_pass.events,
            selection_with_item("opaque-directory", "delete")
        );
        final_pass
    } else {
        frame(&context, &mut adapter, &options, enter, false, false)?.0
    };
    let expected = if retained_row && retained_item && replacement_kind.is_none() {
        selection_with_item("opaque-directory", "delete")
    } else {
        Vec::new()
    };
    assert_eq!(final_pass.events, expected);
    let (following, _, _) = frame(&context, &mut adapter, &options, Vec::new(), false, false)?;
    assert!(following.events.is_empty());
    Ok(())
}

#[test]
fn disabled_parent_defers_an_existing_menu_selection_until_reenabled() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiFileTreeAdapter::new("file-tree-disabled-open-menu")
        .map_err(|error| error.to_string())?;
    let options = two_row_options();

    let point = tree_row_point(&context, &mut adapter, &options)?;
    secondary_gesture(&context, &mut adapter, &options, point, false)?;
    let disabled = disabled_frame(
        &context,
        &mut adapter,
        &options,
        vec![pressed_key(egui::Key::Enter)],
    )?;
    assert!(
        disabled.events.is_empty(),
        "a disabled parent must not dispatch menu actions"
    );
    assert_menu_enter_dispatches_once(&context, &mut adapter, &options, "one")
}

pub(super) fn two_row_options() -> EguiFileTreeOptions {
    EguiFileTreeOptions::new(vec![
        FileTreeItem::new("one", "one.md"),
        FileTreeItem::new("two", "two.md"),
    ])
    .context_menu_items(vec![ContextMenuPresentationItem::action(
        "inspect", "Inspect",
    )])
}

pub(super) fn tree_row_point(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
) -> Result<egui::Pos2, String> {
    let (_, _, tree_origin) = frame(context, adapter, options, Vec::new(), false, false)?;
    Ok(tree_origin + TREE_ROW_HIT_OFFSET)
}

pub(super) fn assert_menu_enter_dispatches_once(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    row_id: &str,
) -> Result<(), String> {
    let (selected, _, _) = frame(
        context,
        adapter,
        options,
        vec![pressed_key(egui::Key::Enter)],
        false,
        false,
    )?;
    assert_eq!(selected.events, selection(row_id));
    let (following, _, _) = frame(context, adapter, options, Vec::new(), false, false)?;
    assert!(following.events.is_empty());
    Ok(())
}

pub(super) fn disabled_frame(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    events: Vec<egui::Event>,
) -> Result<EguiFileTreeOutput, String> {
    let mut output = Err("the disabled FileTree frame did not run".to_owned());
    let mut full_output = context.run_ui(raw_input(events), |ui| {
        ui.add_enabled_ui(false, |ui| {
            output = adapter.show(ui, options).map_err(|error| error.to_string());
        });
    });
    full_output.textures_delta.clear();
    output
}
