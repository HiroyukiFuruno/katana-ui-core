use super::{
    BTreeSet, SettingsDirtyVisualization, SettingsField, SettingsList, SettingsListAction,
    SettingsListDensity, SettingsListEvent, SettingsListHitTarget, SettingsListHitTestInput,
    SettingsListHitTestResult, SettingsListInteraction, SettingsSection, SettingsVisibleSection,
    UiCursor, UiNodeId, UiNodeKind, UiStateId, hit_test, query,
};

impl SettingsList {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            state_id: UiStateId::next_for(UiNodeKind::SettingsList),
            sections: Vec::new(),
            query: None,
            density: SettingsListDensity::Default,
            dirty_visualization: SettingsDirtyVisualization::None,
            collapsed_section_ids: BTreeSet::new(),
            dirty_field_ids: BTreeSet::new(),
            focused_field_id: None,
            callback_log: Vec::new(),
            last_event: None,
        }
    }

    #[must_use]
    pub fn section(mut self, section: SettingsSection) -> Self {
        self.register_section_state(&section);
        self.sections.push(section);
        self
    }

    #[must_use]
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    #[must_use]
    pub const fn density(mut self, value: SettingsListDensity) -> Self {
        self.density = value;
        self
    }

    #[must_use]
    pub fn dirty_visualization(mut self, value: SettingsDirtyVisualization) -> Self {
        self.dirty_visualization = value;
        self
    }

    #[must_use]
    pub fn state_id(&self) -> &UiStateId {
        &self.state_id
    }

    #[must_use]
    pub fn sections(&self) -> &[SettingsSection] {
        &self.sections
    }

    #[must_use]
    pub fn visible_fields(&self) -> Vec<&SettingsField> {
        self.visible_sections()
            .into_iter()
            .flat_map(|section| section.fields)
            .collect()
    }

    #[must_use]
    pub fn visible_sections(&self) -> Vec<SettingsVisibleSection<'_>> {
        self.sections
            .iter()
            .filter_map(|section| query::visible_section(self, section))
            .collect()
    }

    #[must_use]
    pub fn last_event(&self) -> Option<&SettingsListEvent> {
        self.last_event.as_ref()
    }

    #[must_use]
    pub fn collapsed_section_ids(&self) -> &BTreeSet<String> {
        &self.collapsed_section_ids
    }

    #[must_use]
    pub fn dirty_field_ids(&self) -> &BTreeSet<String> {
        &self.dirty_field_ids
    }

    #[must_use]
    pub fn hit_test(&self, input: SettingsListHitTestInput) -> SettingsListHitTestResult {
        hit_test::hit_test(self, input)
    }

    #[must_use]
    pub fn action_for_hit(&self, input: SettingsListHitTestInput) -> Option<SettingsListAction> {
        hit_test::action_for_hit(self, input)
    }

    #[must_use]
    pub fn cursor_for_hit(&self, input: SettingsListHitTestInput) -> UiCursor {
        hit_test::cursor_for_hit(self, input)
    }

    #[must_use]
    pub fn hit_targets(&self, viewport_width: u32) -> Vec<SettingsListHitTarget> {
        hit_test::hit_targets(self, viewport_width)
    }

    #[must_use]
    pub fn hit_target_for_field(
        &self,
        field_id: &str,
        viewport_width: u32,
    ) -> Option<SettingsListHitTarget> {
        hit_test::hit_target_for_field(self, field_id, viewport_width)
    }

    #[must_use]
    pub fn hit_target_for_section(
        &self,
        section_id: &str,
        viewport_width: u32,
    ) -> Option<SettingsListHitTarget> {
        hit_test::hit_target_for_section(self, section_id, viewport_width)
    }

    #[must_use]
    pub fn hit_target_for_hit(
        &self,
        input: SettingsListHitTestInput,
        viewport_width: u32,
    ) -> Option<SettingsListHitTarget> {
        hit_test::hit_target_for_hit(self, input, viewport_width)
    }

    #[must_use]
    pub fn interaction_for_hit(
        &self,
        input: SettingsListHitTestInput,
        viewport_width: u32,
    ) -> SettingsListInteraction {
        hit_test::interaction_for_hit(self, input, viewport_width)
    }

    #[must_use]
    pub fn section_node_id(section_id: &str) -> UiNodeId {
        UiNodeId::new(Self::section_interaction_id(section_id))
    }

    pub(in super::super) fn section_interaction_id(section_id: &str) -> String {
        format!("settings-section:{section_id}")
    }

    pub(super) fn register_section_state(&mut self, section: &SettingsSection) {
        if section.default_collapsed {
            self.collapsed_section_ids.insert(section.id.clone());
        }
        self.dirty_field_ids
            .extend(section.fields.iter().filter_map(SettingsField::dirty_id));
    }
}
