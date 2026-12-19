use super::{UiAction, UiActionSource, UiStateId};

impl UiAction {
    #[must_use]
    pub fn set_open(target: UiStateId, open: bool) -> Self {
        Self::SetOpen { target, open }
    }

    #[must_use]
    pub fn set_selected_index(target: UiStateId, selected_index: usize) -> Self {
        Self::SetSelectedIndex {
            target,
            selected_index,
            selected: true,
            source: UiActionSource::Generic,
        }
    }

    #[must_use]
    pub fn segmented_toggle_selected(target: UiStateId, selected_index: usize) -> Self {
        Self::SetSelectedIndex {
            target,
            selected_index,
            selected: true,
            source: UiActionSource::SegmentedToggle,
        }
    }

    #[must_use]
    pub fn checkbox_checked(target: UiStateId, checked: bool) -> Self {
        crate::interaction::CheckboxAction::new(target, checked).into()
    }

    #[must_use]
    pub fn radio_selected(target: UiStateId) -> Self {
        crate::interaction::RadioAction::new(target).into()
    }

    #[must_use]
    pub fn toggle_checked(target: UiStateId, checked: bool) -> Self {
        crate::interaction::ToggleAction::new(target, checked).into()
    }

    #[must_use]
    pub fn invoke_callback(target: UiStateId, callback: impl Into<String>) -> Self {
        Self::InvokeCallback {
            target,
            callback: callback.into(),
        }
    }

    #[must_use]
    pub fn open_uri(target: UiStateId, uri: impl Into<String>) -> Self {
        Self::invoke_callback(target, format!("open-uri:{}", uri.into()))
    }

    #[must_use]
    pub fn dismiss(target: UiStateId) -> Self {
        Self::Dismiss { target }
    }
}
