use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Rect};

use super::dedicated_dod_metrics as m;

use super::dedicated_dod_molecule_tree_parts as parts;

use super::palette::VisualPalette;

use katana_ui_core::render_model::{UiTreeLineStyle, UiTreeNodeProps};

const DOTTED_SEGMENT_LENGTH: usize = 4;

const DOTTED_SEGMENT_GAP: usize = 6;

const DASHED_SEGMENT_LENGTH: usize = 10;

const DASHED_SEGMENT_GAP: usize = 6;

#[derive(Clone, Copy)]
pub(super) struct TreeRowLayout {
    pub(super) index: usize,
    pub(super) visual_index: usize,
    pub(super) x: usize,
    pub(super) y: usize,
}

#[derive(Clone, Copy)]
pub(super) struct TreeLineOptions<'a> {
    pub(super) rows: &'a [UiTreeNodeProps],
    pub(super) style: UiTreeLineStyle,
    pub(super) width: usize,
    pub(super) visible: bool,
    pub(super) icons_visible: bool,
}

#[derive(Clone, Copy)]
pub(super) struct TreeGuideLayout<'a> {
    pub(super) node: &'a UiTreeNodeProps,
    pub(super) rows: &'a [UiTreeNodeProps],
    pub(super) row_index: usize,
    pub(super) row_center_y: usize,
    pub(super) row_y: usize,
    pub(super) x: usize,
    pub(super) style: UiTreeLineStyle,
    pub(super) width: usize,
    pub(super) draw_horizontal_connector: bool,
}

#[derive(Clone, Copy)]
struct TreeLineSpec {
    x: usize,
    y: usize,
    length: usize,
    width: usize,
    style: UiTreeLineStyle,
    vertical: bool,
    color: u32,
}

#[derive(Clone, Copy)]
struct TreeSegmentSpec {
    x: usize,
    y: usize,
    length: usize,
    width: usize,
    on_length: usize,
    off_length: usize,
    vertical: bool,
    color: u32,
}

impl TreeSegmentSpec {
    const fn solid(line: TreeLineSpec) -> Self {
        Self::patterned(line, 0, line.width)
    }

    const fn patterned(line: TreeLineSpec, on_length: usize, off_length: usize) -> Self {
        Self {
            x: line.x,
            y: line.y,
            length: line.length,
            width: line.width,
            on_length,
            off_length,
            vertical: line.vertical,
            color: line.color,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Canvas, TreeSegmentSpec, draw_segment_tail};

    #[test]
    fn zero_length_pattern_has_no_tail() {
        let mut canvas = Canvas::new(4, 4, 0);
        let spec = TreeSegmentSpec {
            x: 0,
            y: 0,
            length: 0,
            width: 1,
            on_length: 1,
            off_length: 1,
            vertical: false,
            color: 1,
        };

        draw_segment_tail(&mut canvas, spec, 2);
        assert!(canvas.pixels().iter().all(|pixel| *pixel == 0));
    }
}

#[path = "dedicated_dod_molecule_tree_lines/draw_segment.rs"]
mod draw_segment;
pub(super) use draw_segment::draw_indent_guides;

#[cfg(test)]
use draw_segment::draw_segment_tail;
