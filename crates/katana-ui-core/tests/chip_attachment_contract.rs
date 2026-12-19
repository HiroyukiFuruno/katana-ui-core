use katana_ui_core::atom::{Chip, ChipAction, ChipEvent, ChipKeyboardInput, ChipTone, ChipVariant};

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

use katana_ui_core::molecule::{
    AttachmentChip, AttachmentChipAction as AAction, AttachmentChipEvent as AEvent, AttachmentKind,
    AttachmentMeta, AttachmentProgress, AttachmentStatus as AStatus, AttachmentThumbnail,
    ChipGroup, ChipGroupAction, ChipGroupEvent, ChipGroupFocusTarget, ChipGroupOverflow,
};

use katana_ui_core::render_model::{UiNode, UiNodeKind, UiStateId, UiTone};

#[test]
fn attachment_chip_exposes_kind_metadata_preview_and_error_rendering() {
    let kinds = [
        (AttachmentKind::File, "file"),
        (AttachmentKind::Image, "image"),
        (AttachmentKind::Url, "link"),
        (AttachmentKind::Paste, "clipboard"),
        (AttachmentKind::Resource, "resource"),
    ];
    for (kind, icon) in kinds {
        assert_eq!(icon, kind.default_icon());
    }

    let mut attachment = AttachmentChip::new(AttachmentKind::Image, "preview.png")
        .meta(AttachmentMeta::new("24 KB", "image/png", "screenshot"))
        .thumbnail(AttachmentThumbnail::new("memory://preview", 16, 9))
        .progress(AttachmentProgress::from_basis_points(12_000))
        .status(AStatus::Error)
        .retry_action_label("Upload again");
    let id = attachment.chip().state_id().clone();

    assert_eq!(AttachmentKind::Image, attachment.kind());
    let progress = attachment.progress_value();
    assert!(progress.is_some(), "progress");
    let Some(progress) = progress else {
        return;
    };
    assert_eq!(100, progress.percent());
    assert_eq!(
        10_000,
        AttachmentProgress::from_basis_points(12_000).basis_points()
    );
    assert!(attachment.retry_action_visible());
    let retry_button = attachment.retry_button().map(UiNode::from);
    assert_eq!(
        Some("Upload again"),
        retry_button
            .as_ref()
            .map(|button| button.props().label.as_str())
    );
    assert_eq!(
        "chip.soft.danger",
        attachment.effective_chip().theme_token_key()
    );
    assert_eq!(
        vec![AEvent::Opened { id: id.clone() }],
        attachment.apply_action(AAction::OpenPreview)
    );
    assert_eq!(
        vec![AEvent::Dismissed { id }],
        attachment.apply_action(AAction::Dismiss)
    );

    let node = UiNode::from(attachment);
    assert_eq!(UiNodeKind::AttachmentChip, node.kind());
    assert_eq!(2, node.children().len());
    assert_eq!(UiNodeKind::Button, node.children()[1].kind());
}

#[path = "chip_attachment_contract/chip_keyboard_dismiss.rs"]
mod chip_keyboard_dismiss;

#[path = "chip_attachment_contract/chip_status_are.rs"]
mod chip_status_are;
