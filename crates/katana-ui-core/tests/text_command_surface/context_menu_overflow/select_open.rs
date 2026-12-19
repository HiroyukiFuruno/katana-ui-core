use super::*;

pub(crate) fn run() -> Result<(), Box<dyn std::error::Error>> {
    assert_unicode_fixture()?;
    for route in routes() {
        select_direct_terminal(route)?;
        select_code_terminal(route)?;
        select_code_terminal_by_keyboard(route)?;
    }
    type_ahead_and_keyboard_close_submenu()?;
    assert_disabled_leaf_and_dismissal()?;
    Ok(())
}

pub(super) fn select_direct_terminal(
    route: ContextMenuOpenRoute,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut fixture = Fixture::new();
    let (_, opened) = fixture.open(route)?;
    let (_, edit) = fixture.open_submenu(&opened, ROOT_ID)?;
    let (scroll_full, scrolled) = fixture.scroll_to_end(&edit)?;
    assert_visible_frame(
        &scroll_full,
        &scrolled,
        DIRECT_FINAL_ID,
        "直接項目 13",
        "直接項目 00",
    )?;
    let (_, selected) = fixture.select_leaf(&scrolled, DIRECT_FINAL_ID)?;
    assert_selected_once(&selected, DIRECT_FINAL_ID)
}

impl Fixture {
    pub(super) fn new() -> Self {
        let context = egui::Context::default();
        context.enable_accesskit();
        Self {
            context,
            adapter: EguiTextCommandSurfaceAdapter::with_text_raster_config(
                katana_ui_core::text_raster::PlatformTextRasterConfig::default(),
            )
            .expect("text command adapter"),
            surface: EguiTextCommandSurface::new(overflow_text_surface())
                .with_context_menu(overflow_presentation()),
        }
    }

    pub(super) fn frame(
        &mut self,
        events: Vec<egui::Event>,
    ) -> Result<(egui::FullOutput, EguiTextCommandSurfaceOutput), Box<dyn std::error::Error>> {
        harness::run_frame_sized(
            &self.context,
            &mut self.adapter,
            &mut self.surface,
            &harness::style(),
            SCREEN,
            events,
        )
    }

    pub(super) fn open(
        &mut self,
        route: ContextMenuOpenRoute,
    ) -> Result<(egui::FullOutput, EguiTextCommandSurfaceOutput), Box<dyn std::error::Error>> {
        let (initial_full, initial) = self.frame(Vec::new())?;
        let point = text_point(&initial)?;
        let opened = match route {
            ContextMenuOpenRoute::Secondary => {
                let _ = self.frame(vec![harness::secondary_button(point, true)])?;
                self.frame(vec![harness::secondary_button(point, false)])
            }
            ContextMenuOpenRoute::ShiftF10 => {
                let _ = self.frame(vec![harness::button(point, true)])?;
                let _ = self.frame(vec![harness::button(point, false)])?;
                self.frame(vec![harness::key(egui::Key::F10, true)])
            }
            ContextMenuOpenRoute::AccessKit => {
                self.frame(vec![egui::Event::AccessKitActionRequest(
                    egui::accesskit::ActionRequest {
                        action: egui::accesskit::Action::ShowContextMenu,
                        target_tree: egui::accesskit::TreeId::ROOT,
                        target_node: text_accesskit_id(&initial_full)?,
                        data: None,
                    },
                )])
            }
        }?;
        assert_opening_accesskit(&opened.0, &opened.1)?;
        Ok(opened)
    }

    pub(super) fn open_submenu(
        &mut self,
        output: &EguiTextCommandSurfaceOutput,
        id: &str,
    ) -> Result<(egui::FullOutput, EguiTextCommandSurfaceOutput), Box<dyn std::error::Error>> {
        let bounds = item_bounds(output, id)?;
        let point = center(bounds);
        let _ = self.frame(vec![egui::Event::PointerMoved(point)])?;
        let _ = self.frame(vec![harness::button(point, true)])?;
        let (_, released) = self.frame(vec![harness::button(point, false)])?;
        require(
            context_events(&released)?
                .iter()
                .any(|event| matches!(event, ContextMenuEvent::SubmenuOpened { .. })),
            &format!(
                "physical click did not open submenu {id} at {bounds:?}; events: {:?}",
                context_events(&released)?,
            ),
        )?;
        self.frame(Vec::new())
    }

    pub(super) fn scroll_to_end(
        &mut self,
        output: &EguiTextCommandSurfaceOutput,
    ) -> Result<(egui::FullOutput, EguiTextCommandSurfaceOutput), Box<dyn std::error::Error>> {
        let point = center(menu_record(output)?.bounds);
        let first = self.frame(vec![
            egui::Event::PointerMoved(point),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, WHEEL_TO_END),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::default(),
            },
        ])?;
        let repeat = self.frame(Vec::new())?;
        require(
            assertions::composite_hash(&first.1)? == assertions::composite_hash(&repeat.1)?,
            "ContextMenu compositor hash changed without new input",
        )?;
        Ok(repeat)
    }

    pub(super) fn select_leaf(
        &mut self,
        output: &EguiTextCommandSurfaceOutput,
        id: &str,
    ) -> Result<(egui::FullOutput, EguiTextCommandSurfaceOutput), Box<dyn std::error::Error>> {
        let point = center(item_bounds(output, id)?);
        let _ = self.frame(vec![egui::Event::PointerMoved(point)])?;
        let _ = self.frame(vec![harness::button(point, true)])?;
        self.frame(vec![harness::button(point, false)])
    }
}

pub(super) fn overflow_text_surface() -> TextSurface {
    TextSurface::new(TextSurfaceProps::new(
        TextArea::new("context-menu-overflow").value(FIXTURE_SOURCE),
        UiTextSpan::emoji_marked_spans(FIXTURE_SOURCE, Default::default()),
        TextSurfaceViewport::new(0, 0, SCREEN.x as u32, SCREEN.y as u32),
    ))
}

pub(super) fn menu_record(
    output: &EguiTextCommandSurfaceOutput,
) -> Result<&EguiContextMenuFrameRecord, Box<dyn std::error::Error>> {
    menu_record_optional(output)?.ok_or_else(|| error("context-menu frame record was absent"))
}
