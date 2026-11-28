use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceRootEventTransport, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder,
};
use crate::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};
use crate::molecule::selection::ContextMenuEvent;
use crate::text_surface::TextSurfaceEvent;

#[derive(Default)]
pub(super) struct HistoryCommands(pub(super) Vec<String>);
impl KucRootEventBatchForwarder for HistoryCommands {
    type Error = ();
    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), ()> {
        transport.dispatch_once(self).map(|_| ()).map_err(|_| ())
    }
}
impl KucRootEventBatchDispatcher for HistoryCommands {
    type Error = ();
    fn dispatch_text_events(&mut self, _: Vec<TextSurfaceEvent>) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_toolbar_events(
        &mut self,
        events: Vec<CommandChromeToolbarEvent>,
    ) -> Result<(), ()> {
        for event in events {
            if let CommandChromeToolbarEvent::CommandActivated { action_id } = event {
                self.0.push(action_id.as_str().to_owned());
            }
        }
        Ok(())
    }
    fn dispatch_floating_events(&mut self, _: Vec<FloatingCommandToolbarEvent>) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_search_events(&mut self, _: Vec<CommandChromeSearchEvent>) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_context_menu_events(&mut self, events: Vec<ContextMenuEvent>) -> Result<(), ()> {
        for event in events {
            if let ContextMenuEvent::ItemSelected { command, .. } = event {
                self.0.push(command);
            }
        }
        Ok(())
    }
}
