use super::types::SanitizedSearchProjectionBuildError;

use sha2::{Digest, Sha256};

#[derive(Clone, PartialEq, Eq)]
pub struct SanitizedSearchTextPresentation {
    pub(crate) visible: String,
    pub(crate) tooltip: String,
    pub(crate) accessibility_label: String,
}

#[derive(Clone, PartialEq, Eq)]
pub struct SanitizedSearchResultSummaryPresentation {
    pub(crate) empty: String,
    pub(crate) zero_results: String,
    pub(crate) single_result: String,
    pub(crate) indexed_result: String,
    pub(crate) count_results: String,
}

impl SanitizedSearchResultSummaryPresentation {
    #[must_use]
    pub fn new(
        empty: impl Into<String>,
        zero_results: impl Into<String>,
        single_result: impl Into<String>,
        indexed_result: impl Into<String>,
        count_results: impl Into<String>,
    ) -> Self {
        Self {
            empty: empty.into(),
            zero_results: zero_results.into(),
            single_result: single_result.into(),
            indexed_result: indexed_result.into(),
            count_results: count_results.into(),
        }
    }

    pub(crate) fn validate(&self) -> Result<(), SanitizedSearchProjectionBuildError> {
        if self.empty.is_empty()
            || self.zero_results.is_empty()
            || self.single_result.is_empty()
            || self.indexed_result.is_empty()
            || self.count_results.is_empty()
        {
            return Err(SanitizedSearchProjectionBuildError::EmptyPresentationText);
        }
        Ok(())
    }

    pub(crate) fn hash_into(&self, hasher: &mut Sha256) {
        hash_text(hasher, &self.empty);
        hash_text(hasher, &self.zero_results);
        hash_text(hasher, &self.single_result);
        hash_text(hasher, &self.indexed_result);
        hash_text(hasher, &self.count_results);
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct SanitizedSearchControlPresentation {
    pub(crate) strip: SanitizedSearchTextPresentation,
    pub(crate) query: SanitizedSearchTextPresentation,
    pub(crate) replacement: SanitizedSearchTextPresentation,
    pub(crate) match_case: SanitizedSearchTextPresentation,
    pub(crate) whole_word: SanitizedSearchTextPresentation,
    pub(crate) regex: SanitizedSearchTextPresentation,
}

#[derive(Clone, PartialEq, Eq)]
pub struct SanitizedSearchOperationPresentation {
    pub(crate) previous: SanitizedSearchTextPresentation,
    pub(crate) next: SanitizedSearchTextPresentation,
    pub(crate) replace: SanitizedSearchTextPresentation,
    pub(crate) replace_all: SanitizedSearchTextPresentation,
    pub(crate) close: SanitizedSearchTextPresentation,
}

mod unavailable;

pub use unavailable::*;

#[path = "presentation/presentation_sanitized_search.rs"]
mod presentation_sanitized_search;
use presentation_sanitized_search::hash_text;
