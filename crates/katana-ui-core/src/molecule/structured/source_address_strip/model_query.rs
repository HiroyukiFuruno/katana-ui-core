use super::{SourceAddressPresentation, SourceAddressStrip};

impl SourceAddressStrip {
    #[must_use]
    pub fn presentation(&self) -> &SourceAddressPresentation {
        &self.presentation
    }

    #[must_use]
    pub fn draft(&self) -> &str {
        &self.draft
    }
}
