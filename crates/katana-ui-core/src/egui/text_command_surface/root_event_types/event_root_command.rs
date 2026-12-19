use super::*;

impl KucRootEventBatchContext {
    #[must_use]
    pub fn root_identity(&self) -> &str {
        &self.root_identity
    }

    #[must_use]
    pub const fn state_revision(&self) -> u64 {
        self.state_revision
    }

    #[must_use]
    pub fn correlation_fingerprint(&self) -> &str {
        &self.correlation_fingerprint
    }

    #[must_use]
    pub const fn class_dispatches(
        &self,
    ) -> &[EguiTextCommandSurfaceRootEventClassDispatch; ROOT_EVENT_CHILD_CLASS_COUNT] {
        &self.class_dispatches
    }

    #[must_use]
    pub fn text_events(&self) -> &[TextSurfaceEvent] {
        &self.text_events
    }

    #[must_use]
    pub fn toolbar_events(&self) -> &[CommandChromeToolbarEvent] {
        &self.toolbar_events
    }

    #[must_use]
    pub fn floating_events(&self) -> &[FloatingCommandToolbarEvent] {
        &self.floating_events
    }

    #[must_use]
    pub fn search_events(&self) -> &[CommandChromeSearchEvent] {
        &self.search_events
    }

    #[must_use]
    pub fn context_menu_events(&self) -> &[crate::molecule::selection::ContextMenuEvent] {
        &self.context_menu_events
    }
}

impl EguiTextCommandSurfaceRootEventForwardingReceipt {
    #[must_use]
    pub fn root_identity(&self) -> &str {
        &self.root_identity
    }

    #[must_use]
    pub const fn state_revision(&self) -> u64 {
        self.state_revision
    }

    #[must_use]
    pub fn correlation_fingerprint(&self) -> &str {
        &self.correlation_fingerprint
    }

    #[must_use]
    pub fn event_batch_fingerprint(&self) -> &str {
        &self.event_batch_fingerprint
    }

    #[must_use]
    pub const fn consumed_once(&self) -> bool {
        self.consumed_once
    }

    #[must_use]
    pub const fn event_cardinality(&self) -> usize {
        self.event_cardinality
    }
}

impl EguiTextCommandSurfaceRootEventDispatchReceipt {
    #[must_use]
    pub fn class_dispatches(&self) -> &[EguiTextCommandSurfaceRootEventClassDispatch] {
        &self.class_dispatches
    }

    #[must_use]
    pub const fn text_count(self) -> usize {
        self.class_dispatches[TEXT_CLASS_INDEX].event_count
    }

    #[must_use]
    pub const fn toolbar_count(self) -> usize {
        self.class_dispatches[TOOLBAR_CLASS_INDEX].event_count
    }

    #[must_use]
    pub const fn floating_count(self) -> usize {
        self.class_dispatches[FLOATING_CLASS_INDEX].event_count
    }

    #[must_use]
    pub const fn search_count(self) -> usize {
        self.class_dispatches[SEARCH_CLASS_INDEX].event_count
    }

    #[must_use]
    pub const fn context_menu_count(self) -> usize {
        self.class_dispatches[CONTEXT_MENU_CLASS_INDEX].event_count
    }
}
