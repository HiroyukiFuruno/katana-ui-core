use super::{
    Cell, CommandChromeSearchEvent, EguiTextCommandSurfaceHostProjectionLease,
    FullTextCommandSurfaceScenarioError, FullTextCommandSurfaceScenarioId,
    FullTextCommandSurfaceScenarioSession, KucOpaqueHostEffectBatch, KucRootEventBatchContext, Rc,
    RefCell, ScenarioSessionState, ScenarioSessionUpdate, SearchControlStripEvent, TextAreaEvent,
    TextSurfaceEvent, scenario,
};

impl FullTextCommandSurfaceScenarioSession {
    #[must_use]
    pub fn new(id: FullTextCommandSurfaceScenarioId) -> Self {
        Self {
            id,
            state: Rc::new(RefCell::new(ScenarioSessionState::default())),
            next_revision: Cell::new(1),
            consumer_artifact: false,
        }
    }

    /// Creates the additive consumer-artifact session without extending the
    /// stable scenario ID enum.
    #[must_use]
    pub fn new_consumer_artifact() -> Self {
        Self {
            id: FullTextCommandSurfaceScenarioId::Resting,
            state: Rc::new(RefCell::new(ScenarioSessionState::default())),
            next_revision: Cell::new(1),
            consumer_artifact: true,
        }
    }

    /// Issues the initial opaque root lease.
    pub fn retain_lease(
        &self,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, FullTextCommandSurfaceScenarioError>
    {
        self.issue_lease()
    }

    /// Issues the current opaque root lease after accepted one-shot input dispatch.
    pub fn synchronize_lease(
        &self,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, FullTextCommandSurfaceScenarioError>
    {
        self.issue_lease()
    }

    /// Restores a search strip that this session previously closed.
    ///
    /// The retained session owns search visibility, so consumers do not need a
    /// parallel visible flag or child-model callback to reopen it.
    pub fn reopen_search(&self) {
        self.state.borrow_mut().search_visible = Some(true);
    }

    pub(super) fn issue_lease(
        &self,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, FullTextCommandSurfaceScenarioError>
    {
        let presentation = if self.consumer_artifact {
            self.state.borrow().consumer_artifact_presentation()
        } else {
            self.state.borrow().presentation(self.id)
        };
        let projected_text = presentation.text.value.clone();
        let revision = self.next_revision()?;
        let state = Rc::clone(&self.state);
        scenario::issue_lease_at_revision(self.id, presentation, revision, move |context| {
            let update = ScenarioSessionUpdate::from_context(&context);
            if update.is_empty() {
                return Ok(None);
            }
            let state = Rc::clone(&state);
            let projected_text = projected_text.clone();
            Ok(Some(KucOpaqueHostEffectBatch::from_handler(move || {
                state.borrow_mut().apply(update, &projected_text);
                Ok(())
            })))
        })
    }

    pub(super) fn next_revision(&self) -> Result<u64, FullTextCommandSurfaceScenarioError> {
        let revision = self.next_revision.get();
        let next = revision
            .checked_add(1)
            .ok_or(FullTextCommandSurfaceScenarioError::RevisionExhausted)?;
        self.next_revision.set(next);
        Ok(revision)
    }
}

impl ScenarioSessionUpdate {
    pub(super) fn from_context(context: &KucRootEventBatchContext) -> Self {
        let mut update = Self::default();
        for event in context.text_events() {
            match event {
                TextSurfaceEvent::TextArea(TextAreaEvent::Change(value)) => {
                    update.text = Some(value.clone());
                }
                TextSurfaceEvent::SelectionChanged {
                    selection_start,
                    selection_end,
                } => {
                    update.selection = Some((*selection_start, *selection_end));
                }
                _ => {}
            }
        }
        for event in context.search_events() {
            update.apply_search_event(event);
        }
        update
    }

    pub(super) fn apply_search_event(&mut self, event: &CommandChromeSearchEvent) {
        match event {
            CommandChromeSearchEvent::CloseRequested => self.search_visible = Some(false),
            CommandChromeSearchEvent::Strip { event } => match event {
                SearchControlStripEvent::SearchQueryChanged(value) => {
                    self.search_query = Some(value.clone());
                }
                SearchControlStripEvent::SearchOptionChanged { option, enabled } => {
                    self.search_option_changes.push((*option, *enabled));
                }
                SearchControlStripEvent::ReplaceModeChanged(value) => {
                    self.replace_mode = Some(*value);
                }
                SearchControlStripEvent::ReplaceValueChanged(value) => {
                    self.replace_value = Some(value.clone());
                }
                SearchControlStripEvent::SearchResultPositionChanged {
                    result_count,
                    active_index,
                } => {
                    self.result_position = Some((*result_count, *active_index));
                }
                SearchControlStripEvent::SearchNavigationRequested { .. }
                | SearchControlStripEvent::ReplaceRequested { .. } => {}
            },
        }
    }

    pub(super) const fn is_empty(&self) -> bool {
        self.text.is_none()
            && self.selection.is_none()
            && self.search_visible.is_none()
            && self.search_query.is_none()
            && self.search_option_changes.is_empty()
            && self.replace_mode.is_none()
            && self.replace_value.is_none()
            && self.result_position.is_none()
    }
}
