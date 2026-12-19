use super::{
    CloseableTabContextMenu, CloseableTabGroupContextCommand, CloseableTabGroupId,
    ContextMenuAnchor, TabsContextMenuCommand, TabsContextMenuState, TabsScreenState,
    TabsScreenUpdate, UiNode, core_event_name, group_move_state, tabs_update,
};

impl TabsScreenState {
    pub(in crate::visual) fn open_context_menu_for_group(
        &mut self,
        group_id: &str,
        x: usize,
        y: usize,
    ) -> TabsScreenUpdate {
        let Some(group) = self.groups.iter().find(|it| it.id == group_id).cloned() else {
            self.context_menu = None;
            return group_context_update(
                "group_context_menu",
                "closeable_tab_group_context_menu_missing",
                "none",
                "tabs.group=missing",
            );
        };
        let commands = TabsContextMenuCommand::for_group(&group);
        let anchor = ContextMenuAnchor::Pointer {
            x: x as i32,
            y: y as i32,
        };
        let mut items = Vec::new();
        for command in &commands {
            items.push(command.to_context_menu_item(&[]));
        }
        let context_node = UiNode::from(CloseableTabContextMenu::menu(
            "Storybook group menu",
            anchor,
            items,
        ));
        self.context_menu = Some(TabsContextMenuState {
            tab_id: String::new(),
            group_id: Some(group.id),
            x,
            y,
            commands,
            items: context_node.props().context_menu.items.clone(),
        });
        group_context_update(
            "group_context_menu",
            "closeable_tab_group_context_menu_opened",
            "open",
            "tabs.context=group-menu",
        )
    }

    pub(in crate::visual) fn apply_group_context_command(
        &mut self,
        group_id: &str,
        command: TabsContextMenuCommand,
    ) -> TabsScreenUpdate {
        match command {
            TabsContextMenuCommand::GroupCollapse => {
                self.toggle_group_from_context(group_id, CloseableTabGroupContextCommand::Collapse)
            }
            TabsContextMenuCommand::GroupExpand => {
                self.toggle_group_from_context(group_id, CloseableTabGroupContextCommand::Expand)
            }
            TabsContextMenuCommand::GroupRename => self.rename_group_from_context(group_id),
            TabsContextMenuCommand::GroupSetColor => self.set_group_color_from_context(group_id),
            TabsContextMenuCommand::GroupMove => self.move_group_from_context(group_id),
            TabsContextMenuCommand::GroupUngroup => self.ungroup_from_context(group_id),
            TabsContextMenuCommand::GroupClose => self.close_group_from_context(group_id),
            _ => group_context_update(
                "group_context_command",
                "closeable_tab_group_context_command_missing",
                "none",
                "tabs.command=invalid",
            ),
        }
    }

    pub(super) fn toggle_group_from_context(
        &mut self,
        group_id: &str,
        group_command: CloseableTabGroupContextCommand,
    ) -> TabsScreenUpdate {
        let Some(group) = self.groups.iter().find(|it| it.id == group_id).cloned() else {
            return group_context_update(
                "group_context_toggle",
                "closeable_tab_group_context_command_missing",
                "none",
                "tabs.group=missing",
            );
        };
        let Some(action) = group_command.to_group_action(&group.to_core_group()) else {
            return group_context_update(
                "group_context_toggle",
                "closeable_tab_group_context_noop",
                "none",
                "tabs.context=noop",
            );
        };
        let events = self.apply_core_tab_action(action);
        group_context_update(
            "group_context_toggle",
            core_event_name(&events, "closeable_tab_group_context_command_missing"),
            "toggle",
            "tabs.context=applied",
        )
    }

    pub(super) fn move_group_from_context(&mut self, group_id: &str) -> TabsScreenUpdate {
        let Some(from) = self.groups.iter().position(|group| group.id == group_id) else {
            return group_context_update(
                "group_context_move",
                "closeable_tab_group_context_command_missing",
                "none",
                "tabs.group=missing",
            );
        };
        if self.groups.len() < 2 {
            return group_context_update(
                "group_context_move",
                "closeable_tab_group_context_noop",
                "none",
                "tabs.context=noop",
            );
        }
        let to_index = if from + 1 < self.groups.len() {
            from + 1
        } else {
            0
        };
        let action = CloseableTabGroupContextCommand::move_group_action(
            CloseableTabGroupId::new(group_id),
            to_index,
        );
        let events = self.apply_core_tab_action(action);
        group_context_update(
            "group_context_move",
            core_event_name(&events, "closeable_tab_group_context_command_missing"),
            group_move_value(to_index),
            group_move_state(to_index),
        )
    }
}

pub(super) const fn group_move_value(to_index: usize) -> &'static str {
    match to_index {
        0 => "target_index=0",
        1 => "target_index=1",
        _ => "target_index=overflow",
    }
}

pub(in crate::visual) fn group_context_update(
    action: &'static str,
    event: &'static str,
    value: &'static str,
    state: &'static str,
) -> TabsScreenUpdate {
    tabs_update(action, event, "tabs.group_context_menu", value, state)
}
