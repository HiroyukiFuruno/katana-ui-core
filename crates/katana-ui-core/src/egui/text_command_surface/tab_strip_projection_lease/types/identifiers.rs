/// An opaque capability target for one projected tab.
#[derive(Clone, PartialEq, Eq)]
pub struct TabStripTabTarget {
    pub(crate) payload: Box<[u8]>,
}

/// An opaque capability target for one projected group.
#[derive(Clone, PartialEq, Eq)]
pub struct TabStripGroupTarget {
    pub(crate) payload: Box<[u8]>,
}

/// An opaque host-issued swatch choice. It never carries a color value.
#[derive(Clone, PartialEq, Eq)]
pub struct TabStripSwatchTarget {
    pub(crate) payload: Box<[u8]>,
}

/// Localized text retained by KUC for presentation only.
#[derive(Clone, PartialEq, Eq)]
pub struct TabStripText {
    pub(crate) value: String,
}
