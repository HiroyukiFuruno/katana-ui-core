use super::canvas::Canvas;

use super::layout_metrics::{NAV_ROW_HEIGHT, NAV_ROW_STEP};

use super::navigation_tree::NavigationRow;

use super::palette::VisualPalette;

const SECTION_LINE_X: usize = 68;

const PAGE_LINE_X: usize = 84;

const GROUP_LINE_X: usize = 54;

pub(super) const GROUP_TEXT_X: usize = 62;

pub(super) const SECTION_TEXT_X: usize = 78;

const PAGE_TEXT_X: usize = 98;

const DISCLOSURE_SIZE: usize = 7;

const CONNECTOR_LABEL_GAP: usize = 1;

const TREE_LINE_WIDTH: usize = 1;

const DISCLOSURE_LINE_INSET: usize = 4;

#[derive(Clone, Copy)]
pub(super) enum NavigationDepth {
    Group,
    Section,
    Page,
}

#[derive(Clone, Copy)]
pub(super) enum PageDepth {
    Section,
    Sectionless,
}

#[derive(Clone, Copy)]
pub(super) struct NavigationGuideContext<'a> {
    pub(super) row_depth: NavigationDepth,
    pub(super) show_text_connector: bool,
    pub(super) draw_horizontal_connector: bool,
    pub(super) rows: &'a [NavigationRow],
    pub(super) row_index: usize,
    pub(super) row_y: usize,
}

pub(super) fn page_text_x(depth: PageDepth) -> usize {
    match depth {
        PageDepth::Section => PAGE_TEXT_X,
        PageDepth::Sectionless => SECTION_TEXT_X,
    }
}

#[derive(Clone, Copy)]
struct VerticalGuideSpec {
    level: usize,
    current_depth: usize,
    start_y: usize,
    end_y: usize,
    row_center_y: usize,
    connected: bool,
}

fn level_continues_up(level: usize, current_depth: usize, previous_depth: Option<usize>) -> bool {
    if current_depth == 0 {
        return false;
    }
    previous_depth.is_some_and(|depth| depth >= level)
}

fn level_continues_down(level: usize, current_depth: usize, next_depth: Option<usize>) -> bool {
    if current_depth == 0 {
        return next_depth.is_some_and(|depth| depth > current_depth);
    }
    if level < current_depth {
        return next_depth.is_some_and(|depth| depth > level);
    }
    next_depth.is_some_and(|depth| depth >= level)
}

fn navigation_depth(row: NavigationDepth) -> usize {
    match row {
        NavigationDepth::Group => 0,
        NavigationDepth::Section => 1,
        NavigationDepth::Page => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::{NavigationDepth, PAGE_LINE_X, PAGE_TEXT_X, disclosure_x, text_x};

    #[test]
    fn page_depth_uses_page_guide_and_text_columns() {
        assert!(disclosure_x(NavigationDepth::Page) <= PAGE_LINE_X);
        assert_eq!(PAGE_TEXT_X, text_x(NavigationDepth::Page));
    }
}

#[path = "navigation_guides/draw_x_guide.rs"]
mod draw_x_guide;
pub(super) use draw_x_guide::{disclosure_x, draw_row_guides};

#[cfg(test)]
use draw_x_guide::text_x;
