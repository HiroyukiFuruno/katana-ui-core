#[path = "sanitized_document_root_factory/finish.rs"]
mod finish;

#[path = "sanitized_document_root_factory/types.rs"]
mod types;

use super::sanitized_document_root_input::SanitizedDocumentRootInput;
use super::sanitized_document_root_process::{
    SanitizedDocumentRootProcess, SanitizedDocumentRootProcessError,
};
use super::sanitized_document_root_record::SanitizedDocumentRootRecord;
use super::sanitized_document_root_transport::{
    SanitizedDocumentRootEventForwardError, SanitizedDocumentRootEventForwarder,
    SanitizedDocumentRootEventForwardingReceipt, forward_root_events_once,
};
pub use types::{
    SanitizedDocumentRoot, SanitizedDocumentRootFactory, SanitizedDocumentRootFactoryError,
    SanitizedDocumentRootFrame,
};

impl SanitizedDocumentRootFactory {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Retains one opaque document input and its KUC-owned rendering process.
    pub fn retain(
        &self,
        input: SanitizedDocumentRootInput,
    ) -> Result<SanitizedDocumentRoot, SanitizedDocumentRootFactoryError> {
        Ok(SanitizedDocumentRoot {
            process: SanitizedDocumentRootProcess::new(input)
                .map_err(SanitizedDocumentRootFactoryError::Render)?,
        })
    }
}

impl Default for SanitizedDocumentRootFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl SanitizedDocumentRoot {
    /// Synchronizes the retained process with a complete host snapshot.
    pub fn synchronize(
        &mut self,
        input: SanitizedDocumentRootInput,
    ) -> Result<bool, SanitizedDocumentRootFactoryError> {
        self.process.synchronize(input).map_err(Into::into)
    }

    /// Renders the retained KUC root once for the caller's frame.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<SanitizedDocumentRootFrame, SanitizedDocumentRootFactoryError> {
        let output = self
            .process
            .show(ui)
            .map_err(|error| SanitizedDocumentRootFactoryError::Render(error.to_string()))?;
        self.finish_output(output)
    }
}

impl SanitizedDocumentRootFrame {
    #[must_use]
    pub const fn record(&self) -> &SanitizedDocumentRootRecord {
        &self.record
    }

    /// Forwards the frame's opaque event transport exactly once.
    pub fn forward_events_once<Forwarder>(
        &self,
        forwarder: &mut Forwarder,
    ) -> Result<
        SanitizedDocumentRootEventForwardingReceipt,
        SanitizedDocumentRootEventForwardError<Forwarder::Error>,
    >
    where
        Forwarder: SanitizedDocumentRootEventForwarder,
    {
        if self.current_generation.get() != self.generation {
            return Err(SanitizedDocumentRootEventForwardError::StaleFrame);
        }
        forward_root_events_once(
            &self.output,
            &self.tab_closed_events,
            &self.search_events,
            &self.command_events,
            &self.context_menu_events,
            forwarder,
        )
    }
}

impl std::fmt::Debug for SanitizedDocumentRootFrame {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SanitizedDocumentRootFrame")
            .field("record", &self.record)
            .finish_non_exhaustive()
    }
}

impl From<SanitizedDocumentRootProcessError> for SanitizedDocumentRootFactoryError {
    fn from(value: SanitizedDocumentRootProcessError) -> Self {
        match value {
            SanitizedDocumentRootProcessError::IdentityChanged => Self::IdentityChanged,
            SanitizedDocumentRootProcessError::StaleRevision { current, received } => {
                Self::StaleRevision { current, received }
            }
            SanitizedDocumentRootProcessError::RevisionConflict { revision } => {
                Self::RevisionConflict { revision }
            }
            SanitizedDocumentRootProcessError::Style(error) => Self::Render(error),
        }
    }
}

impl std::fmt::Display for SanitizedDocumentRootFactoryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IdentityChanged => {
                formatter.write_str("sanitized document root identity cannot change")
            }
            Self::StaleRevision { current, received } => write!(
                formatter,
                "sanitized document root revision {received} is stale; current is {current}"
            ),
            Self::RevisionConflict { revision } => {
                write!(
                    formatter,
                    "sanitized document root revision {revision} conflicts"
                )
            }
            Self::Render(error) => {
                write!(formatter, "sanitized document root render failed: {error}")
            }
            Self::SearchCapability(_) => {
                formatter.write_str("sanitized search capability rejected")
            }
            Self::CommandCapability(_) => {
                formatter.write_str("sanitized command capability rejected")
            }
            Self::ContextMenuCapability(_) => {
                formatter.write_str("sanitized context menu capability rejected")
            }
        }
    }
}

impl std::error::Error for SanitizedDocumentRootFactoryError {}

#[cfg(test)]
#[path = "sanitized_document_root_factory_test_support_tests.rs"]
mod test_support;

#[cfg(test)]
#[path = "sanitized_document_root_factory_inline_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "sanitized_document_root_factory_tests/sanitized_document_root_factory_coverage_tests.rs"]
mod coverage_tests;
