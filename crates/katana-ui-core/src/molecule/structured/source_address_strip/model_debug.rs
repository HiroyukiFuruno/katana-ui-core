use super::SourceAddressStrip;
use std::fmt;

impl fmt::Debug for SourceAddressStrip {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SourceAddressStrip")
            .field("draft_present", &!self.draft.is_empty())
            .field("history_count", &self.history.len())
            .field("candidate_count", &self.candidates.len())
            .field("selected_history", &self.selected_history)
            .field("selected_candidate", &self.selected_candidate)
            .field("history_open", &self.history_open)
            .field("candidates_open", &self.candidates_open)
            .field("focused", &self.focused)
            .field("enabled", &self.enabled)
            .finish()
    }
}
