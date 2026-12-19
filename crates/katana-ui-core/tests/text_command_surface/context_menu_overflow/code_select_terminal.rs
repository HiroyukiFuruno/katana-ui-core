use super::*;

pub(super) fn select_code_terminal(
    route: ContextMenuOpenRoute,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut fixture = Fixture::new();
    let (_, opened) = fixture.open(route)?;
    let (_, edit) = fixture.open_submenu(&opened, ROOT_ID)?;
    let (_, scrolled_edit) = fixture.scroll_to_end(&edit)?;
    let (code_full, code) = fixture.open_submenu(&scrolled_edit, CODE_ID)?;
    assert_visible_frame(
        &code_full,
        &code,
        CODE_FINAL_ID,
        "コード種別 00",
        "コード種別 16",
    )?;
    let (_, selected) = fixture.select_leaf(&code, CODE_FINAL_ID)?;
    assert_selected_once(&selected, CODE_FINAL_ID)
}

pub(super) fn select_code_terminal_by_keyboard(
    route: ContextMenuOpenRoute,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut fixture = Fixture::new();
    let (_, opened) = fixture.open(route)?;
    let (_, edit) = fixture.open_submenu(&opened, ROOT_ID)?;
    let (_, scrolled_edit) = fixture.scroll_to_end(&edit)?;
    let (_, _code) = fixture.open_submenu(&scrolled_edit, CODE_ID)?;

    let (mut full, mut focused) = fixture.frame(vec![harness::key(egui::Key::Home, false)])?;
    for _ in 0..16 {
        let (next_full, next) = fixture.frame(vec![harness::key(egui::Key::ArrowDown, false)])?;
        full = next_full;
        focused = next;
    }
    assert_visible_frame(
        &full,
        &focused,
        CODE_KEYBOARD_FINAL_ID,
        "コード種別 16",
        "コード種別 00",
    )?;
    let (_, selected) = fixture.frame(vec![harness::key(egui::Key::Enter, false)])?;
    assert_selected_once(&selected, CODE_KEYBOARD_FINAL_ID)
}

pub(super) fn assert_visible_frame(
    full: &egui::FullOutput,
    output: &EguiTextCommandSurfaceOutput,
    terminal_id: &str,
    terminal_label: &str,
    hidden_label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let record = menu_record(output)?;
    require(
        record
            .items
            .iter()
            .all(|item| contains_rect(record.bounds, item.bounds)),
        "context-menu frame exposed an item outside its bounds",
    )?;
    let terminal = record.items.iter().any(|item| item.id == terminal_id);
    require(
        terminal,
        &format!(
            "physical scroll did not publish {terminal_id}; visible ids: {:?}",
            record
                .items
                .iter()
                .map(|item| item.id.as_str())
                .collect::<Vec<_>>()
        ),
    )?;
    require(
        output.artifact_order()
            == [
                EguiTextCommandSurfaceChild::Text,
                EguiTextCommandSurfaceChild::ContextMenu,
            ],
        "context-menu artifact order changed",
    )?;
    let artifact = context_output(output)?
        .artifact
        .as_ref()
        .ok_or_else(|| error("context-menu artifact was absent"))?;
    require(
        artifact
            .paint_plan
            .operations
            .iter()
            .all(|operation| operation.clip_bounds == record.bounds),
        "context-menu paint plan escaped the clipped record bounds",
    )?;
    assert_accesskit(full, terminal_label, output.root_bounds)?;
    assert_accesskit_omits(full, hidden_label)
}

pub(super) fn assert_accesskit(
    full: &egui::FullOutput,
    label: &str,
    root: UiRect,
) -> Result<(), Box<dyn std::error::Error>> {
    let update = full
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or_else(|| error("AccessKit update was absent"))?;
    let has_text = update
        .nodes
        .iter()
        .any(|(_, node)| node.role() == egui::accesskit::Role::MultilineTextInput);
    let has_menu = update
        .nodes
        .iter()
        .any(|(_, node)| node.role() == egui::accesskit::Role::Menu);
    let has_item = update.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::MenuItem
            && node.label().is_some_and(|value| value.contains(label))
    });
    require(
        has_text && has_menu && has_item,
        &format!(
            "AccessKit did not expose text, menu, and visible item roles: {:?}",
            update
                .nodes
                .iter()
                .map(|(_, node)| (node.role(), node.label()))
                .collect::<Vec<_>>()
        ),
    )?;
    let escaped = update.nodes.iter().find_map(|(_, node)| {
        node.bounds()
            .filter(|bounds| {
                bounds.x0 < f64::from(root.x)
                    || bounds.y0 < f64::from(root.y)
                    || bounds.x1 > f64::from(root.x.saturating_add_unsigned(root.width))
                    || bounds.y1 > f64::from(root.y.saturating_add_unsigned(root.height))
            })
            .map(|bounds| (node.role(), node.label().unwrap_or_default(), bounds))
    });
    let Some((role, label, bounds)) = escaped else {
        return Ok(());
    };
    Err(error(&format!(
        "AccessKit node escaped root: role={role:?} label={label:?} bounds={bounds:?}"
    )))
}

pub(super) fn context_output(
    output: &EguiTextCommandSurfaceOutput,
) -> Result<&katana_ui_core::egui::context_menu::EguiContextMenuOutput, Box<dyn std::error::Error>>
{
    output
        .context_menu
        .as_ref()
        .ok_or_else(|| error("root context-menu output was absent"))
}
