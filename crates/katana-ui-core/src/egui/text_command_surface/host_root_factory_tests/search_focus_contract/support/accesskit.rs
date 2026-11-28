pub(crate) struct AccessKit;

impl AccessKit {
    pub(crate) fn assert_text_input(output: &egui::FullOutput, label: &str, value: &str) {
        let update = output
            .platform_output
            .accesskit_update
            .as_ref()
            .expect("AccessKit update");
        assert!(
            update.nodes.iter().any(|(_, node)| {
                matches!(
                    node.role(),
                    egui::accesskit::Role::TextInput | egui::accesskit::Role::MultilineTextInput
                ) && node.label() == Some(label)
                    && node.value() == Some(value)
            }),
            "missing text input label={label:?} value={value:?}; nodes={:?}",
            update.nodes
        );
    }

    pub(crate) fn assert_focus(output: &egui::FullOutput, label: &str) {
        assert_eq!(Self::focus(output), Self::node_id(output, label));
    }

    pub(crate) fn focus(output: &egui::FullOutput) -> egui::accesskit::NodeId {
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .expect("AccessKit update")
            .focus
    }

    pub(crate) fn node_id(output: &egui::FullOutput, label: &str) -> egui::accesskit::NodeId {
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .expect("AccessKit update")
            .nodes
            .iter()
            .find_map(|(id, node)| {
                (node.role() == egui::accesskit::Role::TextInput && node.label() == Some(label))
                    .then_some(*id)
            })
            .expect("named AccessKit text input")
    }

    pub(crate) fn bounds(output: &egui::FullOutput, label: &str) -> egui::Rect {
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .expect("AccessKit update")
            .nodes
            .iter()
            .find_map(|(_, node)| {
                (node.role() == egui::accesskit::Role::MultilineTextInput
                    && node.label() == Some(label))
                .then(|| node.bounds())
                .flatten()
            })
            .map(|bounds| {
                egui::Rect::from_min_max(
                    egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                    egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                )
            })
            .expect("named AccessKit multiline input")
    }
}
