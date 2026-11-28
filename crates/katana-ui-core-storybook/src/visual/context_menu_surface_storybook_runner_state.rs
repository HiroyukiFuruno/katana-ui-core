use super::super::super::command_chrome_fixture::{FRAME_HEIGHT, FRAME_WIDTH};
use super::super::super::text_surface_fixture;
use super::super::context_menu_presentation;
use super::super::context_menu_surface_integration_support::{
    ContextMenuEvidence, accesskit_context_event, accesskit_labels, compose_evidence, escape_event,
    item_bounds, pointer_anchor, pointer_event, pointer_from_bounds, run_combined_frame,
    run_text_frame, shift_f10_event, text_root_id,
};
use katana_ui_core::egui::context_menu::{EguiContextMenuAdapter, EguiContextMenuOutput};
use katana_ui_core::egui::text_surface::{
    EguiTextSurfaceAdapter, EguiTextSurfaceOutput, TextSurfaceContextTargetAnchor,
};
use katana_ui_core::molecule::selection::{ContextMenuCloseReason, ContextMenuEvent};
use katana_ui_core::render_model::UiRect;
use katana_ui_core::text_surface::TextSurfaceAction;
use std::io;

const OUTSIDE_MARGIN_PX: f32 = 8.0;
const OUTSIDE_X: f32 = FRAME_WIDTH - OUTSIDE_MARGIN_PX;
const OUTSIDE_Y: f32 = FRAME_HEIGHT - OUTSIDE_MARGIN_PX;

pub(super) struct ContextMenuStorybookState {
    context: egui::Context,
    text_adapter: EguiTextSurfaceAdapter,
    text_surface: katana_ui_core::text_surface::TextSurface,
    menu_adapter: EguiContextMenuAdapter,
}

