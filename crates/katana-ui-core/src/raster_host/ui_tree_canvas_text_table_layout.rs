use crate::raster_host::text::TextRenderer;
use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
use crate::raster_host::ui_tree_canvas_types::UiTreeRenderArea;
use katana_ui_core::render_model::UiNode;

use super::ui_tree_canvas_text_table_types::{TableTextAlignment, UiTreeCanvasTableLayout};
use super::ui_tree_canvas_text_table_wrap::{build_row_layout, remaining_width};

const KATANA_TABLE_CHAR_WIDTH_MUL: usize = 12;
const KATANA_TABLE_BASE_WIDTH_OFFSET: usize = 32;
const KATANA_TABLE_GUARANTEED_MIN_WIDTH: usize = 40;

pub(super) fn build_layout(
    _renderer: &TextRenderer,
    node: &UiNode,
    x: usize,
    area: UiTreeRenderArea,
    metrics: UiTreeTextMetrics,
) -> UiTreeCanvasTableLayout {
    let table = ParsedTable::new(&node.props().label);
    if table.rows.is_empty() {
        return UiTreeCanvasTableLayout {
            rows: Vec::new(),
            alignments: Vec::new(),
            column_count: 0,
            table_width: 0,
            column_widths: Vec::new(),
        };
    }

    let table_width = explicit_width(node).unwrap_or_else(|| remaining_width(area, x));
    let column_count = table.rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
    let column_widths = katana_column_widths(&table.rows, column_count, table_width);
    UiTreeCanvasTableLayout {
        rows: table
            .rows
            .into_iter()
            .map(|row| build_row_layout(&row, &column_widths, metrics))
            .collect(),
        alignments: table.alignments,
        column_count,
        table_width,
        column_widths,
    }
}

fn explicit_width(node: &UiNode) -> Option<usize> {
    match node.props().common.width {
        katana_ui_core::render_model::UiDimension::Px(value) if value > 0 => {
            Some(usize::from(value))
        }
        _ => None,
    }
}

struct ParsedTable {
    rows: Vec<Vec<String>>,
    alignments: Vec<TableTextAlignment>,
}

impl ParsedTable {
    fn new(text: &str) -> Self {
        let mut rows = Vec::new();
        let mut alignments = Vec::new();
        for line in text.lines() {
            let Some(cells) = split_table_row(line) else {
                continue;
            };
            if cells.iter().all(|cell| is_separator_cell(cell)) {
                alignments = cells.iter().map(|cell| separator_alignment(cell)).collect();
                continue;
            }
            rows.push(cells.into_iter().map(String::from).collect());
        }
        Self { rows, alignments }
    }
}

fn split_table_row(line: &str) -> Option<Vec<&str>> {
    let mut cells = line.split('|').collect::<Vec<_>>();
    if cells.first().is_some_and(|cell| cell.trim().is_empty()) {
        cells.remove(0);
    }
    if cells.last().is_some_and(|cell| cell.trim().is_empty()) {
        cells.pop();
    }
    if cells.is_empty() {
        return None;
    }
    let cells = cells.iter().map(|cell| cell.trim()).collect::<Vec<_>>();
    Some(cells)
}

fn is_separator_cell(cell: &str) -> bool {
    !cell.is_empty() && cell.chars().all(|character| matches!(character, '-' | ':'))
}

fn separator_alignment(cell: &str) -> TableTextAlignment {
    let trimmed = cell.trim();
    if trimmed.starts_with(':') && trimmed.ends_with(':') {
        return TableTextAlignment::Center;
    }
    if trimmed.ends_with(':') {
        return TableTextAlignment::Right;
    }
    TableTextAlignment::Left
}

fn katana_column_widths(
    rows: &[Vec<String>],
    column_count: usize,
    table_width: usize,
) -> Vec<usize> {
    if column_count == 0 {
        return Vec::new();
    }
    let max_chars = column_max_chars(rows, column_count);
    let mut ideal = max_chars
        .iter()
        .enumerate()
        .map(|(index, chars)| {
            (
                chars
                    .saturating_mul(KATANA_TABLE_CHAR_WIDTH_MUL)
                    .saturating_add(KATANA_TABLE_BASE_WIDTH_OFFSET),
                index,
            )
        })
        .collect::<Vec<_>>();
    ideal.sort_by_key(|(width, _)| *width);
    allocate_katana_column_widths(column_count, table_width, &ideal)
}

fn column_max_chars(rows: &[Vec<String>], column_count: usize) -> Vec<usize> {
    let mut values = vec![0; column_count];
    for row in rows {
        for (index, cell) in row.iter().enumerate().take(column_count) {
            values[index] = values[index].max(cell.chars().count());
        }
    }
    values
}

fn allocate_katana_column_widths(
    column_count: usize,
    available_width: usize,
    ideal_widths: &[(usize, usize)],
) -> Vec<usize> {
    let mut widths = vec![0; column_count];
    if column_count == 0 {
        return widths;
    }
    let fair_width = available_width / column_count;
    if ideal_widths.iter().all(|(width, _)| *width <= fair_width) {
        widths.fill(fair_width);
        add_remainder_to_last_column(&mut widths, available_width);
        return widths;
    }

    let mut remaining_width = available_width;
    let mut remaining_columns = column_count;
    for &(ideal_width, column_index) in ideal_widths {
        let fair_share = remaining_width / remaining_columns.max(1);
        let width = if ideal_width < fair_share {
            ideal_width
        } else {
            let reserved = KATANA_TABLE_GUARANTEED_MIN_WIDTH
                .saturating_mul(remaining_columns.saturating_sub(1));
            let max_current = remaining_width
                .saturating_sub(reserved)
                .max(KATANA_TABLE_GUARANTEED_MIN_WIDTH);
            fair_share.min(max_current)
        };
        widths[column_index] = width;
        remaining_width = remaining_width.saturating_sub(width);
        remaining_columns = remaining_columns.saturating_sub(1);
    }
    add_remainder_to_last_column(&mut widths, available_width);
    widths
}

fn add_remainder_to_last_column(widths: &mut [usize], available_width: usize) {
    let used = widths.iter().sum::<usize>();
    if let Some(last) = widths.last_mut() {
        *last = last.saturating_add(available_width.saturating_sub(used));
    }
}

#[cfg(test)]
#[path = "ui_tree_canvas_text_table_layout/tests.rs"]
mod tests;
