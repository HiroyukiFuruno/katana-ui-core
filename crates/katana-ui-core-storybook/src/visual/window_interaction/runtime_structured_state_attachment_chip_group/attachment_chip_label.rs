use super::{
    AttachmentChipRuntimeState, ChipGroupRuntimeState, RuntimeStructuredUpdate,
    chip_group_dismiss_label, chip_group_keyboard_dismiss_event, chip_group_overflow_open_event,
};

impl AttachmentChipRuntimeState {
    pub(in crate::visual) fn preview_error(&mut self) -> RuntimeStructuredUpdate {
        self.status_error = attachment_chip_status_error_event();
        RuntimeStructuredUpdate::new(
            "attachment_status",
            "attachment_status_changed",
            attachment_status_label(self.status_error),
        )
    }

    pub(in crate::visual) fn focus(&mut self) -> RuntimeStructuredUpdate {
        self.focused = true;
        RuntimeStructuredUpdate::new("attachment_focus", "focus", "focus=attachment")
    }

    pub(in crate::visual) fn hover(&mut self) -> RuntimeStructuredUpdate {
        self.hovered = true;
        RuntimeStructuredUpdate::new("attachment_hover", "hover_start", "hover=attachment")
    }

    pub(in crate::visual) fn keyboard_retry(&mut self) -> RuntimeStructuredUpdate {
        self.retried = attachment_chip_retry_event();
        RuntimeStructuredUpdate::new(
            "attachment_keyboard_retry",
            "attachment_retry",
            attachment_retry_label(self.retried),
        )
    }

    pub(in crate::visual) fn apply_option(&mut self, setting: &str) {
        match setting {
            "attachment.kind" => self.kind_image = true,
            "attachment.name" => self.name_changed = true,
            "attachment.meta" => self.meta_visible = true,
            "attachment.thumbnail" => self.thumbnail_visible = true,
            "attachment.status" => self.status_error = true,
            "attachment.progress" => self.progress_uploading = true,
            "attachment.retry" => self.retry_visible = true,
            _ => {}
        }
    }
}

pub(super) fn attachment_chip_status_error_event() -> bool {
    use katana_ui_core::molecule::{
        AttachmentChip, AttachmentChipAction, AttachmentChipEvent, AttachmentKind, AttachmentStatus,
    };

    let mut attachment = AttachmentChip::new(AttachmentKind::File, "design.md");
    let events = attachment.apply_action(AttachmentChipAction::TransitionStatus(
        AttachmentStatus::Error,
    ));
    matches!(
        events.as_slice(),
        [AttachmentChipEvent::StatusChanged {
            previous: AttachmentStatus::Pending,
            current: AttachmentStatus::Error,
            ..
        }]
    )
}

pub(super) fn attachment_chip_retry_event() -> bool {
    use katana_ui_core::molecule::{
        AttachmentChip, AttachmentChipAction, AttachmentChipEvent, AttachmentKind, AttachmentStatus,
    };

    let mut attachment =
        AttachmentChip::new(AttachmentKind::File, "design.md").status(AttachmentStatus::Error);
    let events = attachment.apply_action(AttachmentChipAction::Retry);
    matches!(
        events.as_slice(),
        [
            AttachmentChipEvent::Retry { .. },
            AttachmentChipEvent::StatusChanged {
                previous: AttachmentStatus::Error,
                current: AttachmentStatus::Pending,
                ..
            }
        ]
    )
}

impl ChipGroupRuntimeState {
    pub(in crate::visual) fn preview_overflow(&mut self) -> RuntimeStructuredUpdate {
        self.overflow_open = chip_group_overflow_open_event();
        RuntimeStructuredUpdate::new(
            "chip_group_overflow",
            "chip_group_overflow_opened",
            chip_group_overflow_label(self.overflow_open),
        )
    }

    pub(in crate::visual) fn focus(&mut self) -> RuntimeStructuredUpdate {
        self.focused = true;
        RuntimeStructuredUpdate::new("chip_group_focus", "focus", "focus=chip")
    }

    pub(in crate::visual) fn hover(&mut self) -> RuntimeStructuredUpdate {
        self.hovered = true;
        RuntimeStructuredUpdate::new("chip_group_hover", "hover_start", "hover=chip")
    }

    pub(in crate::visual) fn keyboard_dismiss(&mut self) -> RuntimeStructuredUpdate {
        self.keyboard_dismissed = chip_group_keyboard_dismiss_event();
        RuntimeStructuredUpdate::new(
            "chip_group_keyboard_dismiss",
            "chip_group_chip_dismissed",
            chip_group_dismiss_label(self.keyboard_dismissed),
        )
    }

    pub(in crate::visual) fn apply_option(&mut self, setting: &str) {
        match setting {
            "chip_group.label" => self.label_changed = true,
            "chip_group.chip_count" => self.chip_count_five = true,
            "chip_group.wrap" => self.wrap_enabled = true,
            "chip_group.overflow" => self.overflow_menu = true,
            "chip_group.reorder" => self.reorder_enabled = true,
            "chip_group.gap" => self.gap_eight = true,
            "chip_group.available_width" => self.width_expanded = true,
            "chip_group.overflow_trigger_width" => self.trigger_wide = true,
            "chip_group.hidden_count" => self.hidden_count_two = true,
            _ => {}
        }
    }
}

pub(super) const fn attachment_status_label(status_error: bool) -> &'static str {
    if status_error {
        "status=error"
    } else {
        "status=unknown"
    }
}

pub(super) const fn attachment_retry_label(retried: bool) -> &'static str {
    if retried {
        "retry=requested"
    } else {
        "retry=ignored"
    }
}

pub(super) const fn chip_group_overflow_label(open: bool) -> &'static str {
    if open {
        "overflow=open"
    } else {
        "overflow=closed"
    }
}
