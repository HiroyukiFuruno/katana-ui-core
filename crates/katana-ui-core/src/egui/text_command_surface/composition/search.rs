//! Search input ownership is resolved before document input.
use super::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceError,
    TextCommandSurfaceStyle,
};
use crate::egui::command_chrome::EguiCommandChromeSearchOutput;
use crate::text_surface::TextSurfaceAction;
impl EguiTextCommandSurfaceAdapter {
    pub(super) fn show_search_before_document(
        &mut self,
        ui: &mut egui::Ui,
        surface: &mut EguiTextCommandSurface,
        style: &TextCommandSurfaceStyle,
        search_rect: egui::Rect,
        search_visible: bool,
    ) -> Result<(Option<EguiCommandChromeSearchOutput>, bool), EguiTextCommandSurfaceError> {
        /* WHY: 同じRawInputを検索欄と本文に二重配送しないよう、検索欄を先に処理する。 */
        let document_text_input_focused = surface.text.state().text_area.focused;
        let suppress_document_enter = document_text_input_focused
            && surface
                .search
                .as_ref()
                .is_some_and(crate::molecule::command_chrome::CommandChromeSearchStrip::accepts_non_query_enter_navigation)
            && !raw_input_has_ime_event(ui)
            && raw_input_has_plain_enter(ui);
        let search = search_visible
            .then_some(surface.search.as_mut())
            .flatten()
            .map(|search| {
                let available_width = ui.max_rect().width();
                self.show_in(ui, search_rect, |child, adapter| {
                    adapter.show_search_strip_with_width(
                        child,
                        search,
                        &style.chrome_raster,
                        &style.chrome_paint,
                        &style.search,
                        document_text_input_focused,
                        available_width,
                    )
                })
            })
            .transpose()?;
        self.restore_search_focus(surface, search.as_ref());
        Ok((search, suppress_document_enter))
    }
    fn restore_search_focus(
        &mut self,
        surface: &mut EguiTextCommandSurface,
        search: Option<&EguiCommandChromeSearchOutput>,
    ) {
        if search.is_some_and(|value| value.record.focused_target.is_some()) {
            let _ = surface
                .text
                .apply_action(TextSurfaceAction::SetFocus(false));
        }
        if search.is_some_and(|value| {
            value.events.iter().any(|event| {
                matches!(
                    event,
                    crate::molecule::command_chrome::CommandChromeSearchEvent::CloseRequested
                )
            })
        }) {
            surface.search_closed_by_interaction = true;
            let _ = surface.text.apply_action(TextSurfaceAction::SetFocus(true));
            self.text.request_focus_for_next_frame(true);
        }
    }
}
fn raw_input_has_ime_event(ui: &egui::Ui) -> bool {
    ui.input(|input| {
        input
            .events
            .iter()
            .any(|event| matches!(event, egui::Event::Ime(_)))
    })
}

fn raw_input_has_plain_enter(ui: &egui::Ui) -> bool {
    ui.input(|input| {
        input.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::Key {
                    key: egui::Key::Enter,
                    pressed: true,
                    modifiers,
                    ..
                } if !modifiers.command && !modifiers.ctrl && !modifiers.alt && !modifiers.mac_cmd
            )
        })
    })
}
