use super::{
    Digest, SanitizedSearchControlPresentation, SanitizedSearchOperationPresentation,
    SanitizedSearchProjectionBuildError, SanitizedSearchResultSummaryPresentation,
    SanitizedSearchTextPresentation, Sha256,
};

pub(super) fn hash_text(hasher: &mut Sha256, value: &str) {
    hasher.update(value.len().to_le_bytes());
    hasher.update(value.as_bytes());
}

impl SanitizedSearchTextPresentation {
    #[must_use]
    pub fn new(
        visible: impl Into<String>,
        tooltip: impl Into<String>,
        accessibility_label: impl Into<String>,
    ) -> Self {
        Self {
            visible: visible.into(),
            tooltip: tooltip.into(),
            accessibility_label: accessibility_label.into(),
        }
    }

    pub(crate) fn validate(&self) -> Result<(), SanitizedSearchProjectionBuildError> {
        if self.visible.is_empty() || self.tooltip.is_empty() || self.accessibility_label.is_empty()
        {
            return Err(SanitizedSearchProjectionBuildError::EmptyPresentationText);
        }
        Ok(())
    }

    pub(crate) fn hash_into(&self, hasher: &mut Sha256) {
        hash_text(hasher, &self.visible);
        hash_text(hasher, &self.tooltip);
        hash_text(hasher, &self.accessibility_label);
    }
}

impl std::fmt::Debug for SanitizedSearchTextPresentation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct(std::any::type_name::<Self>())
            .finish_non_exhaustive()
    }
}

impl std::fmt::Debug for SanitizedSearchResultSummaryPresentation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct(std::any::type_name::<Self>())
            .finish_non_exhaustive()
    }
}

impl SanitizedSearchControlPresentation {
    #[must_use]
    pub fn new(
        strip: SanitizedSearchTextPresentation,
        query: SanitizedSearchTextPresentation,
        replacement: SanitizedSearchTextPresentation,
        match_case: SanitizedSearchTextPresentation,
        whole_word: SanitizedSearchTextPresentation,
        regex: SanitizedSearchTextPresentation,
    ) -> Self {
        Self {
            strip,
            query,
            replacement,
            match_case,
            whole_word,
            regex,
        }
    }

    pub(crate) fn validate(&self) -> Result<(), SanitizedSearchProjectionBuildError> {
        self.strip.validate()?;
        self.query.validate()?;
        self.replacement.validate()?;
        self.match_case.validate()?;
        self.whole_word.validate()?;
        self.regex.validate()?;
        Ok(())
    }

    pub(crate) fn hash_into(&self, hasher: &mut Sha256) {
        self.strip.hash_into(hasher);
        self.query.hash_into(hasher);
        self.replacement.hash_into(hasher);
        self.match_case.hash_into(hasher);
        self.whole_word.hash_into(hasher);
        self.regex.hash_into(hasher);
    }
}

impl std::fmt::Debug for SanitizedSearchControlPresentation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct(std::any::type_name::<Self>())
            .finish_non_exhaustive()
    }
}

impl SanitizedSearchOperationPresentation {
    #[must_use]
    pub fn new(
        previous: SanitizedSearchTextPresentation,
        next: SanitizedSearchTextPresentation,
        replace: SanitizedSearchTextPresentation,
        replace_all: SanitizedSearchTextPresentation,
        close: SanitizedSearchTextPresentation,
    ) -> Self {
        Self {
            previous,
            next,
            replace,
            replace_all,
            close,
        }
    }

    pub(crate) fn validate(&self) -> Result<(), SanitizedSearchProjectionBuildError> {
        self.previous.validate()?;
        self.next.validate()?;
        self.replace.validate()?;
        self.replace_all.validate()?;
        self.close.validate()?;
        Ok(())
    }

    pub(crate) fn hash_into(&self, hasher: &mut Sha256) {
        self.previous.hash_into(hasher);
        self.next.hash_into(hasher);
        self.replace.hash_into(hasher);
        self.replace_all.hash_into(hasher);
        self.close.hash_into(hasher);
    }
}

impl std::fmt::Debug for SanitizedSearchOperationPresentation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct(std::any::type_name::<Self>())
            .finish_non_exhaustive()
    }
}
