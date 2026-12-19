use super::*;

#[test]
fn chip_builders_and_render_conversions_cover_all_visual_variants() {
    let accent = Chip::new("Accent")
        .trailing_icon("close")
        .tone(ChipTone::Accent)
        .variant(ChipVariant::Solid)
        .size(katana_ui_core::atom::ChipSize::Large)
        .interactive(true)
        .selected(true)
        .accessibility_label("Accent chip")
        .focused(true);
    assert_eq!("Accent", accent.label());
    assert_eq!(Some("close"), accent.trailing_icon_value());
    assert!(accent.interactive_value());
    assert!(accent.selected_value());
    assert!(accent.focused_value());
    assert_eq!("Accent chip", accent.accessibility_label_value());
    let accent_node = UiNode::from(accent);
    assert_eq!(UiTone::Accent, accent_node.props().tone);

    let muted_ghost = UiNode::from(
        Chip::new("Muted")
            .tone(ChipTone::Muted)
            .variant(ChipVariant::Ghost),
    );
    assert_eq!(UiTone::Neutral, muted_ghost.props().tone);
    assert_eq!(
        katana_ui_core::render_model::UiVariant::Text,
        muted_ghost.props().variant
    );

    let success_outline = UiNode::from(
        Chip::new("Success")
            .tone(ChipTone::Success)
            .variant(ChipVariant::Outline),
    );
    assert_eq!(UiTone::Success, success_outline.props().tone);
    assert_eq!(
        katana_ui_core::render_model::UiVariant::Outline,
        success_outline.props().variant
    );
}

#[test]
fn chip_tone_and_variant_token_names_are_total() {
    assert_eq!(
        ["neutral", "accent", "success", "warning", "danger", "muted"],
        [
            ChipTone::Neutral,
            ChipTone::Accent,
            ChipTone::Success,
            ChipTone::Warning,
            ChipTone::Danger,
            ChipTone::Muted,
        ]
        .map(ChipTone::token_name)
    );
    assert_eq!(
        ["solid", "soft", "outline", "ghost"],
        [
            ChipVariant::Solid,
            ChipVariant::Soft,
            ChipVariant::Outline,
            ChipVariant::Ghost,
        ]
        .map(ChipVariant::token_name)
    );
}

#[test]
fn attachment_chip_emits_status_transitions_and_retry_reset() {
    let mut attachment = AttachmentChip::new(AttachmentKind::File, "report.pdf")
        .progress(AttachmentProgress::from_basis_points(4_200));
    let id = attachment.chip().state_id().clone();

    let uploading = attachment.apply_action(AAction::TransitionStatus(AStatus::Uploading));
    let _ = attachment.apply_action(AAction::TransitionStatus(AStatus::Ready));
    let _ = attachment.apply_action(AAction::TransitionStatus(AStatus::Error));
    let retry = attachment.apply_action(AAction::Retry);

    assert_eq!(
        vec![status_changed(&id, AStatus::Pending, AStatus::Uploading)],
        uploading
    );
    assert_eq!(AStatus::Pending, attachment.status_value());
    assert_eq!(
        vec![
            AEvent::Retry { id: id.clone() },
            status_changed(&id, AStatus::Error, AStatus::Pending),
        ],
        retry
    );
    assert_eq!(None, attachment.progress_value());
    assert_eq!(5, attachment.callback_log().len());
}

#[test]
fn attachment_chip_ignores_redundant_status_and_retry_outside_error() {
    let mut attachment = AttachmentChip::new(AttachmentKind::Url, "https://example.test");

    assert!(attachment.apply_action(AAction::Retry).is_empty());
    assert!(
        attachment
            .apply_action(AAction::TransitionStatus(AStatus::Pending))
            .is_empty()
    );

    let node = UiNode::from(attachment);
    assert_eq!(1, node.children().len());
    assert_eq!(UiTone::Neutral, node.children()[0].props().tone);
}

#[test]
fn chip_group_scroll_state_and_reorder_are_explicit() {
    let first = Chip::new("first");
    let first_id = first.state_id().clone();
    let second = Chip::new("second");
    let second_id = second.state_id().clone();
    let mut static_group = ChipGroup::new("static")
        .chip(first.clone(), 40)
        .chip(second.clone(), 40);
    let mut group = ChipGroup::new("filters")
        .chip(first, 40)
        .chip(second, 40)
        .overflow(ChipGroupOverflow::ScrollHorizontal)
        .reorder(true);

    assert!(
        static_group
            .apply_action(ChipGroupAction::Reorder { from: 0, to: 1 })
            .is_empty()
    );
    assert_eq!(
        vec![ChipGroupEvent::Scrolled { offset: 24 }],
        group.apply_action(ChipGroupAction::ScrollHorizontal { offset: 24 })
    );
    assert_eq!(24, group.layout().scroll_offset());
    assert_eq!(
        vec![ChipGroupEvent::ChipReordered {
            chip_id: first_id,
            from: 0,
            to: 1,
        }],
        group.apply_action(ChipGroupAction::Reorder { from: 0, to: 1 })
    );
    assert_eq!(second_id, group.chips()[0].chip().state_id().clone());
}

pub(super) fn status_changed(id: &UiStateId, previous: AStatus, current: AStatus) -> AEvent {
    AEvent::StatusChanged {
        id: id.clone(),
        previous,
        current,
    }
}
