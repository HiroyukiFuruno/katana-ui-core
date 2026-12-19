use super::{
    CommandChromeDropdown, CommandChromeDropdownItem, CommandChromeDropdownItemId,
    CommandChromeDropdownTrigger, UiIconProps,
};

impl CommandChromeDropdownItemId {
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl From<&str> for CommandChromeDropdownItemId {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for CommandChromeDropdownItemId {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl CommandChromeDropdownItem {
    #[must_use]
    pub fn new(id: impl Into<CommandChromeDropdownItemId>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            accessibility_label: None,
            tooltip: None,
            icon: None,
            disabled: false,
            selected: false,
        }
    }

    #[must_use]
    pub const fn id(&self) -> &CommandChromeDropdownItemId {
        &self.id
    }

    #[must_use]
    pub fn label_model(&self) -> &str {
        self.label.as_str()
    }

    #[must_use]
    pub const fn accessibility_label_model(&self) -> Option<&String> {
        self.accessibility_label.as_ref()
    }

    #[must_use]
    pub const fn tooltip_model(&self) -> Option<&String> {
        self.tooltip.as_ref()
    }

    #[must_use]
    pub const fn icon_model(&self) -> Option<&UiIconProps> {
        self.icon.as_ref()
    }

    #[must_use]
    pub const fn disabled_model(&self) -> bool {
        self.disabled
    }

    #[must_use]
    pub const fn selected_model(&self) -> bool {
        self.selected
    }

    #[must_use]
    pub fn accessibility_label(mut self, value: impl Into<String>) -> Self {
        self.accessibility_label = Some(value.into());
        self
    }

    #[must_use]
    pub fn tooltip(mut self, value: impl Into<String>) -> Self {
        self.tooltip = Some(value.into());
        self
    }

    #[must_use]
    pub fn icon(mut self, value: UiIconProps) -> Self {
        self.icon = Some(value);
        self
    }

    #[must_use]
    pub const fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    #[must_use]
    pub const fn selected(mut self, value: bool) -> Self {
        self.selected = value;
        self
    }
}

impl CommandChromeDropdown {
    #[must_use]
    pub const fn new(trigger: CommandChromeDropdownTrigger) -> Self {
        Self {
            trigger,
            items: Vec::new(),
        }
    }

    #[must_use]
    pub const fn trigger_model(&self) -> CommandChromeDropdownTrigger {
        self.trigger
    }

    #[must_use]
    pub fn items(&self) -> &[CommandChromeDropdownItem] {
        self.items.as_slice()
    }

    #[must_use]
    pub fn item(mut self, value: CommandChromeDropdownItem) -> Self {
        self.items.push(value);
        self
    }
}
