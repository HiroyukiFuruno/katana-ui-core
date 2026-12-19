use super::{
    CloseableTabGroupContextCommand, CloseableTabGroupId, RECOLORED_GROUP_COLOR,
    RENAMED_GROUP_LABEL, TabsScreenState, TabsScreenUpdate, core_event_name, group_context_update,
};

impl TabsScreenState {
    pub(super) fn rename_group_from_context(&mut self, group_id: &str) -> TabsScreenUpdate {
        let action = CloseableTabGroupContextCommand::rename_group_action(
            CloseableTabGroupId::new(group_id),
            RENAMED_GROUP_LABEL,
        );
        let events = self.apply_core_tab_action(action);
        group_context_update(
            "group_context_rename",
            core_event_name(&events, "closeable_tab_group_context_command_missing"),
            RENAMED_GROUP_LABEL,
            "tabs.context=applied group=renamed",
        )
    }

    pub(super) fn set_group_color_from_context(&mut self, group_id: &str) -> TabsScreenUpdate {
        let action = CloseableTabGroupContextCommand::set_group_color_action(
            CloseableTabGroupId::new(group_id),
            RECOLORED_GROUP_COLOR,
        );
        let events = self.apply_core_tab_action(action);
        group_context_update(
            "group_context_color",
            core_event_name(&events, "closeable_tab_group_context_command_missing"),
            "color=accent",
            "tabs.context=applied group=color",
        )
    }

    pub(super) fn ungroup_from_context(&mut self, group_id: &str) -> TabsScreenUpdate {
        let Some(group) = self.groups.iter().find(|it| it.id == group_id).cloned() else {
            return missing_group_update("group_context_ungroup");
        };
        let events = CloseableTabGroupContextCommand::Ungroup
            .to_group_action(&group.to_core_group())
            .into_iter()
            .flat_map(|action| self.apply_core_tab_action(action))
            .collect::<Vec<_>>();
        group_context_update(
            "group_context_ungroup",
            core_event_name(&events, "closeable_tab_group_context_command_missing"),
            "ungroup",
            "tabs.context=applied group=ungrouped",
        )
    }

    pub(super) fn close_group_from_context(&mut self, group_id: &str) -> TabsScreenUpdate {
        let Some(group) = self.groups.iter().find(|it| it.id == group_id).cloned() else {
            return missing_group_update("group_context_close_group");
        };
        let events = CloseableTabGroupContextCommand::Close
            .to_group_action(&group.to_core_group())
            .into_iter()
            .flat_map(|action| self.apply_core_tab_action_confirming_dirty(action))
            .collect::<Vec<_>>();
        group_context_update(
            "group_context_close_group",
            core_event_name(&events, "closeable_tab_group_context_command_missing"),
            "close-group",
            "tabs.context=applied group=closed",
        )
    }
}

pub(super) const fn group_move_state(to_index: usize) -> &'static str {
    match to_index {
        0 => "tabs.context=applied target_index=0",
        1 => "tabs.context=applied target_index=1",
        _ => "tabs.context=applied target_index=overflow",
    }
}

pub(super) fn missing_group_update(action: &'static str) -> TabsScreenUpdate {
    group_context_update(
        action,
        "closeable_tab_group_context_command_missing",
        "none",
        "tabs.group=missing",
    )
}
