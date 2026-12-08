use std::collections::BTreeMap;
use std::ops::Range;

use super::{Canvas, PositionedRect};

pub(super) struct GridLines {
    top_edges: BTreeMap<usize, Vec<Range<usize>>>,
    left_edges: BTreeMap<usize, Vec<Range<usize>>>,
}

impl GridLines {
    pub(super) fn new(canvas: &Canvas, cells: impl Iterator<Item = PositionedRect>) -> Self {
        let mut top_edges = BTreeMap::<_, Vec<_>>::new();
        let mut left_edges = BTreeMap::<_, Vec<_>>::new();
        for cell in cells {
            if grid_edge_visible(canvas, cell.x, cell.y, 1, cell.height, false) {
                left_edges
                    .entry(cell.x)
                    .or_default()
                    .push(cell.y..cell.y.saturating_add(cell.height));
            }
            if grid_edge_visible(canvas, cell.x, cell.y, cell.width, 1, true) {
                top_edges
                    .entry(cell.y)
                    .or_default()
                    .push(cell.x..cell.x.saturating_add(cell.width));
            }
        }
        for edges in top_edges.values_mut() {
            merge_top_edges(edges);
        }
        for edges in left_edges.values_mut() {
            merge_top_edges(edges);
        }
        Self {
            top_edges,
            left_edges,
        }
    }

    pub(super) fn draw_cell(&self, canvas: &mut Canvas, cell: PositionedRect, color: u32) {
        let right = cell.x.saturating_add(cell.width);
        let next_row = cell.y.saturating_add(cell.height);
        if grid_edge_visible(canvas, cell.x, cell.y, cell.width, 1, true) {
            canvas.fill_rect(cell.x, cell.y, cell.width, 1, color);
        }
        canvas.fill_rect(cell.x, cell.y, 1, cell.height, color);
        self.draw_right(canvas, right - 1, cell.y..next_row, color);
        self.draw_bottom(canvas, cell.x..right, next_row, color);
    }

    fn draw_right(&self, canvas: &mut Canvas, x: usize, span: Range<usize>, color: u32) {
        let left_edges = self
            .left_edges
            .get(&x.saturating_add(1))
            .map_or(&[][..], Vec::as_slice);
        let first = left_edges.partition_point(|edge| edge.end <= span.start);
        let mut start = span.start;
        /* WHY: 隣接セルの左辺を共有線の唯一の所有者にして、二重幅を防ぐ。 */
        for edge in &left_edges[first..] {
            if edge.start >= span.end {
                break;
            }
            if start < edge.start {
                canvas.fill_rect(x, start, 1, edge.start - start, color);
            }
            start = start.max(edge.end);
        }
        if start < span.end {
            canvas.fill_rect(x, start, 1, span.end - start, color);
        }
    }

    fn draw_bottom(&self, canvas: &mut Canvas, span: Range<usize>, next_row: usize, color: u32) {
        let border_y = canvas.grid_bottom_border_y(next_row - 1);
        let top_edges = self.top_edges.get(&next_row).map_or(&[][..], Vec::as_slice);
        let first = top_edges.partition_point(|top| top.end <= span.start);
        let mut start = span.start;
        /* WHY: 共有部分は下のセルの上端が描く。結合セルの露出部分や表示端には下端を残す。 */
        for edge in &top_edges[first..] {
            if edge.start >= span.end {
                break;
            }
            if start < edge.start {
                canvas.fill_rect(start, border_y, edge.start - start, 1, color);
            }
            start = edge.end;
        }
        if start < span.end {
            canvas.fill_rect(start, border_y, span.end - start, 1, color);
        }
    }
}

fn grid_edge_visible(
    canvas: &Canvas,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    whole: bool,
) -> bool {
    canvas
        .visible_rect(x, y, width, height)
        .is_some_and(|rect| {
            canvas.grid_parent_clip_bottom.is_none_or(|bottom| {
                if whole {
                    rect.bottom() <= bottom
                } else {
                    rect.y < bottom
                }
            })
        })
}

fn merge_top_edges(edges: &mut Vec<Range<usize>>) {
    edges.sort_unstable_by_key(|edge| edge.start);
    let mut count = 1;
    for next in 1..edges.len() {
        if edges[next].start <= edges[count - 1].end {
            edges[count - 1].end = edges[count - 1].end.max(edges[next].end);
        } else {
            edges[count] = edges[next].clone();
            count += 1;
        }
    }
    edges.truncate(count);
}
