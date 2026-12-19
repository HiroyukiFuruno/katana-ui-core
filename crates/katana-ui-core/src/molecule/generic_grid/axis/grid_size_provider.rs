use super::{GridAxisConfig, GridTrackSizeProvider, MIN_TRACK_SIZE, variable_offset_with_hidden};

impl Default for GridTrackSizeProvider {
    fn default() -> Self {
        Self::fixed(MIN_TRACK_SIZE)
    }
}

impl GridTrackSizeProvider {
    #[must_use]
    pub const fn fixed(size: u32) -> Self {
        Self::Fixed { size }
    }

    #[must_use]
    pub fn variable(sizes: Vec<u32>, fallback_size: u32) -> Self {
        Self::Variable {
            sizes,
            fallback_size,
        }
    }

    #[must_use]
    pub fn variable_with_hidden(
        sizes: Vec<u32>,
        fallback_size: u32,
        mut hidden_indices: Vec<usize>,
    ) -> Self {
        hidden_indices.sort_unstable();
        hidden_indices.dedup();
        Self::VariableWithHidden {
            sizes,
            fallback_size,
            hidden_indices,
        }
    }

    #[must_use]
    pub fn is_hidden(&self, index: usize) -> bool {
        match self {
            Self::VariableWithHidden {
                sizes,
                hidden_indices,
                ..
            } => index < sizes.len() && hidden_indices.contains(&index),
            Self::Fixed { .. } | Self::Variable { .. } => false,
        }
    }

    #[must_use]
    pub fn track_size(&self, index: usize) -> u32 {
        match self {
            Self::Fixed { size } => normalized_size(*size),
            Self::Variable {
                sizes,
                fallback_size,
            } => sizes
                .get(index)
                .copied()
                .map(normalized_size)
                .unwrap_or_else(|| normalized_size(*fallback_size)),
            Self::VariableWithHidden {
                sizes,
                fallback_size,
                hidden_indices,
            } => {
                if hidden_indices.contains(&index) {
                    0
                } else {
                    sizes
                        .get(index)
                        .copied()
                        .map(normalized_size)
                        .unwrap_or_else(|| normalized_size(*fallback_size))
                }
            }
        }
    }

    #[must_use]
    pub fn track_offset(&self, index: usize) -> u32 {
        match self {
            Self::Fixed { size } => normalized_size(*size).saturating_mul(usize_to_u32(index)),
            Self::Variable {
                sizes,
                fallback_size,
            } => variable_offset(sizes, *fallback_size, index),
            Self::VariableWithHidden {
                sizes,
                fallback_size,
                hidden_indices,
            } => variable_offset_with_hidden(sizes, *fallback_size, hidden_indices, index),
        }
    }
}

impl GridAxisConfig {
    #[must_use]
    pub const fn new(
        total_count: usize,
        track_sizes: GridTrackSizeProvider,
        viewport_extent: u32,
    ) -> Self {
        Self {
            total_count,
            track_sizes,
            viewport_extent,
            scroll_offset: 0,
            overscan: 0,
            frozen_count: 0,
        }
    }

    #[must_use]
    pub const fn scroll_offset(mut self, value: u32) -> Self {
        self.scroll_offset = value;
        self
    }

    #[must_use]
    pub const fn overscan(mut self, value: usize) -> Self {
        self.overscan = value;
        self
    }

    #[must_use]
    pub const fn frozen_count(mut self, value: usize) -> Self {
        self.frozen_count = value;
        self
    }
}

pub(super) fn variable_offset(sizes: &[u32], fallback_size: u32, index: usize) -> u32 {
    let explicit_count = sizes.len().min(index);
    let explicit_extent = sizes
        .iter()
        .take(explicit_count)
        .fold(0_u32, |total, size| {
            total.saturating_add(normalized_size(*size))
        });
    explicit_extent.saturating_add(
        normalized_size(fallback_size)
            .saturating_mul(usize_to_u32(index.saturating_sub(explicit_count))),
    )
}

pub(super) const fn normalized_size(size: u32) -> u32 {
    if size == 0 { MIN_TRACK_SIZE } else { size }
}

pub(super) fn usize_to_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
