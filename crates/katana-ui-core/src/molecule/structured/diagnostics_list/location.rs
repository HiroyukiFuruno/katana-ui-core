use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticLocation {
    /// Display label, also used for grouping when no explicit key is set.
    pub file: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_group_key: Option<String>,
    pub line: u32,
    pub column: u32,
}

impl DiagnosticLocation {
    #[must_use]
    pub fn new(file: impl Into<String>, line: u32, column: u32) -> Self {
        Self {
            file: file.into(),
            file_group_key: None,
            line,
            column,
        }
    }

    /// Groups locations by opaque identity. Use the same display label for a given key.
    #[must_use]
    pub fn file_group_key(mut self, key: impl Into<String>) -> Self {
        self.file_group_key = Some(key.into());
        self
    }
}
