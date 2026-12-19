use super::{
    CommandChromeScriptError, CommandChromeScriptFrame, CommandChromeSearchStrip,
    CommandChromeToolbar, EguiCommandChromeAdapter, FRAME_HEIGHT, FRAME_WIDTH,
    FloatingCommandToolbar, UiRect, show_command_chrome,
};

pub(in super::super) fn push(
    frames: &mut Vec<CommandChromeScriptFrame>,
    context: &egui::Context,
    adapter: &mut EguiCommandChromeAdapter,
    toolbar: &mut CommandChromeToolbar,
    floating: &mut FloatingCommandToolbar,
    search: &mut CommandChromeSearchStrip,
    events: Vec<egui::Event>,
) -> Result<(), CommandChromeScriptError> {
    frames.push(run_frame(
        context, adapter, toolbar, floating, search, events,
    )?);
    Ok(())
}

pub(in super::super) fn push_events(
    context: &egui::Context,
    frames: &mut Vec<CommandChromeScriptFrame>,
    adapter: &mut EguiCommandChromeAdapter,
    toolbar: &mut CommandChromeToolbar,
    floating: &mut FloatingCommandToolbar,
    search: &mut CommandChromeSearchStrip,
    events: Vec<egui::Event>,
) -> Result<(), CommandChromeScriptError> {
    push(frames, context, adapter, toolbar, floating, search, events)
}

pub(in super::super) fn toolbar_action(
    frames: &[CommandChromeScriptFrame],
    id: &str,
) -> Result<UiRect, CommandChromeScriptError> {
    last(frames)?
        .toolbar
        .record
        .actions
        .iter()
        .find(|action| action.action_id == id)
        .map(|action| action.bounds)
        .ok_or_else(|| {
            CommandChromeScriptError::message(format!(
                "toolbar action `{id}` did not expose bounds"
            ))
        })
}

pub(in super::super) fn toolbar_secondary(
    frames: &[CommandChromeScriptFrame],
    id: &str,
) -> Result<UiRect, CommandChromeScriptError> {
    last(frames)?
        .toolbar
        .record
        .actions
        .iter()
        .find(|action| action.action_id == id)
        .and_then(|action| action.secondary_trigger_bounds)
        .ok_or_else(|| {
            CommandChromeScriptError::message(format!(
                "split action `{id}` did not expose secondary bounds"
            ))
        })
}

pub(in super::super) fn query_bounds(
    frames: &[CommandChromeScriptFrame],
) -> Result<UiRect, CommandChromeScriptError> {
    Ok(last(frames)?.search.record.query.frame.content_bounds)
}

pub(in super::super) fn replace_bounds(
    frames: &[CommandChromeScriptFrame],
) -> Result<UiRect, CommandChromeScriptError> {
    match last(frames)?.search.record.replace.as_ref() {
        Some(record) => Ok(record.frame.content_bounds),
        None => Err(CommandChromeScriptError::message(
            "replace input did not expose bounds",
        )),
    }
}

pub(in super::super) fn click_events(position: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

pub(in super::super) fn run_frame(
    context: &egui::Context,
    adapter: &mut EguiCommandChromeAdapter,
    toolbar: &mut CommandChromeToolbar,
    floating: &mut FloatingCommandToolbar,
    search: &mut CommandChromeSearchStrip,
    events: Vec<egui::Event>,
) -> Result<CommandChromeScriptFrame, CommandChromeScriptError> {
    let mut result = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(FRAME_WIDTH, FRAME_HEIGHT),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| result = Some(show_command_chrome(ui, adapter, toolbar, floating, search)),
    );
    full_output.textures_delta.clear();
    let result = result.ok_or(CommandChromeScriptError::message(
        "egui did not execute the scripted command-chrome closure",
    ));
    let result = result?;
    let surface_frame = match result {
        Ok(frame) => frame,
        Err(error) => return Err(CommandChromeScriptError::message(error.to_string())),
    };
    let mut accesskit_labels: Vec<String> = full_output
        .platform_output
        .accesskit_update
        .into_iter()
        .flat_map(|update| update.nodes)
        .flat_map(|(_, node)| {
            [node.label(), node.placeholder()]
                .into_iter()
                .flatten()
                .map(ToOwned::to_owned)
                .collect::<Vec<_>>()
        })
        .collect();
    accesskit_labels.sort();
    accesskit_labels.dedup();
    Ok(CommandChromeScriptFrame {
        toolbar: surface_frame.toolbar,
        floating: surface_frame.floating,
        search: surface_frame.search,
        accesskit_labels,
    })
}

pub(super) fn last(
    frames: &[CommandChromeScriptFrame],
) -> Result<&CommandChromeScriptFrame, CommandChromeScriptError> {
    frames
        .last()
        .ok_or_else(|| CommandChromeScriptError::message("script has no frame"))
}
