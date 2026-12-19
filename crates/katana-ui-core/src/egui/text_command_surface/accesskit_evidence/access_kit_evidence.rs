use super::{
    AccessKitBoundsSnapshot, AccessKitEvidence, AccessKitEvidenceLedger, AccessKitEvidenceSnapshot,
    AccessKitFrameEvidence, AccessKitTargetClass, AccessKitTextInputNode, BoundAccessKitEvidence,
    Digest, KucRootEventBatchContext, LEDGER_ID, Ledger, Serialize, Sha256, UiRect,
    target_class_name,
};

impl BoundAccessKitEvidence {
    pub(crate) fn matching_entries(
        &self,
        context: &KucRootEventBatchContext,
        root_identity: &str,
    ) -> &[AccessKitEvidence] {
        if self.matches(context, root_identity) {
            self.entries.as_slice()
        } else {
            &[]
        }
    }

    pub(crate) fn matches(&self, context: &KucRootEventBatchContext, root_identity: &str) -> bool {
        self.root_identity == root_identity
            && self.state_revision == context.state_revision()
            && self.correlation_fingerprint == context.correlation_fingerprint()
    }
}

pub(super) fn ledger_id() -> egui::Id {
    egui::Id::unique(LEDGER_ID)
}

impl AccessKitEvidenceLedger {
    pub(super) fn begin_frame(ctx: &egui::Context) {
        ctx.data_mut(|data| data.insert_temp(ledger_id(), Ledger::default()));
    }

    pub(super) fn record(ctx: &egui::Context, evidence: AccessKitEvidence) {
        ctx.data_mut(|data| {
            let mut ledger = data.get_temp::<Ledger>(ledger_id()).unwrap_or_default();
            ledger.0.entries.push(evidence);
            data.insert_temp(ledger_id(), ledger);
        });
    }

    pub(super) fn record_text_input_node(ctx: &egui::Context, node: AccessKitTextInputNode) {
        ctx.data_mut(|data| {
            let mut ledger = data.get_temp::<Ledger>(ledger_id()).unwrap_or_default();
            ledger.0.text_input_nodes.push(node);
            data.insert_temp(ledger_id(), ledger);
        });
    }

    pub(super) fn publish_labeled_button_accesskit(
        ui: &egui::Ui,
        id: egui::Id,
        label: &str,
        disabled: bool,
        bounds: UiRect,
        target_identity: &str,
        target_class: AccessKitTargetClass,
    ) {
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_role(egui::accesskit::Role::Button);
            node.set_label(label);
            node.set_bounds(egui::accesskit::Rect {
                x0: bounds.x.into(),
                y0: bounds.y.into(),
                x1: bounds.x.saturating_add(bounds.width as i32).into(),
                y1: bounds.y.saturating_add(bounds.height as i32).into(),
            });
            node.add_action(egui::accesskit::Action::Click);
            if disabled {
                node.set_disabled();
            }
        });
        Self::record(
            ui.ctx(),
            AccessKitEvidence {
                response_id: id,
                bounds,
                label: label.to_owned(),
                disabled,
                target_identity: target_identity.to_owned(),
                target_class,
            },
        );
    }

    pub(super) fn record_custom(
        ctx: &egui::Context,
        response_id: egui::Id,
        bounds: UiRect,
        label: &str,
        disabled: bool,
        target_identity: &str,
        target_class: AccessKitTargetClass,
    ) {
        Self::record(
            ctx,
            AccessKitEvidence {
                response_id,
                bounds,
                label: label.to_owned(),
                disabled,
                target_identity: target_identity.to_owned(),
                target_class,
            },
        );
    }

    pub(super) fn finish_frame(ctx: &egui::Context) -> AccessKitFrameEvidence {
        ctx.data_mut(|data| data.get_temp::<Ledger>(ledger_id()).unwrap_or_default().0)
    }

    pub(super) fn snapshot_hash(entries: &[AccessKitEvidence]) -> Result<String, String> {
        let material: Vec<_> = entries
            .iter()
            .map(|entry| AccessKitEvidenceSnapshot {
                response_id: format!("{:?}", entry.response_id),
                bounds: AccessKitBoundsSnapshot::from(entry.bounds),
                label: &entry.label,
                disabled: entry.disabled,
                target_class: target_class_name(entry.target_class),
            })
            .collect();
        hash_serialized(&material)
    }
}

impl From<UiRect> for AccessKitBoundsSnapshot {
    fn from(bounds: UiRect) -> Self {
        Self {
            x: bounds.x,
            y: bounds.y,
            width: bounds.width,
            height: bounds.height,
        }
    }
}

pub(super) fn hash_serialized(value: &impl Serialize) -> Result<String, String> {
    serde_json::to_vec(value)
        .map(|bytes| hex::encode(Sha256::digest(bytes)))
        .map_err(|error| error.to_string())
}

impl BoundAccessKitEvidence {
    pub(super) fn bind_frame(
        entries: Vec<AccessKitEvidence>,
        root_identity: &str,
        context: &KucRootEventBatchContext,
    ) -> Self {
        Self {
            root_identity: root_identity.to_owned(),
            state_revision: context.state_revision(),
            correlation_fingerprint: context.correlation_fingerprint().to_owned(),
            entries,
        }
    }
}
