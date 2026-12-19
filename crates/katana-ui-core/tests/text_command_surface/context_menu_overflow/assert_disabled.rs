use super::*;

pub(super) fn type_ahead_and_keyboard_close_submenu() -> Result<(), Box<dyn std::error::Error>> {
    let mut fixture = Fixture::new();
    let _ = fixture.open(ContextMenuOpenRoute::Secondary)?;
    let (_, highlighted) = fixture.frame(vec![egui::Event::Text("編".to_owned())])?;
    require(
        menu_record(&highlighted)?.highlighted_path == vec![2],
        "type-ahead did not highlight the matching root submenu",
    )?;

    let _ = fixture.frame(vec![harness::key(egui::Key::ArrowRight, false)])?;
    let (_, submenu) = fixture.frame(Vec::new())?;
    require(
        menu_record(&submenu)?
            .items
            .iter()
            .any(|item| item.id == "direct.00"),
        "keyboard activation did not open the highlighted submenu",
    )?;
    let _ = fixture.frame(vec![harness::key(egui::Key::ArrowLeft, false)])?;
    let (_, root) = fixture.frame(Vec::new())?;
    require(
        menu_record(&root)?
            .items
            .iter()
            .any(|item| item.id == ROOT_ID),
        "ArrowLeft did not return from the submenu to the root menu",
    )
}

pub(super) fn assert_disabled_leaf_and_dismissal() -> Result<(), Box<dyn std::error::Error>> {
    let mut fixture = Fixture::new();
    let (_, opened) = fixture.open(ContextMenuOpenRoute::Secondary)?;
    let (_, edit) = fixture.open_submenu(&opened, ROOT_ID)?;
    let (_, scrolled) = fixture.scroll_to_end(&edit)?;
    require(
        item_disabled(&scrolled, DISABLED_ID)?,
        "disabled leaf was not marked disabled in the public frame record",
    )?;
    let (_, disabled) = fixture.select_leaf(&scrolled, DISABLED_ID)?;
    require(
        context_events(&disabled)?.is_empty(),
        "disabled visible leaf emitted a context-menu event",
    )?;
    require(
        menu_record_optional(&disabled)?.is_some(),
        "disabled visible leaf unexpectedly closed the context menu",
    )?;
    let (_, escaped) = fixture.frame(vec![harness::key(egui::Key::Escape, false)])?;
    assert_closed_with(&escaped, ContextMenuCloseReason::Escape)?;
    let (_, restored) = fixture.frame(Vec::new())?;
    require(
        fixture.surface.text().state().text_area.focused
            && restored.text.record.frame.accessibility.root.focused,
        "Escape did not return focus to the text surface",
    )?;

    let (_, reopened) = fixture.open(ContextMenuOpenRoute::ShiftF10)?;
    let outside = outside_point(&reopened)?;
    let (_, closed) = fixture.frame(vec![harness::button(outside, true)])?;
    assert_closed_with(&closed, ContextMenuCloseReason::OutsideClick)?;
    let (_, restored) = fixture.frame(Vec::new())?;
    require(
        fixture.surface.text().state().text_area.focused
            && restored.text.record.frame.accessibility.root.focused,
        "outside dismissal did not return focus to the text surface",
    )
}

pub(super) fn assert_opening_accesskit(
    full: &egui::FullOutput,
    output: &EguiTextCommandSurfaceOutput,
) -> Result<(), Box<dyn std::error::Error>> {
    require(
        menu_record(output)?
            .items
            .iter()
            .any(|item| item.id == ROOT_ID),
        "opening route did not publish the root submenu item",
    )?;
    assert_accesskit(full, ROOT_LABEL, output.root_bounds)
}

pub(super) fn assert_unicode_fixture() -> Result<(), Box<dyn std::error::Error>> {
    require(
        FIXTURE_SOURCE.contains("日本語")
            && FIXTURE_SOURCE.contains("⭐️")
            && FIXTURE_SOURCE.contains("👩‍💻")
            && ROOT_LABEL.contains("⭐️")
            && ROOT_LABEL.contains("👩‍💻"),
        "overflow fixture lost Japanese, VS16, or ZWJ coverage",
    )
}

pub(super) fn assert_selected_once(
    output: &EguiTextCommandSurfaceOutput,
    command: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let events = context_events(output)?;
    let count = events
        .iter()
        .filter(|event| matches!(event, ContextMenuEvent::ItemSelected { command: actual, .. } if actual == command))
        .count();
    require(count == 1, "terminal leaf did not activate exactly once")?;
    require(
        !events.iter().any(|event| {
            matches!(
                event,
                ContextMenuEvent::Closed {
                    reason: ContextMenuCloseReason::OutsideClick
                }
            )
        }),
        "visible terminal leaf was dismissed as an outside click",
    )
}

pub(super) fn assert_closed_with(
    output: &EguiTextCommandSurfaceOutput,
    reason: ContextMenuCloseReason,
) -> Result<(), Box<dyn std::error::Error>> {
    require(
        context_events(output)?.iter().any(|event| matches!(event, ContextMenuEvent::Closed { reason: actual } if *actual == reason)),
        "context menu did not close with the expected KUC-owned reason",
    )?;
    require(
        menu_record_optional(output)?.is_none(),
        "closed context menu retained a frame record",
    )
}

pub(super) fn menu_record_optional(
    output: &EguiTextCommandSurfaceOutput,
) -> Result<Option<&EguiContextMenuFrameRecord>, Box<dyn std::error::Error>> {
    Ok(context_output(output)?.record.as_ref())
}

pub(super) fn item_disabled(
    output: &EguiTextCommandSurfaceOutput,
    id: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    menu_record(output)?
        .items
        .iter()
        .find(|item| item.id == id)
        .map(|item| item.disabled)
        .ok_or_else(|| error("requested item was absent from the public frame record"))
}

pub(super) fn require(value: bool, message: &str) -> Result<(), Box<dyn std::error::Error>> {
    value.then_some(()).ok_or_else(|| error(message))
}

pub(super) fn error(message: &str) -> Box<dyn std::error::Error> {
    std::io::Error::other(message).into()
}
