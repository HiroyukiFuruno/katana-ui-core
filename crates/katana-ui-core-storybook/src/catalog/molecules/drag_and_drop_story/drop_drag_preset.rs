use super::{
    ComponentAction, DRAG_AND_DROP_PRESET_COUNT, DragAndDropEvent, DragAndDropHarness,
    DragAndDropOutcome, DragAndDropPreset, DropPolicy, StoryCatalog, StoryExample, UiAction,
    UiCallbackLog, UiStateId, atom, attachment_drop_preset, keyboard_drag_preset, log, molecule,
    reorder_list_preset, tab_reorder_preset,
};

pub(in super::super) fn story() -> StoryExample {
    let mut harness = DragAndDropHarness::new();
    let logs = drag_and_drop_presets()
        .iter()
        .flat_map(|preset| harness.apply_preset(preset))
        .collect();
    let root = drag_and_drop_presets()
        .iter()
        .fold(molecule::List::new("DragAndDrop"), |root, preset| {
            root.child(atom::Badge::new(preset.preview_label()))
        });
    StoryCatalog::interactive_story("drag-and-drop", root, logs)
}

impl DragAndDropHarness {
    pub(super) fn new() -> Self {
        Self {
            source: atom::Badge::new("drag source"),
            target: atom::Badge::new("drop target"),
        }
    }

    pub(super) fn apply_preset(&mut self, preset: &DragAndDropPreset) -> Vec<UiCallbackLog> {
        let mut logs = Vec::new();
        logs.extend(self.apply_action(UiAction::dragging(self.source.state_id().clone(), true)));
        logs.push(preset.event_log(
            self.source.state_id(),
            "drag_source_started",
            DragAndDropEvent::DragStart,
        ));
        logs.extend(self.apply_action(UiAction::hover(
            self.target.state_id().clone(),
            preset.target_enabled,
        )));
        logs.push(preset.event_log(
            self.target.state_id(),
            "drop_target_entered",
            DragAndDropEvent::DragEnter,
        ));
        logs.push(preset.commit_or_cancel_log(self.target.state_id()));
        logs.extend(self.apply_action(UiAction::dragging(self.source.state_id().clone(), false)));
        logs
    }

    pub(super) fn apply_action(&mut self, action: UiAction) -> Vec<UiCallbackLog> {
        if action.target() == self.source.state_id() {
            return self.source.apply_action(&action).callback_log;
        }
        self.target.apply_action(&action).callback_log
    }
}

pub(super) fn drag_and_drop_presets() -> [DragAndDropPreset; DRAG_AND_DROP_PRESET_COUNT] {
    [
        reorder_list_preset(),
        file_drop_preset(),
        tab_reorder_preset(),
        attachment_drop_preset(),
        keyboard_drag_preset(),
    ]
}

pub(super) fn file_drop_preset() -> DragAndDropPreset {
    DragAndDropPreset {
        name: "file drop",
        payload: "os/file-list:3 files",
        target: "drop-zone:imports",
        policy: DropPolicy::CopyOutline,
        autoscroll: "off",
        keyboard_draggable: false,
        target_enabled: true,
        outcome: DragAndDropOutcome::Drop("file_drop_accept"),
    }
}

impl DragAndDropPreset {
    pub(super) fn preview_label(&self) -> String {
        format!(
            "preset={} payload={} target={} accept={} autoscroll={} keyboard_draggable={} target_enabled={} events={}",
            self.name,
            self.payload,
            self.target,
            self.policy.label(),
            self.autoscroll,
            self.keyboard_draggable,
            self.target_enabled,
            self.outcome.event_sequence()
        )
    }

    pub(super) fn event_log(
        &self,
        target: &UiStateId,
        action: &'static str,
        event: DragAndDropEvent,
    ) -> UiCallbackLog {
        log(
            target,
            action,
            self.before_state(),
            format!(
                "event={} preset={} payload={} target={} target_enabled={} accept={}",
                event.name(),
                self.name,
                self.payload,
                self.target,
                self.target_enabled,
                self.policy.label()
            ),
        )
    }

    pub(super) fn commit_or_cancel_log(&self, target: &UiStateId) -> UiCallbackLog {
        log(
            target,
            self.outcome.action(),
            self.before_state(),
            format!(
                "event={} events={} preset={} payload={} target={} accept={} autoscroll={} keyboard_draggable={} target_enabled={} committed={}",
                self.outcome.final_event().name(),
                self.outcome.event_sequence(),
                self.name,
                self.payload,
                self.target,
                self.policy.label(),
                self.autoscroll,
                self.keyboard_draggable,
                self.target_enabled,
                self.outcome.committed()
            ),
        )
    }

    pub(super) fn before_state(&self) -> String {
        format!(
            "preset={} accept=pending autoscroll={} keyboard_draggable={} target_enabled={}",
            self.name, self.autoscroll, self.keyboard_draggable, self.target_enabled
        )
    }
}

impl DragAndDropEvent {
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::DragStart => "DragStart",
            Self::DragEnter => "DragEnter",
            Self::Drop => "Drop",
            Self::DragCancel => "DragCancel",
        }
    }
}
