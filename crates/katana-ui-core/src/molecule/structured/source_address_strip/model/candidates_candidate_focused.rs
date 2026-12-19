use super::{SourceAddressEntry, SourceAddressStrip};

impl SourceAddressStrip {
    #[must_use]
    pub fn candidates(&self) -> &[SourceAddressEntry] {
        &self.candidates
    }

    #[must_use]
    pub const fn selected_candidate(&self) -> Option<usize> {
        self.selected_candidate
    }

    #[must_use]
    pub const fn focused(&self) -> bool {
        self.focused
    }

    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_candidates(&mut self, candidates: Vec<SourceAddressEntry>) {
        self.candidates = candidates;
        self.selected_candidate = None;
    }

    pub fn apply_action(
        &mut self,
        action: super::super::actions::SourceAddressAction,
    ) -> Option<super::super::actions::SourceAddressEvent> {
        super::super::actions::apply(self, action)
    }

    pub(in super::super) fn set_draft(
        &mut self,
        draft: String,
    ) -> Option<super::super::actions::SourceAddressEvent> {
        if self.draft == draft {
            return None;
        }
        self.draft = draft;
        Some(super::super::actions::SourceAddressEvent::DraftChanged)
    }

    pub(in super::super) fn set_enabled(
        &mut self,
        enabled: bool,
    ) -> Option<super::super::actions::SourceAddressEvent> {
        if self.enabled == enabled {
            return None;
        }
        self.enabled = enabled;
        if !enabled {
            self.focused = false;
            self.history_open = false;
            self.candidates_open = false;
        }
        Some(super::super::actions::SourceAddressEvent::EnabledChanged)
    }

    pub(in super::super) fn set_focused(
        &mut self,
        focused: bool,
    ) -> Option<super::super::actions::SourceAddressEvent> {
        if self.focused == focused {
            return None;
        }
        self.focused = focused;
        Some(if focused {
            super::super::actions::SourceAddressEvent::Focused
        } else {
            super::super::actions::SourceAddressEvent::Blurred
        })
    }

    pub(in super::super) fn close_candidates(
        &mut self,
    ) -> Option<super::super::actions::SourceAddressEvent> {
        if !self.candidates_open {
            return None;
        }
        self.candidates_open = false;
        Some(super::super::actions::SourceAddressEvent::CandidatesClosed)
    }

    pub(in super::super) fn select_candidate(
        &mut self,
        index: usize,
    ) -> Option<super::super::actions::SourceAddressEvent> {
        let entry = self.candidates.get(index)?;
        entry.retain_target();
        self.draft.clone_from(&entry.presentation.visible);
        self.selected_candidate = Some(index);
        self.candidates_open = false;
        Some(super::super::actions::SourceAddressEvent::CandidateSelected)
    }
}
