//! Selection overlays and focus hand-back.
use super::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceError,
    TextCommandSurfaceStyle,
};
use crate::egui::command_chrome::EguiCommandChromeFloatingOutput;
use crate::egui::context_menu::EguiContextMenuOutput;
use crate::egui::text_surface::EguiTextSurfaceOutput;
use crate::molecule::command_chrome::FloatingCommandToolbarEvent;
use crate::text_surface::TextSurfaceAction;
impl EguiTextCommandSurfaceAdapter {
    pub(super) fn show_overlays(
        &mut self,
        ui: &mut egui::Ui,
        surface: &mut EguiTextCommandSurface,
        text: &EguiTextSurfaceOutput,
        style: &TextCommandSurfaceStyle,
    ) -> Result<
        (
            Option<EguiCommandChromeFloatingOutput>,
            Option<EguiContextMenuOutput>,
        ),
        EguiTextCommandSurfaceError,
    > {
        let selection = super::selection_for(surface);
        self.synchronize_floating_for_frame(surface, text, selection);
        let floating = surface
            .floating
            .as_mut()
            .map(|floating| {
                self.chrome.show_floating_toolbar(
                    ui,
                    floating,
                    &style.chrome_raster,
                    &style.chrome_paint,
                )
            })
            .transpose()?;
        let context_menu = self.show_context_menu(ui, surface, text, style)?;
        self.restore_overlay_focus(surface, selection, floating.as_ref(), context_menu.as_ref());
        Ok((floating, context_menu))
    }
    fn restore_overlay_focus(
        &mut self,
        surface: &mut EguiTextCommandSurface,
        selection: (usize, usize),
        floating: Option<&EguiCommandChromeFloatingOutput>,
        context_menu: Option<&EguiContextMenuOutput>,
    ) {
        if context_menu.is_some_and(|output| {
            output.events.iter().any(|event| {
                matches!(
                    event,
                    crate::molecule::selection::ContextMenuEvent::Closed { .. }
                )
            })
        }) {
            /* WHY: Root-owned dismissal restores the retained TextSurface focus state. */
            let _ = surface.text.apply_action(TextSurfaceAction::SetFocus(true));
            self.text.request_focus_for_next_frame(true);
        }
        if floating.is_some_and(|value| {
            value
                .events
                .iter()
                .any(|event| matches!(event, FloatingCommandToolbarEvent::Closed { .. }))
        }) {
            self.closed_selection = Some(selection);
        }
        if floating.is_some_and(|value| {
            value.events.iter().any(|event| {
                matches!(
                    event,
                    FloatingCommandToolbarEvent::FocusReturnRequested { .. }
                        | FloatingCommandToolbarEvent::Closed { .. }
                )
            })
        }) {
            /* WHY: The root compositor owns focus hand-back; consumers never need egui ids. */
            let _ = surface.text.apply_action(TextSurfaceAction::SetFocus(true));
            self.text.request_focus_for_next_frame(true);
        }
    }
}
