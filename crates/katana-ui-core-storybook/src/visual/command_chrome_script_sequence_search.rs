use super::CommandChromeScriptError;
use super::CommandChromeScriptFrame;
use super::command_chrome_script_frame::{
    center, click_events, push_events, query_bounds, replace_bounds, search_control,
};
use katana_ui_core::egui::command_chrome::EguiCommandChromeAdapter;
use katana_ui_core::interaction::placement::Rect;
use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchPresentation, CommandChromeSearchStrip, CommandChromeToolbar,
    FloatingCommandToolbar, FloatingCommandToolbarPresentation, FloatingCommandToolbarVisibility,
    SearchControlIcons,
};

const CONTROLLED_ANCHOR_X: i32 = 1_080;
const CONTROLLED_ANCHOR_Y: i32 = 620;
const CONTROLLED_ANCHOR_WIDTH: u32 = 32;
const CONTROLLED_ANCHOR_HEIGHT: u32 = 24;
const CONTROLLED_VIEWPORT_WIDTH: u32 = 1_280;
const CONTROLLED_VIEWPORT_HEIGHT: u32 = 720;

struct SearchSequence<'a> {
    context: &'a egui::Context,
    frames: &'a mut Vec<CommandChromeScriptFrame>,
    adapter: &'a mut EguiCommandChromeAdapter,
    toolbar: &'a mut CommandChromeToolbar,
    floating: &'a mut FloatingCommandToolbar,
    search: &'a mut CommandChromeSearchStrip,
}

impl<'a> SearchSequence<'a> {
    fn new(
        context: &'a egui::Context,
        frames: &'a mut Vec<CommandChromeScriptFrame>,
        adapter: &'a mut EguiCommandChromeAdapter,
        toolbar: &'a mut CommandChromeToolbar,
        floating: &'a mut FloatingCommandToolbar,
        search: &'a mut CommandChromeSearchStrip,
    ) -> Self {
        Self {
            context,
            frames,
            adapter,
            toolbar,
            floating,
            search,
        }
    }

    fn enter_query(&mut self) -> Result<(), CommandChromeScriptError> {
        let query = query_bounds(self.frames)?;
        self.click(center(query))?;
        self.push(vec![egui::Event::Text("日本語 ⭐️".to_string())])?;
        self.push(vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "ほし".to_string(),
            active_range_chars: None,
        })])
    }

    fn synchronize_search(&mut self) -> Result<(), CommandChromeScriptError> {
        let presentation = CommandChromeSearchPresentation {
            query: "同期検索 ⭐️".to_string(),
            options: *self.search.options_model(),
            result_count: self.search.result_count_model(),
            active_index: self.search.active_index_model(),
            replace_mode: self.search.replace_mode_model(),
            replace_value: "同期置換 ⭐️".to_string(),
            strings: self.search.strings_model().clone(),
            capabilities: self.search.capabilities_model().clone(),
            icons: SearchControlIcons::default(),
        };
        let _ = self.search.synchronize_presentation(presentation);
        self.push(Vec::new())?;
        self.push(vec![egui::Event::Ime(egui::ImeEvent::Commit(
            "⭐️".to_string(),
        ))])
    }

    fn toggle_controls(&mut self, controls: &[&str]) -> Result<(), CommandChromeScriptError> {
        for control in controls {
            self.click(center(search_control(self.frames, control)?))?;
        }
        Ok(())
    }

    fn enter_replacement(&mut self) -> Result<(), CommandChromeScriptError> {
        self.click(center(replace_bounds(self.frames)?))?;
        self.push(vec![egui::Event::Text("置換 ⭐️".to_string())])
    }

    fn close_search(&mut self) -> Result<(), CommandChromeScriptError> {
        self.click(center(search_control(self.frames, "close")?))
    }

    fn show_controlled_floating(&mut self) -> Result<(), CommandChromeScriptError> {
        let _ = self
            .floating
            .synchronize_presentation(FloatingCommandToolbarPresentation::new(
                Rect::new(
                    CONTROLLED_ANCHOR_X,
                    CONTROLLED_ANCHOR_Y,
                    CONTROLLED_ANCHOR_WIDTH,
                    CONTROLLED_ANCHOR_HEIGHT,
                ),
                Rect::new(0, 0, CONTROLLED_VIEWPORT_WIDTH, CONTROLLED_VIEWPORT_HEIGHT),
                FloatingCommandToolbarVisibility::Visible,
            ));
        self.push(Vec::new())
    }

    fn push(&mut self, events: Vec<egui::Event>) -> Result<(), CommandChromeScriptError> {
        push_events(
            self.context,
            self.frames,
            self.adapter,
            self.toolbar,
            self.floating,
            self.search,
            events,
        )
    }

    fn click(&mut self, target: egui::Pos2) -> Result<(), CommandChromeScriptError> {
        self.push(click_events(target))
    }
}

pub(super) fn run_search_and_controlled_floating_sequence(
    context: &egui::Context,
    frames: &mut Vec<CommandChromeScriptFrame>,
    adapter: &mut EguiCommandChromeAdapter,
    toolbar: &mut CommandChromeToolbar,
    floating: &mut FloatingCommandToolbar,
    search: &mut CommandChromeSearchStrip,
) -> Result<(), CommandChromeScriptError> {
    let mut sequence = SearchSequence::new(context, frames, adapter, toolbar, floating, search);
    sequence.enter_query()?;
    sequence.synchronize_search()?;
    sequence.toggle_controls(&["match-case", "whole-word"])?;
    sequence.enter_replacement()?;
    sequence.toggle_controls(&["replace-one", "replace-all", "use-regex"])?;
    sequence.close_search()?;
    sequence.show_controlled_floating()
}
