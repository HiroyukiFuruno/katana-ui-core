use super::ChipSettingOption;

pub(super) const OPTIONS: &[ChipSettingOption] = &[
    ChipSettingOption {
        page: "attachment-chip",
        name: "attachment.name",
        value_type: "String",
        before: "design.md",
        after: "proposal.pdf",
        event: "attachment_chip_settings_changed",
        state_prefix: "attachment",
    },
    ChipSettingOption {
        page: "attachment-chip",
        name: "attachment.meta",
        value_type: "AttachmentMeta",
        before: "none",
        after: "size+mime",
        event: "attachment_chip_settings_changed",
        state_prefix: "attachment",
    },
    ChipSettingOption {
        page: "attachment-chip",
        name: "attachment.thumbnail",
        value_type: "Option<AttachmentThumbnail>",
        before: "none",
        after: "preview",
        event: "attachment_chip_settings_changed",
        state_prefix: "attachment",
    },
    ChipSettingOption {
        page: "attachment-chip",
        name: "attachment.status",
        value_type: "AttachmentStatus",
        before: "Uploading",
        after: "Error",
        event: "attachment_chip_settings_changed",
        state_prefix: "attachment",
    },
    ChipSettingOption {
        page: "attachment-chip",
        name: "attachment.progress",
        value_type: "AttachmentProgress",
        before: "42",
        after: "100",
        event: "attachment_chip_settings_changed",
        state_prefix: "attachment",
    },
];
