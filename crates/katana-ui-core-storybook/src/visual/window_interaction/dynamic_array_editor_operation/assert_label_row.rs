use super::{ArrayEditorItem, DynamicArrayEditorEvent, DynamicArrayEditorScreenState};
#[cfg(test)]
use crate::visual::window_interaction::dynamic_array_editor_operation::VISIBLE_ROW_COUNT;

impl DynamicArrayEditorScreenState {
    #[cfg(test)]
    pub(in crate::visual) fn item_count(&self) -> usize {
        self.editor.items().len()
    }

    pub(in crate::visual) fn row_label(&self, row: usize) -> &'static str {
        match self
            .editor
            .items()
            .get(row)
            .map(|item| item.id.as_str())
            .unwrap_or_default()
        {
            "row-1" => "Item 1",
            "row-2" => "Item 2",
            "row-3" => "Item 3",
            "row-4" => "Item 4",
            _ => "Item",
        }
    }

    #[cfg(test)]
    pub(in crate::visual) fn order_label(&self) -> &'static str {
        let ids = self
            .editor
            .items()
            .iter()
            .take(VISIBLE_ROW_COUNT)
            .map(|item| item.id.as_str())
            .collect::<Vec<_>>();
        if ids == ["row-1", "row-2", "row-3"] {
            return "order=1,2,3";
        }
        if ids == ["row-2", "row-1", "row-3"] || ids == ["row-2", "row-1"] {
            return "order=2,1,3";
        }
        "order=changed"
    }
}

pub(super) fn row(id: &str, label: &str) -> ArrayEditorItem {
    ArrayEditorItem::new(id, label).value(label)
}

pub(super) fn assert_added(events: &[DynamicArrayEditorEvent], id: &str) {
    assert!(
        matches!(events, [DynamicArrayEditorEvent::ItemAdded { id: actual }] if actual == id),
        "core dynamic array must add item"
    );
}

pub(super) fn assert_removed(events: &[DynamicArrayEditorEvent], id: &str) {
    assert!(
        matches!(events, [DynamicArrayEditorEvent::ItemRemoved { id: actual }] if actual == id),
        "core dynamic array must remove item"
    );
}

pub(super) fn assert_reordered(events: &[DynamicArrayEditorEvent], id: &str) {
    assert!(
        matches!(events, [DynamicArrayEditorEvent::ItemReordered { id: actual, .. }] if actual == id),
        "core dynamic array must reorder item"
    );
}

pub(super) fn assert_edited(events: &[DynamicArrayEditorEvent], id: &str) {
    assert!(
        matches!(events, [DynamicArrayEditorEvent::ItemEdited { id: actual }] if actual == id),
        "core dynamic array must edit item"
    );
}

pub(super) fn assert_valid(events: &[DynamicArrayEditorEvent]) {
    assert!(
        matches!(
            events,
            [DynamicArrayEditorEvent::ValidationChanged {
                valid: true,
                message,
            }] if message == "valid"
        ),
        "core dynamic array must validate item values"
    );
}
