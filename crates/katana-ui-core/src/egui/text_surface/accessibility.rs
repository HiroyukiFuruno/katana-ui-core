use super::artifact_model::EguiTextSurfaceFrameRecord;
use crate::render_model::UiRect;
use crate::text_surface::TextSurfaceLayout;

mod nodes;

#[cfg(test)]
use crate::text_surface::TextSurfaceAccessibilityTarget;
#[cfg(test)]
use nodes::accessibility_target_key;
use nodes::{AuxiliaryNode, accessibility_nodes};

pub(super) fn publish_accesskit(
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

fn build_text_input_node(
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

fn publish_accessibility_children(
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

struct TextRun {
    id: egui::Id,
    grapheme_start: usize,
    grapheme_end: usize,
    character_offsets: Vec<usize>,
    value: String,
    bounds: UiRect,
    character_lengths: Vec<u8>,
    character_positions: Vec<f32>,
    character_widths: Vec<f32>,
}

fn text_runs(root_id: egui::Id, layout: &TextSurfaceLayout) -> Vec<TextRun> {
    layout
        .lines
        .iter()
        .enumerate()
        .filter_map(|(physical_row, line)| text_run(root_id, layout, physical_row, line))
        .collect()
}

fn text_run(
    root_id: egui::Id,
    layout: &TextSurfaceLayout,
    physical_row: usize,
    line: &crate::text_surface::TextSurfaceLineBox,
) -> Option<TextRun> {
    let graphemes = layout
        .graphemes
        .iter()
        .filter(|grapheme| grapheme.bounds.y == line.bounds.y)
        .collect::<Vec<_>>();
    let grapheme_start = graphemes
        .first()
        .map_or(layout.graphemes.len(), |first| first.grapheme_index);
    let grapheme_end = graphemes
        .last()
        .map_or(grapheme_start, |last| last.grapheme_index.saturating_add(1));
    let mut builder = TextRunBuilder::new(line.bounds.x);
    for grapheme in graphemes {
        builder.push(
            layout.text().get(grapheme.byte_start..grapheme.byte_end)?,
            grapheme.bounds,
        );
    }
    Some(builder.finish(
        root_id,
        physical_row,
        grapheme_start,
        grapheme_end,
        line.bounds,
    ))
}

struct TextRunBuilder {
    line_x: i32,
    value: String,
    character_lengths: Vec<u8>,
    character_positions: Vec<f32>,
    character_widths: Vec<f32>,
    character_offsets: Vec<usize>,
}

impl TextRunBuilder {
    fn new(line_x: i32) -> Self {
        Self {
            line_x,
            value: String::new(),
            character_lengths: Vec::new(),
            character_positions: Vec::new(),
            character_widths: Vec::new(),
            character_offsets: vec![0],
        }
    }

    fn push(&mut self, segment: &str, bounds: UiRect) {
        if segment == "\r\n" {
            self.value.push_str(segment);
            self.character_lengths.push(segment.len() as u8);
            self.character_positions
                .push((bounds.x - self.line_x) as f32);
            self.character_widths.push(0.0);
        } else {
            for (index, character) in segment.chars().enumerate() {
                self.value.push(character);
                self.character_lengths.push(character.len_utf8() as u8);
                self.character_positions
                    .push((bounds.x - self.line_x) as f32);
                self.character_widths
                    .push(if index == 0 { bounds.width as f32 } else { 0.0 });
            }
        }
        self.character_offsets.push(self.character_lengths.len());
    }

    fn finish(
        self,
        root_id: egui::Id,
        physical_row: usize,
        grapheme_start: usize,
        grapheme_end: usize,
        bounds: UiRect,
    ) -> TextRun {
        TextRun {
            id: root_id.with(("text-run", physical_row)),
            grapheme_start,
            grapheme_end,
            character_offsets: self.character_offsets,
            value: self.value,
            bounds,
            character_lengths: self.character_lengths,
            character_positions: self.character_positions,
            character_widths: self.character_widths,
        }
    }
}

fn text_selection(
    runs: &[TextRun],
    selection: crate::text_selection::UiTextSelectionRange,
) -> egui::accesskit::TextSelection {
    egui::accesskit::TextSelection {
        anchor: text_position(runs, selection.anchor),
        focus: text_position(runs, selection.focus),
    }
}

fn text_position(runs: &[TextRun], grapheme_index: usize) -> egui::accesskit::TextPosition {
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

fn bounds(value: UiRect) -> egui::accesskit::Rect {
    egui::accesskit::Rect {
        x0: value.x.into(),
        y0: value.y.into(),
        x1: value.x.saturating_add(value.width as i32).into(),
        y1: value.y.saturating_add(value.height as i32).into(),
    }
}

fn egui_rect(value: UiRect) -> egui::Rect {
    egui::Rect::from_min_size(
        egui::pos2(value.x as f32, value.y as f32),
        egui::vec2(value.width as f32, value.height as f32),
    )
}

#[cfg(test)]
#[path = "accessibility_tests.rs"]
mod tests;
