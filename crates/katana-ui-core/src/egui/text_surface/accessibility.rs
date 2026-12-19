use super::artifact_model::EguiTextSurfaceFrameRecord;

use crate::render_model::UiRect;

use crate::text_surface::TextSurfaceLayout;

mod nodes;

#[cfg(test)]
use crate::text_surface::TextSurfaceAccessibilityTarget;

#[cfg(test)]
use nodes::accessibility_target_key;

use nodes::{AuxiliaryNode, accessibility_nodes};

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

#[path = "accessibility/text_publish.rs"]
mod text_publish;
pub(super) use text_publish::publish_accesskit;
#[cfg(test)]
use text_publish::text_position;
