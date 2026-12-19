use super::{TabStripMenuEntry, TabStripMenuOperation, TabStripText};

impl TabStripMenuEntry {
    #[must_use]
    pub fn action(
        label: TabStripText,
        accessibility_label: TabStripText,
        operation: TabStripMenuOperation,
    ) -> Self {
        Self {
            label,
            accessibility_label,
            separator: false,
            enabled: true,
            checked: false,
            operation: Some(operation),
            children: Vec::new(),
        }
    }

    #[must_use]
    pub fn submenu(label: TabStripText, accessibility_label: TabStripText) -> Self {
        Self {
            label,
            accessibility_label,
            separator: false,
            enabled: true,
            checked: false,
            operation: None,
            children: Vec::new(),
        }
    }

    /// A host-projected visual separation with no route, target, or action.
    #[must_use]
    pub fn separator() -> Self {
        Self {
            label: TabStripText::new(""),
            accessibility_label: TabStripText::new(""),
            separator: true,
            enabled: false,
            checked: false,
            operation: None,
            children: Vec::new(),
        }
    }

    #[must_use]
    pub const fn enabled(mut self, value: bool) -> Self {
        self.enabled = value;
        self
    }

    #[must_use]
    pub const fn checked(mut self, value: bool) -> Self {
        self.checked = value;
        self
    }

    #[must_use]
    pub fn child(mut self, value: Self) -> Self {
        self.children.push(value);
        self
    }
}

impl std::fmt::Debug for TabStripMenuEntry {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = self.label.value.len();
        let _ = self.accessibility_label.value.len();
        let _ = self.operation.as_ref();
        formatter.write_str("TabStripMenuEntry(..)")
    }
}
