use super::{
    DRAG_CANCEL_REASON_KEYBOARD_ESCAPE, DragData, DragEvent, DropEffect, EventSink, HostHandle,
    ImeInputKind, ImeRequest, ImeRequestPhase, NATIVE_DND_ESCAPE_HATCH_TAGS, NativeDragDropBridge,
    UiEvent, UiNodeId, WindowCommand, WindowControlButtonGroupEvent, WindowControlDispatchRequest,
    WindowControlKind, WindowId,
};

impl EventSink {
    #[must_use]
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    pub fn emit(&mut self, event: UiEvent) {
        self.events.push(event);
    }

    #[must_use]
    pub fn events(&self) -> &[UiEvent] {
        &self.events
    }
}

impl Default for EventSink {
    fn default() -> Self {
        Self::new()
    }
}

impl HostHandle {
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }

    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }
}

impl ImeRequest {
    #[must_use]
    pub fn multiline(
        target: UiNodeId,
        phase: ImeRequestPhase,
        preedit: impl Into<String>,
        caret: usize,
    ) -> Self {
        Self {
            target,
            input_kind: ImeInputKind::Multiline,
            phase,
            preedit: preedit.into(),
            commit_text: String::new(),
            caret,
        }
    }

    #[must_use]
    pub fn multiline_commit(
        target: UiNodeId,
        commit_text: impl Into<String>,
        caret: usize,
    ) -> Self {
        Self {
            target,
            input_kind: ImeInputKind::Multiline,
            phase: ImeRequestPhase::Commit,
            preedit: String::new(),
            commit_text: commit_text.into(),
            caret,
        }
    }
}

impl WindowControlDispatchRequest {
    #[must_use]
    pub const fn new(window_id: WindowId, control: WindowControlKind) -> Self {
        Self { window_id, control }
    }

    #[must_use]
    pub fn from_event(event: WindowControlButtonGroupEvent, window_id: WindowId) -> Option<Self> {
        match event {
            WindowControlButtonGroupEvent::ControlPressed { which } => {
                Some(Self::new(window_id, which))
            }
            WindowControlButtonGroupEvent::VisibilityChanged { .. }
            | WindowControlButtonGroupEvent::FullscreenChanged { .. } => None,
        }
    }

    #[must_use]
    pub fn command(&self) -> WindowCommand {
        match self.control {
            WindowControlKind::Close => WindowCommand::Close {
                window_id: self.window_id.clone(),
            },
            WindowControlKind::Minimize => WindowCommand::Minimize {
                window_id: self.window_id.clone(),
            },
            WindowControlKind::Maximize => WindowCommand::Maximize {
                window_id: self.window_id.clone(),
            },
            WindowControlKind::Restore => WindowCommand::Restore {
                window_id: self.window_id.clone(),
            },
        }
    }
}

impl NativeDragDropBridge {
    #[must_use]
    pub fn is_native_tag(tag: &str) -> bool {
        NATIVE_DND_ESCAPE_HATCH_TAGS.contains(&tag)
    }

    #[must_use]
    pub fn drag_start(source: UiNodeId, data: DragData) -> UiEvent {
        UiEvent::Drag(DragEvent::DragStart { source, data })
    }

    #[must_use]
    pub fn drop(target: UiNodeId, data: DragData, effect: DropEffect) -> UiEvent {
        UiEvent::Drag(DragEvent::Drop {
            target,
            data,
            effect,
        })
    }

    #[must_use]
    pub fn cancel(source: UiNodeId) -> Vec<UiEvent> {
        vec![
            UiEvent::Drag(DragEvent::DragCancel {
                source: source.clone(),
                reason: DRAG_CANCEL_REASON_KEYBOARD_ESCAPE.to_string(),
            }),
            UiEvent::Drag(DragEvent::DragEnd {
                source,
                committed: false,
            }),
        ]
    }
}
