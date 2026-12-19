use super::{WorkspaceTabBar, WorkspaceTabBarEvent, WorkspaceTabGroupId};

impl WorkspaceTabBar {
    pub(in super::super) fn toggle_group_collapse(
        &mut self,
        group_id: WorkspaceTabGroupId,
    ) -> Vec<WorkspaceTabBarEvent> {
        let Some(group) = self.options.groups.iter_mut().find(|it| it.id == group_id) else {
            return Vec::new();
        };
        group.collapsed = !group.collapsed;
        vec![WorkspaceTabBarEvent::GroupCollapseChanged {
            group_id,
            collapsed: group.collapsed,
        }]
    }

    pub(in super::super) fn rename_group(
        &mut self,
        group_id: WorkspaceTabGroupId,
        label: String,
    ) -> Vec<WorkspaceTabBarEvent> {
        let Some(group) = self.options.groups.iter_mut().find(|it| it.id == group_id) else {
            return Vec::new();
        };
        if group.label == label {
            return Vec::new();
        }
        group.label = label.clone();
        vec![WorkspaceTabBarEvent::GroupRenamed { group_id, label }]
    }

    pub(in super::super) fn set_group_color(
        &mut self,
        group_id: WorkspaceTabGroupId,
        color: String,
    ) -> Vec<WorkspaceTabBarEvent> {
        let Some(group) = self.options.groups.iter_mut().find(|it| it.id == group_id) else {
            return Vec::new();
        };
        if group.color == color {
            return Vec::new();
        }
        group.color = color.clone();
        vec![WorkspaceTabBarEvent::GroupColorChanged { group_id, color }]
    }

    pub(in super::super) fn hover_collapsed_group_for_drop(
        &mut self,
        group_id: WorkspaceTabGroupId,
        elapsed_ms: u16,
    ) -> Vec<WorkspaceTabBarEvent> {
        if elapsed_ms < self.options.collapsed_group_auto_expand_ms {
            return Vec::new();
        }
        let Some(group) = self.options.groups.iter_mut().find(|it| it.id == group_id) else {
            return Vec::new();
        };
        if !group.collapsed {
            return Vec::new();
        }
        group.collapsed = false;
        vec![WorkspaceTabBarEvent::GroupCollapseChanged {
            group_id,
            collapsed: false,
        }]
    }
}
