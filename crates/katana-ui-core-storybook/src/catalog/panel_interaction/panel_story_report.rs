use super::{
    CallbackLogReport, DEFAULT_STORYBOOK_PAGE, NAVIGATION_LABEL, OperationStepReport,
    PREVIEW_LABEL, StoryExample, StorySelectionReport, StorybookOperationSequences, StorybookPanel,
    StorybookPanelInteractionReport, ThemeSnapshot, ThemeSwitchReport, UiCallbackLog, UiNode,
    UiNodeKind,
};

impl StorybookPanelInteractionReport {
    #[must_use]
    pub fn build(examples: &[StoryExample]) -> Self {
        let before_theme = ThemeSnapshot::light();
        let after_theme = ThemeSnapshot::dark();
        let tree = StorybookPanel::new(after_theme.clone())
            .build_selected(examples, DEFAULT_STORYBOOK_PAGE);
        let root = tree.root();
        let preview = panel_child(root, PREVIEW_LABEL);
        let selected_story = selected_story(examples);
        let selected_label = selected_story.map(|it| it.tree.root().props().label.as_str());
        let callback_log = selected_story
            .map(|it| report_callback_logs(&it.callback_logs))
            .unwrap_or_default();

        Self {
            story_selection: StorySelectionReport {
                selected_page: DEFAULT_STORYBOOK_PAGE.to_string(),
                preview_page: preview_page(preview, selected_label).unwrap_or_default(),
                navigation_items: examples.len(),
            },
            theme_switch: ThemeSwitchReport {
                before_theme_id: before_theme.id.as_str().to_string(),
                after_theme_id: after_theme.id.as_str().to_string(),
                theme_control: true,
                root_theme_id: root.props().theme_id.clone(),
                navigation_theme_id: panel_theme(root, NAVIGATION_LABEL).unwrap_or_default(),
                preview_theme_id: panel_theme(root, PREVIEW_LABEL).unwrap_or_default(),
                story_root_theme_id: story_root_theme(preview, selected_label).unwrap_or_default(),
            },
            operation_sequence: operation_sequence(&callback_log),
            selector_operations: StorybookOperationSequences::selector_operations(examples),
            overlay_dismissals: StorybookOperationSequences::overlay_dismissals(examples),
            color_picker_updates: StorybookOperationSequences::color_picker_updates(examples),
            settings_mutations: StorybookOperationSequences::settings_mutations(examples),
            legacy_ui_markers: StorybookOperationSequences::legacy_ui_markers(examples),
            preset_differences: StorybookOperationSequences::preset_differences(examples),
            tree_view_option_mutations: StorybookOperationSequences::tree_view_option_mutations(),
            callback_log,
        }
    }

    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "story_selection={} theme_switch={}->{} theme_control={} operation_sequence={} selector_operations={} overlay_dismissals={} color_picker_updates={} settings_mutations={} legacy_ui_markers={} legacy_settings_mutations={} legacy_preset_differences={} tree_view_option_mutations={} callback_log={}",
            self.story_selection.selected_page,
            self.theme_switch.before_theme_id,
            self.theme_switch.after_theme_id,
            self.theme_switch.theme_control,
            self.operation_sequence.len(),
            self.selector_operations.len(),
            self.overlay_dismissals.len(),
            self.color_picker_updates.len(),
            self.settings_mutations.len(),
            self.legacy_ui_markers.len(),
            self.settings_mutations
                .iter()
                .filter(|it| it.ui_marker.starts_with("legacy-"))
                .count(),
            self.preset_differences.len(),
            self.tree_view_option_mutations.len(),
            self.callback_log.len()
        )
    }
}

pub(super) fn selected_story(examples: &[StoryExample]) -> Option<&StoryExample> {
    match examples.iter().find(|it| it.page == DEFAULT_STORYBOOK_PAGE) {
        Some(story) => Some(story),
        None => examples.first(),
    }
}

pub(super) fn operation_sequence(callback_log: &[CallbackLogReport]) -> Vec<OperationStepReport> {
    callback_log
        .iter()
        .map(|it| OperationStepReport {
            action: it.action.clone(),
            target_state_id: it.target_state_id.clone(),
            before_summary: it.before_summary.clone(),
            after_summary: it.after_summary.clone(),
        })
        .collect()
}

pub(super) fn panel_child<'a>(root: &'a UiNode, label: &str) -> Option<&'a UiNode> {
    root.children()
        .iter()
        .find(|it| it.kind() == UiNodeKind::Panel && it.props().label == label)
}

pub(super) fn panel_theme(root: &UiNode, label: &str) -> Option<String> {
    panel_child(root, label).map(|it| it.props().theme_id.clone())
}

pub(super) fn preview_page(
    preview: Option<&UiNode>,
    selected_label: Option<&str>,
) -> Option<String> {
    preview
        .and_then(|it| story_child(it, selected_label))
        .map(|it| it.props().label.clone())
}

pub(super) fn story_root_theme(
    preview: Option<&UiNode>,
    selected_label: Option<&str>,
) -> Option<String> {
    preview
        .and_then(|it| story_child(it, selected_label))
        .map(|it| it.props().theme_id.clone())
}

pub(super) fn story_child<'a>(
    preview: &'a UiNode,
    selected_label: Option<&str>,
) -> Option<&'a UiNode> {
    let selected_label = selected_label?;
    match preview
        .children()
        .iter()
        .find(|it| it.props().label == selected_label)
    {
        Some(story) => Some(story),
        None => preview.children().first(),
    }
}

pub(super) fn report_callback_logs(callback_logs: &[UiCallbackLog]) -> Vec<CallbackLogReport> {
    callback_logs
        .iter()
        .map(|it| CallbackLogReport {
            action: it.action.clone(),
            target_state_id: it.target.as_str().to_string(),
            before_summary: it.before.clone(),
            after_summary: it.after.clone(),
        })
        .collect()
}
