use super::{
    CHIP_SEQUENCE, Chip, ChipEvent, ChipSize, ChipTone, ChipVariant, Ordering, UiInteractionState,
    UiStateId,
};

impl Chip {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            state_id: next_chip_state_id(),
            leading_icon: None,
            trailing_icon: None,
            tone: ChipTone::Neutral,
            variant: ChipVariant::Soft,
            size: ChipSize::Default,
            interactive: false,
            selected: false,
            disabled: false,
            dismissible: false,
            accessibility_label: String::new(),
            focused: false,
            callback_log: Vec::new(),
        }
    }

    #[must_use]
    pub fn leading_icon(mut self, value: impl Into<String>) -> Self {
        self.leading_icon = Some(value.into());
        self
    }

    #[must_use]
    pub fn trailing_icon(mut self, value: impl Into<String>) -> Self {
        self.trailing_icon = Some(value.into());
        self
    }

    #[must_use]
    pub fn tone(mut self, value: ChipTone) -> Self {
        self.tone = value;
        self
    }

    #[must_use]
    pub fn variant(mut self, value: ChipVariant) -> Self {
        self.variant = value;
        self
    }

    #[must_use]
    pub fn size(mut self, value: ChipSize) -> Self {
        self.size = value;
        self
    }

    #[must_use]
    pub fn interactive(mut self, value: bool) -> Self {
        self.interactive = value;
        self
    }

    #[must_use]
    pub fn selected(mut self, value: bool) -> Self {
        self.selected = value;
        self
    }

    #[must_use]
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    #[must_use]
    pub fn dismissible(mut self, value: bool) -> Self {
        self.dismissible = value;
        self
    }

    #[must_use]
    pub fn accessibility_label(mut self, value: impl Into<String>) -> Self {
        self.accessibility_label = value.into();
        self
    }

    #[must_use]
    pub fn focused(mut self, value: bool) -> Self {
        self.focused = value;
        self
    }

    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    #[must_use]
    pub fn leading_icon_value(&self) -> Option<&str> {
        self.leading_icon.as_deref()
    }

    #[must_use]
    pub fn trailing_icon_value(&self) -> Option<&str> {
        self.trailing_icon.as_deref()
    }

    #[must_use]
    pub fn state_id(&self) -> &UiStateId {
        &self.state_id
    }

    #[must_use]
    pub const fn interactive_value(&self) -> bool {
        self.interactive
    }

    #[must_use]
    pub const fn selected_value(&self) -> bool {
        self.selected
    }

    #[must_use]
    pub const fn focused_value(&self) -> bool {
        self.focused
    }

    #[must_use]
    pub fn accessibility_label_value(&self) -> &str {
        &self.accessibility_label
    }

    #[must_use]
    pub fn callback_log(&self) -> &[ChipEvent] {
        &self.callback_log
    }

    #[must_use]
    pub fn theme_token_key(&self) -> String {
        format!(
            "chip.{}.{}",
            self.variant.token_name(),
            self.tone.token_name()
        )
    }

    #[must_use]
    pub fn interaction_state(&self) -> UiInteractionState {
        UiInteractionState {
            has_selection: self.selected,
            focused: self.focused,
            item_count: 1,
            value: self.label.clone(),
            ..UiInteractionState::default()
        }
    }
}

pub(super) fn next_chip_state_id() -> UiStateId {
    let sequence = CHIP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    UiStateId::new(format!("state:Chip:{sequence}"))
}
