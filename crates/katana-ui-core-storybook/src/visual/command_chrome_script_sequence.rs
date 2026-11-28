use super::super::{
    command_chrome_fixture::floating_fixture, command_chrome_surface::CommandChromeSurfaceFixture,
    command_chrome_surface::command_chrome_surface_fixture,
};
use super::command_chrome_script_frame::{
    center, click_events, floating_action, key_event, outside_target, push_events, run_frame,
    toolbar_action, toolbar_secondary,
};
use super::command_chrome_script_sequence_search::run_search_and_controlled_floating_sequence;
use super::{CommandChromeScriptError, CommandChromeScriptFrame, CommandChromeScriptResult};
use katana_ui_core::egui::command_chrome::EguiCommandChromeAdapter;
use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchStrip, CommandChromeToolbar, FloatingCommandToolbar,
};

struct ScriptSequence<'a> {
    context: &'a egui::Context,
    frames: Vec<CommandChromeScriptFrame>,
    adapter: &'a mut EguiCommandChromeAdapter,
    toolbar: &'a mut CommandChromeToolbar,
    floating: &'a mut FloatingCommandToolbar,
    search: &'a mut CommandChromeSearchStrip,
    outside_target: Option<egui::Pos2>,
}

impl<'a> ScriptSequence<'a> {
    fn new(
        context: &'a egui::Context,
        fixture: &'a mut CommandChromeSurfaceFixture,
    ) -> Result<Self, CommandChromeScriptError> {
        let initial_frame = run_frame(
            context,
            &mut fixture.adapter,
            &mut fixture.toolbar,
            &mut fixture.floating,
            &mut fixture.search,
            Vec::new(),
        )?;
        Ok(Self {
            context,
            frames: vec![initial_frame],
            adapter: &mut fixture.adapter,
            toolbar: &mut fixture.toolbar,
            floating: &mut fixture.floating,
            search: &mut fixture.search,
            outside_target: None,
        })
    }

    fn push(&mut self, events: Vec<egui::Event>) -> Result<(), CommandChromeScriptError> {
        push_events(
            self.context,
            &mut self.frames,
            self.adapter,
            self.toolbar,
            self.floating,
            self.search,
            events,
        )
    }

    fn click_floating_action(&mut self) -> Result<(), CommandChromeScriptError> {
        let target = center(floating_action(&self.frames)?);
        self.push(vec![egui::Event::PointerMoved(target)])?;
        self.click(target)
    }

    fn click_outside(&mut self) -> Result<(), CommandChromeScriptError> {
        self.click(outside_target(&self.frames)?)
    }

    fn click_toolbar_action(&mut self, id: &str) -> Result<(), CommandChromeScriptError> {
        self.click(center(toolbar_action(&self.frames, id)?))
    }

    fn prepare_secondary_navigation(&mut self) -> Result<(), CommandChromeScriptError> {
        let split = center(toolbar_secondary(&self.frames, "code-block")?);
        self.outside_target = Some(outside_target(&self.frames)?);
        self.click(split)
    }

    fn run_secondary_keys(&mut self) -> Result<(), CommandChromeScriptError> {
        for key in [
            egui::Key::ArrowDown,
            egui::Key::ArrowUp,
            egui::Key::Home,
            egui::Key::End,
            egui::Key::Space,
        ] {
            self.push(vec![key_event(key)])?;
        }
        Ok(())
    }

    fn commit_secondary(&mut self) -> Result<(), CommandChromeScriptError> {
        self.click_toolbar_secondary()?;
        self.push(vec![key_event(egui::Key::Enter)])
    }

    fn dismiss_secondary_outside(&mut self) -> Result<(), CommandChromeScriptError> {
        self.click_toolbar_secondary()?;
        let target = self.outside_target.ok_or_else(|| {
            CommandChromeScriptError::message("secondary navigation did not retain outside target")
        })?;
        self.click(target)
    }

    fn dismiss_secondary_escape(&mut self) -> Result<(), CommandChromeScriptError> {
        self.click_toolbar_secondary()?;
        self.push(vec![key_event(egui::Key::Escape)])
    }

    fn reset_floating_and_dismiss(&mut self) -> Result<(), CommandChromeScriptError> {
        *self.floating = floating_fixture();
        self.push(Vec::new())?;
        self.push(vec![key_event(egui::Key::Escape)])
    }

    fn run_search_stage(&mut self) -> Result<(), CommandChromeScriptError> {
        run_search_and_controlled_floating_sequence(
            self.context,
            &mut self.frames,
            self.adapter,
            self.toolbar,
            self.floating,
            self.search,
        )
    }

    fn into_result(self) -> CommandChromeScriptResult {
        CommandChromeScriptResult {
            frames: self.frames,
        }
    }

    fn click(&mut self, target: egui::Pos2) -> Result<(), CommandChromeScriptError> {
        self.push(click_events(target))
    }

    fn click_toolbar_secondary(&mut self) -> Result<(), CommandChromeScriptError> {
        self.click(center(toolbar_secondary(&self.frames, "code-block")?))
    }
}

pub(super) fn run_scripted_sequence() -> Result<CommandChromeScriptResult, CommandChromeScriptError>
{
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut fixture = command_chrome_surface_fixture(true);
    let mut sequence = ScriptSequence::new(&context, &mut fixture)?;

    sequence.click_floating_action()?;
    sequence.click_outside()?;
    sequence.click_toolbar_action("disabled")?;
    sequence.click_toolbar_action("inline-bold")?;
    sequence.prepare_secondary_navigation()?;
    sequence.run_secondary_keys()?;
    sequence.commit_secondary()?;
    sequence.dismiss_secondary_outside()?;
    sequence.dismiss_secondary_escape()?;
    sequence.reset_floating_and_dismiss()?;
    sequence.run_search_stage()?;

    Ok(sequence.into_result())
}

#[cfg(test)]
#[path = "command_chrome_script_sequence_tests.rs"]
mod command_chrome_script_sequence_tests;
