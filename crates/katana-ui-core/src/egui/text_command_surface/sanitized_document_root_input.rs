#[path = "sanitized_document_root_input/types.rs"]
mod types;

use super::SanitizedSearchProjection;
use super::sanitized_command_projection::SanitizedCommandProjection;
use super::sanitized_context_projection::SanitizedContextMenuProjection;
use super::sanitized_document_root_style::SanitizedDocumentRootStyleKey;
use super::sanitized_tab_projection::SanitizedTabProjection;
pub use types::{SanitizedDocumentRootIdentity, SanitizedDocumentRootInput};

#[cfg(test)]
#[path = "sanitized_document_root_input_tests.rs"]
mod coverage_tests;

impl SanitizedDocumentRootInput {
    /// Creates a document input from a valid UTF-8 snapshot.
    #[must_use]
    pub fn new(
        revision: u64,
        identity: SanitizedDocumentRootIdentity,
        snapshot: impl Into<String>,
        style: SanitizedDocumentRootStyleKey,
    ) -> Self {
        Self {
            revision,
            identity,
            snapshot: snapshot.into(),
            readonly: false,
            style,
            command_projection: None,
            floating_command_projection: None,
            search_projection: None,
            context_projection: None,
            tab_projection: None,
            search_projection_fingerprint: None,
        }
    }

    #[must_use]
    pub fn with_readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    #[must_use]
    pub fn with_command_projection(
        mut self,
        command_projection: SanitizedCommandProjection,
    ) -> Self {
        self.command_projection = Some(command_projection);
        self
    }

    #[must_use]
    pub fn with_floating_command_projection(
        mut self,
        floating_command_projection: SanitizedCommandProjection,
    ) -> Self {
        self.floating_command_projection = Some(floating_command_projection);
        self
    }

    #[must_use]
    pub fn with_search_projection(mut self, search_projection: SanitizedSearchProjection) -> Self {
        self.search_projection_fingerprint = Some(search_projection.stable_fingerprint());
        self.search_projection = Some(search_projection);
        self
    }

    #[must_use]
    pub fn with_context_projection(
        mut self,
        context_projection: SanitizedContextMenuProjection,
    ) -> Self {
        self.context_projection = Some(context_projection);
        self
    }

    #[must_use]
    pub fn with_tab_projection(mut self, tab_projection: SanitizedTabProjection) -> Self {
        self.tab_projection = Some(tab_projection);
        self
    }

    pub(crate) fn same_command_projection_as(&self, other: &Self) -> bool {
        let commands_match = match (&self.command_projection, &other.command_projection) {
            (None, None) => true,
            (Some(left), Some(right)) => left.stable_fingerprint() == right.stable_fingerprint(),
            _ => false,
        };
        let floating_commands_match = match (
            &self.floating_command_projection,
            &other.floating_command_projection,
        ) {
            (None, None) => true,
            (Some(left), Some(right)) => left.stable_fingerprint() == right.stable_fingerprint(),
            _ => false,
        };
        commands_match
            && floating_commands_match
            && self.readonly == other.readonly
            && self.same_search_projection_as(other)
            && self.same_context_projection_as(other)
            && self.same_tab_projection_as(other)
    }

    pub(crate) fn same_search_projection_as(&self, other: &Self) -> bool {
        self.search_projection_fingerprint == other.search_projection_fingerprint
    }

    pub(crate) fn same_context_projection_as(&self, other: &Self) -> bool {
        match (&self.context_projection, &other.context_projection) {
            (None, None) => true,
            (Some(left), Some(right)) => left.same_as(right),
            _ => false,
        }
    }

    pub(crate) fn same_tab_projection_as(&self, other: &Self) -> bool {
        match (&self.tab_projection, &other.tab_projection) {
            (None, None) => true,
            (Some(left), Some(right)) => left.same_as(right),
            _ => false,
        }
    }
}

#[cfg(test)]
#[path = "sanitized_document_root_input/tests.rs"]
mod tests;
