use super::{
    AttachmentChipRuntimeState, ChipGroupRuntimeState, attachment_retry_label,
    attachment_status_label, chip_group_dismiss_label, chip_group_overflow_label,
};

#[test]
fn runtime_labels_and_unknown_options_cover_success_failure_and_noop_contracts() {
    assert_eq!("status=error", attachment_status_label(true));
    assert_eq!("status=unknown", attachment_status_label(false));
    assert_eq!("retry=requested", attachment_retry_label(true));
    assert_eq!("retry=ignored", attachment_retry_label(false));
    assert_eq!("overflow=open", chip_group_overflow_label(true));
    assert_eq!("overflow=closed", chip_group_overflow_label(false));
    assert_eq!("dismissed=focused", chip_group_dismiss_label(true));
    assert_eq!("dismissed=ignored", chip_group_dismiss_label(false));

    let mut attachment = AttachmentChipRuntimeState::default();
    attachment.apply_option("unknown.setting");
    assert_eq!(AttachmentChipRuntimeState::default(), attachment);

    let mut group = ChipGroupRuntimeState::default();
    group.apply_option("unknown.setting");
    assert_eq!(ChipGroupRuntimeState::default(), group);
}
