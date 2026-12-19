use super::{
    SourceAddressEntry, SourceAddressPresentation, SourceAddressStrip,
    SourceAddressSubmissionPolicy, fmt,
};

impl SourceAddressPresentation {
    #[must_use]
    pub fn new(
        visible: impl Into<String>,
        tooltip: impl Into<String>,
        accessibility: impl Into<String>,
    ) -> Self {
        Self {
            visible: visible.into(),
            tooltip: tooltip.into(),
            accessibility: accessibility.into(),
        }
    }

    #[must_use]
    pub fn visible(&self) -> &str {
        &self.visible
    }

    #[must_use]
    pub fn tooltip(&self) -> &str {
        &self.tooltip
    }

    #[must_use]
    pub fn accessibility(&self) -> &str {
        &self.accessibility
    }
}

impl SourceAddressEntry {
    #[must_use]
    pub fn new(presentation: SourceAddressPresentation, opaque_target: impl Into<Vec<u8>>) -> Self {
        Self {
            presentation,
            target: opaque_target.into(),
        }
    }

    #[must_use]
    pub fn presentation(&self) -> &SourceAddressPresentation {
        &self.presentation
    }

    pub(super) fn retain_target(&self) {
        let _ = self.target.as_slice();
    }
}

impl fmt::Debug for SourceAddressEntry {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SourceAddressEntry(..)")
    }
}

impl SourceAddressStrip {
    #[must_use]
    pub fn new(presentation: SourceAddressPresentation) -> Self {
        Self {
            presentation,
            draft: String::new(),
            submission_policy: SourceAddressSubmissionPolicy::AllowBlank,
            history: Vec::new(),
            candidates: Vec::new(),
            selected_history: None,
            selected_candidate: None,
            history_open: false,
            candidates_open: false,
            focused: false,
            enabled: true,
        }
    }

    /// 提出条件を設定する。
    #[must_use]
    pub const fn submission_policy(mut self, policy: SourceAddressSubmissionPolicy) -> Self {
        self.submission_policy = policy;
        self
    }

    #[must_use]
    pub const fn configured_submission_policy(&self) -> SourceAddressSubmissionPolicy {
        self.submission_policy
    }

    #[must_use]
    pub fn history(&self) -> &[SourceAddressEntry] {
        &self.history
    }

    #[must_use]
    pub const fn selected_history(&self) -> Option<usize> {
        self.selected_history
    }

    #[must_use]
    pub const fn history_open(&self) -> bool {
        self.history_open
    }

    #[must_use]
    pub const fn candidates_open(&self) -> bool {
        self.candidates_open
    }

    pub fn set_history(&mut self, history: Vec<SourceAddressEntry>) {
        self.history = history;
        self.selected_history = None;
    }

    pub(in super::super) fn accepts_submission(&self) -> bool {
        match self.submission_policy {
            SourceAddressSubmissionPolicy::AllowBlank => true,
            SourceAddressSubmissionPolicy::RequireNonBlank => !self.draft.trim().is_empty(),
        }
    }

    pub(in super::super) fn open_history(
        &mut self,
    ) -> Option<super::super::actions::SourceAddressEvent> {
        if self.history_open {
            return None;
        }
        self.history_open = true;
        self.candidates_open = false;
        Some(super::super::actions::SourceAddressEvent::HistoryOpened)
    }

    pub(in super::super) fn close_history(
        &mut self,
    ) -> Option<super::super::actions::SourceAddressEvent> {
        if !self.history_open {
            return None;
        }
        self.history_open = false;
        Some(super::super::actions::SourceAddressEvent::HistoryClosed)
    }

    pub(in super::super) fn open_candidates(
        &mut self,
    ) -> Option<super::super::actions::SourceAddressEvent> {
        if self.candidates_open {
            return None;
        }
        self.candidates_open = true;
        self.history_open = false;
        Some(super::super::actions::SourceAddressEvent::CandidatesOpened)
    }

    pub(in super::super) fn select_history(
        &mut self,
        index: usize,
    ) -> Option<super::super::actions::SourceAddressEvent> {
        let entry = self.history.get(index)?;
        entry.retain_target();
        self.draft.clone_from(&entry.presentation.visible);
        self.selected_history = Some(index);
        self.history_open = false;
        Some(super::super::actions::SourceAddressEvent::HistorySelected)
    }
}
