use std::collections::BTreeMap;
use std::ops::Range;

use super::{Canvas, PositionedRect};

pub(super) struct GridLines {
    top_edges: BTreeMap<usize, Vec<Range<usize>>>,
}

impl GridLines {
    pub(super) fn new(canvas: &Canvas, cells: impl Iterator<Item = PositionedRect>) -> Self {
        let mut top_edges = BTreeMap::<_, Vec<_>>::new();
        for cell in cells {
            if canvas.visible_rect(cell.x, cell.y, cell.width, 1).is_some() {
                top_edges
                    .entry(cell.y)
                    .or_default()
                    .push(cell.x..cell.x.saturating_add(cell.width));
            }
        }
        for edges in top_edges.values_mut() {
            merge_top_edges(edges);
        }
        Self { top_edges }
    }

    pub(super) fn draw_cell(&self, canvas: &mut Canvas, cell: PositionedRect, color: u32) {
        let right = cell.x.saturating_add(cell.width);
        let next_row = cell.y.saturating_add(cell.height);
        canvas.fill_rect(cell.x, cell.y, cell.width, 1, color);
        canvas.fill_rect(cell.x, cell.y, 1, cell.height, color);
        canvas.fill_rect(right - 1, cell.y, 1, cell.height, color);
        self.draw_bottom(canvas, cell.x..right, next_row, color);
    }

    fn draw_bottom(&self, canvas: &mut Canvas, span: Range<usize>, next_row: usize, color: u32) {
        let top_edges = self.top_edges.get(&next_row).map_or(&[][..], Vec::as_slice);
        let first = top_edges.partition_point(|top| top.end <= span.start);
        let mut start = span.start;
        /* WHY: 共有部分は下のセルの上端が描く。結合セルの露出部分や表示端には下端を残す。 */
        for edge in &top_edges[first..] {
            if edge.start >= span.end {
                break;
            }
            if start < edge.start {
                canvas.fill_rect(start, next_row - 1, edge.start - start, 1, color);
            }
            start = edge.end;
        }
        if start < span.end {
            canvas.fill_rect(start, next_row - 1, span.end - start, 1, color);
        }
    }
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
