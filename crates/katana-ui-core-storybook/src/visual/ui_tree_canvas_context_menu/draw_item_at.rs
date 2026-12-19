use super::{
    CHECK_SIZE, CHECK_X, CHECK_Y_OFFSET, Canvas, ContextMenuRect, DIVIDER_HEIGHT,
    DIVIDER_WIDTH_INSET, DIVIDER_X_INSET, ITEM_HEIGHT, LABEL_X, LABEL_Y, SHORTCUT_COLUMN_WIDTH,
    TEXT_SIZE, TextRenderer, UiContextMenuItem, UiContextMenuItemKind, UiNode, UiTreeCanvasPalette,
    UiTreeContextMenuRenderer, find_context_menu,
};

impl UiTreeContextMenuRenderer {
    pub(in super::super) fn draw(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        y: &mut usize,
        palette: UiTreeCanvasPalette,
    ) {
        let rect = ContextMenuRect::from_node(node);
        canvas.fill_rect(
            rect.x,
            rect.y,
            rect.width,
            rect.height,
            palette.preview_background,
        );
        canvas.stroke_rect(
            rect.x,
            rect.y,
            rect.width,
            rect.height,
            palette.muted_border,
        );
        for (index, item) in node.props().context_menu.items.iter().enumerate() {
            Self::draw_item(canvas, text, item, index, rect, node, palette);
        }
        *y = rect.y.saturating_add(rect.height);
    }

    pub(in super::super) fn item_id_at(node: &UiNode, x: f32, y: f32) -> Option<String> {
        let (_, _, item) = Self::item_at(node, x, y)?;
        Some(item.id.clone())
    }

    pub(super) fn item_at(
        node: &UiNode,
        x: f32,
        y: f32,
    ) -> Option<(&UiNode, usize, &UiContextMenuItem)> {
        let context_node = find_context_menu(node)?;
        let rect = ContextMenuRect::from_node(context_node);
        if !rect.contains(x, y) {
            return None;
        }
        let index = ((y - rect.y as f32) / ITEM_HEIGHT as f32).floor() as usize;
        let item = context_node.props().context_menu.items.get(index)?;
        if item.disabled
            || matches!(
                item.kind,
                UiContextMenuItemKind::Divider | UiContextMenuItemKind::Section
            )
        {
            return None;
        }
        Some((context_node, index, item))
    }

    pub(super) fn draw_item(
        canvas: &mut Canvas,
        text: &TextRenderer,
        item: &UiContextMenuItem,
        index: usize,
        rect: ContextMenuRect,
        node: &UiNode,
        palette: UiTreeCanvasPalette,
    ) {
        let item_y = rect.y.saturating_add(index.saturating_mul(ITEM_HEIGHT));
        Self::draw_item_highlight(canvas, rect, node, index, item_y, palette);
        if item.kind == UiContextMenuItemKind::Divider {
            Self::draw_divider(canvas, rect, item_y, palette);
            return;
        }
        if item.checked {
            canvas.fill_rect(
                rect.x + CHECK_X,
                item_y + CHECK_Y_OFFSET,
                CHECK_SIZE,
                CHECK_SIZE,
                palette.selection,
            );
        }
        Self::draw_item_labels(canvas, text, item, rect, item_y, palette);
    }

    pub(super) fn draw_item_highlight(
        canvas: &mut Canvas,
        rect: ContextMenuRect,
        node: &UiNode,
        index: usize,
        y: usize,
        palette: UiTreeCanvasPalette,
    ) {
        if highlighted(node, index) {
            canvas.fill_rect(
                rect.x + 1,
                y,
                rect.width.saturating_sub(2),
                ITEM_HEIGHT,
                palette.hover_background,
            );
        }
    }

    pub(super) fn draw_divider(
        canvas: &mut Canvas,
        rect: ContextMenuRect,
        y: usize,
        palette: UiTreeCanvasPalette,
    ) {
        canvas.fill_rect(
            rect.x + DIVIDER_X_INSET,
            y + ITEM_HEIGHT / 2,
            rect.width.saturating_sub(DIVIDER_WIDTH_INSET),
            DIVIDER_HEIGHT,
            palette.muted_border,
        );
    }

    pub(super) fn draw_item_labels(
        canvas: &mut Canvas,
        text: &TextRenderer,
        item: &UiContextMenuItem,
        rect: ContextMenuRect,
        y: usize,
        palette: UiTreeCanvasPalette,
    ) {
        let color = if item.destructive {
            palette.danger_accent
        } else if item.disabled {
            palette.muted_border
        } else {
            palette.text
        };
        text.draw(
            canvas,
            &item.label,
            rect.x + LABEL_X,
            y + LABEL_Y,
            TEXT_SIZE,
            color,
        );
        if !item.shortcut.is_empty() {
            let shortcut_x = rect.x + rect.width.saturating_sub(SHORTCUT_COLUMN_WIDTH);
            text.draw(
                canvas,
                &item.shortcut,
                shortcut_x,
                y + LABEL_Y,
                TEXT_SIZE,
                palette.muted_border,
            );
        }
    }
}

pub(super) fn highlighted(node: &UiNode, index: usize) -> bool {
    node.props()
        .context_menu
        .highlighted_path
        .first()
        .is_some_and(|selected| *selected == index)
}
