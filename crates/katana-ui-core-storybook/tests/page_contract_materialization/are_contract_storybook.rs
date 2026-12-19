use super::*;

#[test]
fn storybook_page_contract_sections_are_materialized_per_page() {
    let examples = StoryCatalog.examples();
    let panel = StorybookPanel::new(ThemeSnapshot::dark());

    for example in &examples {
        let tree = panel.build_selected(&examples, example.page);
        let details = panel_child(tree.root(), "Details");
        let preview = panel_child(tree.root(), "Preview");
        assert!(
            details.is_some(),
            "{} details panel is missing",
            example.page
        );
        assert!(
            preview.is_some(),
            "{} preview panel is missing",
            example.page
        );
        let (Some(details), Some(preview)) = (details, preview) else {
            continue;
        };

        assert_eq!(DETAIL_SECTIONS.len(), details.children().len());
        for label in DETAIL_SECTIONS {
            assert!(
                details
                    .children()
                    .iter()
                    .any(|it| it.props().label == *label),
                "{} lacks detail section {}",
                example.page,
                label
            );
        }
        let preset = details
            .children()
            .iter()
            .find(|it| it.props().label == "Preset tabs");
        assert!(
            preset.is_some(),
            "{} preset tabs section is missing",
            example.page
        );
        let Some(preset) = preset else {
            continue;
        };
        let minimum_preset_count = minimum_preset_count(example.page);
        assert!(
            preset.children().len() >= minimum_preset_count,
            "{} preset tabs must expose at least {} concrete checks",
            example.page,
            minimum_preset_count
        );
        assert!(
            preset
                .children()
                .iter()
                .all(|it| !GENERIC_PRESET_LABELS.contains(&it.props().label.as_str())),
            "{} preset tabs still use generic labels",
            example.page
        );
        assert!(
            detail_text(details, "Settings")
                .is_some_and(|it| it.contains("settings:") && it.contains(" -> ")),
            "{} settings section is still placeholder-like",
            example.page
        );
        assert!(
            detail_text(details, "State").is_some_and(|it| it.contains(" state: id=")),
            "{} state section lacks state id",
            example.page
        );
        assert!(
            detail_text(details, "Action history").is_some_and(|it| it.contains(" action: ")),
            "{} action section lacks action evidence",
            example.page
        );
        assert!(
            preview
                .children()
                .iter()
                .any(|it| it.props().label == example.tree.root().props().label),
            "{} preview root is not materialized",
            example.page
        );
        assert_eq!(
            1,
            preview.children().len(),
            "{} preview must show only the selected story",
            example.page
        );
    }
}

#[test]
fn storybook_catalog_contract_failures_are_named() {
    let examples = StoryCatalog.examples();
    let failures: Vec<String> = examples
        .iter()
        .filter_map(|example| {
            let node_total = node_count(example.tree.root());
            if node_total >= example.minimum_nodes && example.contract.is_complete() {
                return None;
            }
            Some(format!(
                "{} nodes={}/{} contract={:?}",
                example.page, node_total, example.minimum_nodes, example.contract
            ))
        })
        .collect();

    assert!(
        failures.is_empty(),
        "incomplete Storybook contracts:\n{}",
        failures.join("\n")
    );
}

pub(super) fn panel_child<'a>(root: &'a UiNode, label: &str) -> Option<&'a UiNode> {
    root.children()
        .iter()
        .find(|it| it.kind() == UiNodeKind::Panel && it.props().label == label)
}

pub(super) fn node_count(node: &UiNode) -> usize {
    1 + node.children().iter().map(node_count).sum::<usize>()
}

pub(super) fn detail_text<'a>(details: &'a UiNode, label: &str) -> Option<&'a str> {
    details
        .children()
        .iter()
        .find(|it| it.props().label == label)
        .and_then(|it| it.children().first())
        .map(|it| it.props().label.as_str())
}
