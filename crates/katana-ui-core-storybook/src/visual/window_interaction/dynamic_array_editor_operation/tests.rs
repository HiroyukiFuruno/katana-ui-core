use super::{DynamicArrayEditorAction, DynamicArrayEditorScreenState};

#[test]
fn dynamic_array_boundaries_cover_unknown_options_labels_duplicate_add_and_short_orders() {
    let mut state = DynamicArrayEditorScreenState::default();
    assert_eq!("order=1,2,3", state.order_label());
    assert_eq!("array_option_unknown", state.apply_option("unknown").action);
    assert_eq!("Item", state.row_label(99));

    state.apply_action(DynamicArrayEditorAction::Add);
    assert_eq!(4, state.item_count());
    assert_eq!("Item 4", state.row_label(3));
    state.apply_action(DynamicArrayEditorAction::Add);
    assert_eq!(4, state.item_count());

    let mut short = DynamicArrayEditorScreenState::default();
    short.apply_action(DynamicArrayEditorAction::Remove);
    assert_eq!("order=changed", short.order_label());
    short.apply_action(DynamicArrayEditorAction::Reorder);
    assert_eq!("order=2,1,3", short.order_label());
}
