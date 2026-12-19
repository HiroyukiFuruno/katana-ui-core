use super::{
    AttachmentChip, AttachmentChipEvent, AttachmentProgress, Button, UiInteractionState, UiNode,
    UiNodeKind,
};

impl AttachmentChip {
    pub(super) fn record_event(&mut self, event: AttachmentChipEvent) -> Vec<AttachmentChipEvent> {
        self.callback_log.push(event.clone());
        vec![event]
    }
}

impl From<AttachmentChip> for UiNode {
    fn from(value: AttachmentChip) -> Self {
        let chip = value.effective_chip();
        let progress = value
            .progress
            .map(AttachmentProgress::percent)
            .unwrap_or_default();
        let retry_visible = value.retry_action_visible();
        let mut node = UiNode::new(UiNodeKind::AttachmentChip, value.name)
            .interaction(UiInteractionState {
                value: format!("{:?}", value.status),
                item_count: usize::from(value.progress.is_some()),
                ..UiInteractionState::default()
            })
            .progress(value.progress.is_some(), progress)
            .child(chip);
        if retry_visible {
            node = node.child(Button::new(value.retry_action_label));
        }
        node
    }
}
