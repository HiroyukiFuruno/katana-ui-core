use super::{
    CommandChromeDropdownCloseReason, CommandChromeDropdownKey, CommandChromeToolbar,
    CommandChromeToolbarEvent,
};

impl CommandChromeToolbar {
    pub(in super::super) fn apply_dropdown_key(
        &mut self,
        key: CommandChromeDropdownKey,
    ) -> Vec<CommandChromeToolbarEvent> {
        if key == CommandChromeDropdownKey::Escape {
            return self.dismiss_dropdown(CommandChromeDropdownCloseReason::Escape);
        }
        let Some(open) = self.open_dropdown.as_ref() else {
            return Vec::new();
        };
        let action_id = open.action_id().clone();
        let focused = open.focused_item_index();
        let Some(dropdown) = self.dropdown_for(&action_id) else {
            return Vec::new();
        };
        let enabled = dropdown
            .items()
            .iter()
            .enumerate()
            .filter_map(|(index, item)| (!item.disabled_model()).then_some(index))
            .collect::<Vec<_>>();
        if enabled.is_empty() {
            return Vec::new();
        }
        if matches!(
            key,
            CommandChromeDropdownKey::Enter | CommandChromeDropdownKey::Space
        ) {
            return focused
                .and_then(|index| dropdown.items().get(index))
                .map(|item| self.select_dropdown_item(&action_id, item.id()))
                .unwrap_or_default();
        }
        let next =
            next_focus_index(&enabled, focused, key).unwrap_or(focused.unwrap_or(enabled[0]));
        if focused == Some(next) {
            return Vec::new();
        }
        let item_id = dropdown.items()[next].id().clone();
        if let Some(open) = self.open_dropdown.as_mut() {
            open.set_focused_item_index(Some(next));
        }
        vec![CommandChromeToolbarEvent::DropdownFocusChanged { action_id, item_id }]
    }
}

pub(super) fn next_focus_index(
    enabled: &[usize],
    focused: Option<usize>,
    key: CommandChromeDropdownKey,
) -> Option<usize> {
    let current = focused
        .and_then(|index| enabled.iter().position(|candidate| *candidate == index))
        .unwrap_or(0);
    match key {
        CommandChromeDropdownKey::ArrowUp => enabled
            .get(current.checked_sub(1).unwrap_or(enabled.len() - 1))
            .copied(),
        CommandChromeDropdownKey::ArrowDown => enabled.get((current + 1) % enabled.len()).copied(),
        CommandChromeDropdownKey::Home => enabled.first().copied(),
        CommandChromeDropdownKey::End => enabled.last().copied(),
        CommandChromeDropdownKey::Enter
        | CommandChromeDropdownKey::Space
        | CommandChromeDropdownKey::Escape => None,
    }
}
