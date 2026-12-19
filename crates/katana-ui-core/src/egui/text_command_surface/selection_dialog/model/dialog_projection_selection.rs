use super::{
    KucDialogControls, KucDialogTarget, SearchModePresentation, SearchResultRow,
    SelectionDialogProjection, SelectionDialogProjectionError, SelectionDialogProjectionLease,
    UnicodeSegmentation,
};

impl KucDialogTarget {
    #[must_use]
    pub fn from_opaque_bytes(value: impl Into<Vec<u8>>) -> Self {
        Self(value.into())
    }

    pub(in super::super) fn interaction_key(&self) -> String {
        format!("{:016x}", egui::Id::unique(self).value())
    }
}

impl std::fmt::Debug for KucDialogTarget {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("KucDialogTarget(..)")
    }
}

impl SelectionDialogProjectionLease {
    pub fn new(
        revision: u64,
        title: impl Into<String>,
        controls: KucDialogControls,
        projection: SelectionDialogProjection,
    ) -> Result<Self, SelectionDialogProjectionError> {
        validate(&projection)?;
        Ok(Self {
            revision,
            title: title.into(),
            controls,
            open: true,
            disabled: false,
            readonly: false,
            projection,
            query_arrow_policies: std::collections::HashMap::new(),
            search_mode_presentations: std::collections::HashMap::new(),
        })
    }

    #[must_use]
    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }
    #[must_use]
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
    #[must_use]
    pub fn readonly(mut self, value: bool) -> Self {
        self.readonly = value;
        self
    }

    /// Sets localized hints, filter validity and a non-interactive history heading for one mode.
    pub fn search_mode_presentation(
        mut self,
        mode: KucDialogTarget,
        presentation: SearchModePresentation,
    ) -> Result<Self, SelectionDialogProjectionError> {
        if !matches!(&self.projection, SelectionDialogProjection::Search(search) if search.modes.iter().any(|item| item.target == mode))
        {
            return Err(SelectionDialogProjectionError::MissingMode);
        }
        self.search_mode_presentations.insert(mode, presentation);
        Ok(self)
    }

    pub(crate) fn search_mode_presentation_for(
        &self,
        mode: &KucDialogTarget,
    ) -> SearchModePresentation {
        self.search_mode_presentations
            .get(mode)
            .cloned()
            .unwrap_or_default()
    }
}

impl std::fmt::Display for SelectionDialogProjectionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "selection dialog projection rejected: {self:?}")
    }
}

impl std::error::Error for SelectionDialogProjectionError {}

pub(super) fn unique<'a>(
    targets: impl Iterator<Item = &'a KucDialogTarget>,
) -> Result<(), SelectionDialogProjectionError> {
    let mut seen = std::collections::HashSet::new();
    for target in targets {
        if !seen.insert(target) {
            return Err(SelectionDialogProjectionError::DuplicateTarget);
        }
    }
    Ok(())
}

pub(super) fn validate(
    projection: &SelectionDialogProjection,
) -> Result<(), SelectionDialogProjectionError> {
    match projection {
        SelectionDialogProjection::File(files) => {
            unique(files.items.iter().map(|item| &item.target))
        }
        SelectionDialogProjection::Search(search) => {
            unique(search.modes.iter().map(|mode| &mode.target))?;
            if !search
                .modes
                .iter()
                .any(|mode| mode.target == search.active_mode)
            {
                return Err(SelectionDialogProjectionError::MissingMode);
            }
            for mode in &search.modes {
                unique(mode.options.iter().map(|item| &item.target))?;
                unique(mode.history.iter().map(|item| &item.target))?;
                unique(mode.results.iter().map(|item| &item.target))?;
                for row in mode.history.iter().chain(&mode.results) {
                    validate_row(row)?;
                }
            }
            Ok(())
        }
    }
}

pub(super) fn validate_row(row: &SearchResultRow) -> Result<(), SelectionDialogProjectionError> {
    let text = row.snippet.as_deref().unwrap_or(&row.label);
    let boundaries = text
        .grapheme_indices(true)
        .map(|(offset, _)| offset)
        .chain(std::iter::once(text.len()))
        .collect::<std::collections::HashSet<_>>();
    for &(start, end) in &row.highlights {
        if start > end || !boundaries.contains(&start) || !boundaries.contains(&end) {
            return Err(SelectionDialogProjectionError::InvalidHighlight);
        }
    }
    Ok(())
}
