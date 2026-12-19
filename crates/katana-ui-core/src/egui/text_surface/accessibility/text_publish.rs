use super::{
    AuxiliaryNode, EguiTextSurfaceFrameRecord, TextRun, TextSurfaceLayout, accessibility_nodes,
    bounds, egui_rect, text_run,
};

pub(in super::super) fn publish_accesskit(
    ui: &mut egui::Ui,
    root_id: egui::Id,
    record: &EguiTextSurfaceFrameRecord,
    layout: &TextSurfaceLayout,
    placeholder: &str,
    single_line: bool,
) {
    let runs = text_runs(root_id, layout);
    if let Some(node) =
        build_text_input_node(ui, root_id, record, layout, placeholder, single_line, &runs)
    {
        crate::egui::text_command_surface::accesskit_evidence::record_text_input_node(
            ui.ctx(),
            node,
        );
    }
    publish_accessibility_children(
        ui,
        root_id,
        record,
        runs,
        accessibility_nodes(root_id, &record.frame.accessibility),
    );
}

pub(super) fn build_text_input_node(
    ui: &mut egui::Ui,
    root_id: egui::Id,
    record: &EguiTextSurfaceFrameRecord,
    layout: &TextSurfaceLayout,
    placeholder: &str,
    single_line: bool,
    runs: &[TextRun],
) -> Option<crate::egui::text_command_surface::accesskit_projection::AccessKitTextInputNode> {
    ui.ctx().accesskit_node_builder(root_id, |node| {
        let root = &record.frame.accessibility.root;
        node.set_role(if single_line {
            egui::accesskit::Role::TextInput
        } else {
            egui::accesskit::Role::MultilineTextInput
        });
        node.set_label(root.label.as_str());
        node.set_value(layout.text());
        if !placeholder.is_empty() {
            node.set_placeholder(placeholder);
        }
        node.set_bounds(bounds(root.bounds));
        node.add_action(egui::accesskit::Action::Focus);
        node.add_action(egui::accesskit::Action::SetTextSelection);
        node.add_action(egui::accesskit::Action::ShowContextMenu);
        if root.readonly {
            node.set_read_only();
        }
        if root.disabled {
            node.set_disabled();
        }
        if let Some(reason) = root.disabled_reason.as_deref() {
            node.set_description(reason);
        }
        let selection = text_selection(runs, record.frame.selection.range);
        node.set_text_selection(selection);
        crate::egui::text_command_surface::accesskit_projection::AccessKitTextInputNode::from_accesskit_node(node)
    })
}

pub(super) fn publish_accessibility_children(
    ui: &mut egui::Ui,
    root_id: egui::Id,
    record: &EguiTextSurfaceFrameRecord,
    runs: Vec<TextRun>,
    auxiliary: Vec<AuxiliaryNode<'_>>,
) {
    let child_id = root_id.with("kuc-text-surface-accessibility-children");
    let child_ui = ui.new_child(
        egui::UiBuilder::new()
            .scope_id(child_id)
            .accessibility_parent(root_id)
            .max_rect(egui_rect(record.frame.surface_bounds)),
    );
    for run in runs {
        let _ = child_ui.interact(egui_rect(run.bounds), run.id, egui::Sense::hover());
        child_ui.ctx().accesskit_node_builder(run.id, |node| {
            node.set_role(egui::accesskit::Role::TextRun);
            node.set_text_direction(egui::accesskit::TextDirection::LeftToRight);
            node.set_value(run.value);
            node.set_bounds(bounds(run.bounds));
            node.set_character_lengths(run.character_lengths);
            node.set_character_positions(run.character_positions);
            node.set_character_widths(run.character_widths);
        });
    }
    for node in auxiliary {
        let _ = child_ui.interact(egui_rect(node.source.bounds), node.id, egui::Sense::hover());
        child_ui.ctx().accesskit_node_builder(node.id, |builder| {
            builder.set_role(egui::accesskit::Role::Button);
            builder.set_label(node.source.label.as_str());
            builder.set_bounds(bounds(node.source.bounds));
            builder.add_action(egui::accesskit::Action::Click);
            if node.source.disabled {
                builder.set_disabled();
            }
            if let Some(description) = node.source.description.as_deref() {
                builder.set_description(description);
            } else if let Some(reason) = node.source.disabled_reason.as_deref() {
                builder.set_description(reason);
            }
        });
    }
}

pub(super) fn text_runs(root_id: egui::Id, layout: &TextSurfaceLayout) -> Vec<TextRun> {
    layout
        .lines
        .iter()
        .enumerate()
        .filter_map(|(physical_row, line)| text_run(root_id, layout, physical_row, line))
        .collect()
}

pub(super) fn text_selection(
    runs: &[TextRun],
    selection: crate::text_selection::UiTextSelectionRange,
) -> egui::accesskit::TextSelection {
    egui::accesskit::TextSelection {
        anchor: text_position(runs, selection.anchor),
        focus: text_position(runs, selection.focus),
    }
}

pub(super) fn text_position(
    runs: &[TextRun],
    grapheme_index: usize,
) -> egui::accesskit::TextPosition {
    let run = runs
        .iter()
        .find(|run| {
            grapheme_index == run.grapheme_start
                || (grapheme_index > run.grapheme_start && grapheme_index < run.grapheme_end)
        })
        .or_else(|| runs.last());
    let Some(run) = run else {
        return egui::accesskit::TextPosition {
            node: egui::Id::NULL.accesskit_id(),
            character_index: 0,
        };
    };
    let grapheme_offset = grapheme_index
        .saturating_sub(run.grapheme_start)
        .min(run.character_offsets.len().saturating_sub(1));
    let character_index = run.character_offsets[grapheme_offset];
    egui::accesskit::TextPosition {
        node: run.id.accesskit_id(),
        character_index,
    }
}