impl ContextMenuStorybookState {
    pub(super) fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let context = egui::Context::default();
        context.enable_accesskit();
        let raster_config = katana_ui_core::text_raster::PlatformTextRasterConfig::default();
        let mut menu_adapter = EguiContextMenuAdapter::new(raster_config)?;
        menu_adapter.synchronize_presentation(context_menu_presentation());
        Ok(Self {
            context,
            text_adapter: EguiTextSurfaceAdapter::default(),
            text_surface: text_surface_fixture::text_surface_fixture(),
            menu_adapter,
        })
    }

    pub(super) fn open_pointer_menu(
        &mut self,
    ) -> Result<ContextMenuEvidence, Box<dyn std::error::Error>> {
        let anchor = pointer_anchor(
            &self.context,
            &mut self.text_adapter,
            &mut self.text_surface,
        )?;
        self.menu_adapter.request_open(anchor);
        let initial_menu = self.combined_frame(Vec::new())?;
        let record = initial_menu
            .1
            .record
            .as_ref()
            .ok_or(io::Error::other("pointer invocation did not open the menu"))?;
        compose_evidence(&initial_menu, record)
    }

    pub(super) fn exercise_typeahead_disabled_and_submenu(
        &mut self,
        evidence: &mut ContextMenuEvidence,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let disabled = self.assert_typeahead()?;
        let submenu = self.assert_disabled_click(disabled)?;
        self.open_submenu_and_collect_labels(submenu, evidence)
    }

    pub(super) fn assert_keyboard_and_accesskit_closures(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let (keyboard_anchor, accesskit_anchor) = self.keyboard_and_accesskit_anchors()?;
        self.assert_escape_closes_and_returns_focus(keyboard_anchor)?;
        self.assert_outside_click_closes(accesskit_anchor)
    }

    pub(super) fn assert_pointer_escape_and_outside_closures(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pointer_anchor = pointer_anchor(
            &self.context,
            &mut self.text_adapter,
            &mut self.text_surface,
        )?;
        self.assert_escape_closes_and_returns_focus(pointer_anchor.clone())?;
        self.assert_outside_click_closes(pointer_anchor)
    }

    fn assert_typeahead(&mut self) -> Result<UiRect, Box<dyn std::error::Error>> {
        let text_before_typeahead = self.text_surface.state().text_area.value.clone();
        let first = self.combined_frame(vec![egui::Event::Text("整".to_string())])?;
        let second = self.combined_frame(vec![egui::Event::Text("形".to_string())])?;
        assert!(first.1.events.iter().any(|event| {
            matches!(event, ContextMenuEvent::TypeAheadMatched { prefix, path } if prefix == "整" && path == &vec![0])
        }));
        assert!(second.1.events.iter().any(|event| {
            matches!(event, ContextMenuEvent::TypeAheadMatched { prefix, path } if prefix == "整形" && path == &vec![0])
        }));
        let record = second
            .1
            .record
            .as_ref()
            .ok_or(io::Error::other("type-ahead closed the menu"))?;
        assert_eq!(vec![0], record.highlighted_path);
        assert!(record.focused);
        assert_eq!(
            text_before_typeahead,
            self.text_surface.state().text_area.value
        );
        let disabled = item_bounds(record, "disabled")?;
        assert!(item_bounds(record, "does-not-exist").is_err());
        Ok(disabled)
    }

    fn assert_disabled_click(
        &mut self,
        disabled: UiRect,
    ) -> Result<UiRect, Box<dyn std::error::Error>> {
        let pressed = self.combined_frame(vec![pointer_from_bounds(disabled, true)])?;
        assert!(pressed.1.record.is_some());
        let released = self.combined_frame(vec![pointer_from_bounds(disabled, false)])?;
        assert!(released.1.events.is_empty());
        let root = released
            .1
            .record
            .as_ref()
            .ok_or(io::Error::other("disabled click closed the menu"))?;
        item_bounds(root, "code-kind").map_err(Into::into)
    }

    fn open_submenu_and_collect_labels(
        &mut self,
        submenu: UiRect,
        evidence: &mut ContextMenuEvidence,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let _ = self.combined_frame(vec![pointer_from_bounds(submenu, true)])?;
        let released = self.combined_frame(vec![pointer_from_bounds(submenu, false)])?;
        assert!(
            released
                .1
                .events
                .iter()
                .any(|event| { matches!(event, ContextMenuEvent::SubmenuOpened { .. }) })
        );
        let nested = self.combined_frame(Vec::new())?;
        assert!(nested.1.record.as_ref().is_some_and(|record| {
            record
                .items
                .iter()
                .any(|item| item.id == "opaque-code-kind")
        }));
        evidence
            .accesskit_labels
            .extend(accesskit_labels(&nested.2));
        evidence.accesskit_labels.sort();
        evidence.accesskit_labels.dedup();
        Ok(())
    }

    fn keyboard_and_accesskit_anchors(
        &mut self,
    ) -> Result<
        (
            TextSurfaceContextTargetAnchor,
            TextSurfaceContextTargetAnchor,
        ),
        Box<dyn std::error::Error>,
    > {
        self.focus_text_surface()?;
        let keyboard = self.text_frame(vec![shift_f10_event()])?;
        let keyboard_anchor = keyboard
            .0
            .context_target
            .ok_or(io::Error::other("keyboard did not produce an anchor"))?;
        let root_id = text_root_id(&keyboard.1)?;
        let accesskit = self.text_frame(vec![accesskit_context_event(root_id)])?;
        let accesskit_anchor = accesskit
            .0
            .context_target
            .ok_or(io::Error::other("AccessKit did not produce an anchor"))?;
        Ok((keyboard_anchor, accesskit_anchor))
    }

    fn focus_text_surface(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let _ = self
            .text_surface
            .apply_action(TextSurfaceAction::SetFocus(true));
        self.text_frame(Vec::new()).map(|_| ())
    }

    fn assert_escape_closes_and_returns_focus(
        &mut self,
        anchor: TextSurfaceContextTargetAnchor,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.menu_adapter.request_open(anchor);
        let _ = self.combined_frame(Vec::new())?;
        let escaped = self.combined_frame(vec![escape_event()])?;
        assert!(escaped.1.record.is_none());
        assert_closed(&escaped.1.events, ContextMenuCloseReason::Escape);
        let focus_returned = self.combined_frame(Vec::new())?;
        assert!(focus_returned.0.record.frame.accessibility.root.focused);
        Ok(())
    }

    fn assert_outside_click_closes(
        &mut self,
        anchor: TextSurfaceContextTargetAnchor,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.menu_adapter.request_open(anchor);
        let _ = self.combined_frame(Vec::new())?;
        let pressed = self.combined_frame(vec![outside_event(true)])?;
        let released = self.combined_frame(vec![outside_event(false)])?;
        assert!(released.1.record.is_none());
        assert!(
            pressed
                .1
                .events
                .iter()
                .chain(&released.1.events)
                .any(|event| {
                    event
                        == &ContextMenuEvent::Closed {
                            reason: ContextMenuCloseReason::OutsideClick,
                        }
                })
        );
        Ok(())
    }

    fn combined_frame(
        &mut self,
        events: Vec<egui::Event>,
    ) -> Result<
        (
            EguiTextSurfaceOutput,
            EguiContextMenuOutput,
            egui::FullOutput,
        ),
        Box<dyn std::error::Error>,
    > {
        run_combined_frame(
            &self.context,
            &mut self.text_adapter,
            &mut self.text_surface,
            &mut self.menu_adapter,
            events,
        )
    }

    fn text_frame(
        &mut self,
        events: Vec<egui::Event>,
    ) -> Result<(EguiTextSurfaceOutput, egui::FullOutput), Box<dyn std::error::Error>> {
        run_text_frame(
            &self.context,
            &mut self.text_adapter,
            &mut self.text_surface,
            events,
        )
    }
}

fn assert_closed(events: &[ContextMenuEvent], reason: ContextMenuCloseReason) {
    assert!(
        events
            .iter()
            .any(|event| { event == &ContextMenuEvent::Closed { reason } })
    );
}

fn outside_event(pressed: bool) -> egui::Event {
    pointer_event(OUTSIDE_X, OUTSIDE_Y, egui::PointerButton::Primary, pressed)
}

#[cfg(test)]
#[path = "context_menu_surface_storybook_runner_state_tests.rs"]
mod context_menu_surface_storybook_runner_state_tests;
