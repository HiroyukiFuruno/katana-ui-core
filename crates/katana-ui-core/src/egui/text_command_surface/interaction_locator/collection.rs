use super::targets::{
    append_context_menu_targets, append_generic_targets, append_search_targets,
    append_search_text_input_target, append_text_surface_context_target, append_toolbar_targets,
};
use super::types::{KucInteractionActionClass, LocatorTarget};
use super::{AccessKitEvidence, EguiTextCommandSurfaceOutput, HashSet};

pub(super) struct LocatorTargetCollection;
impl LocatorTargetCollection {
    pub(super) fn collect(
        output: &EguiTextCommandSurfaceOutput,
        evidence: &[AccessKitEvidence],
    ) -> (
        Vec<LocatorTarget>,
        HashSet<(String, KucInteractionActionClass)>,
    ) {
        let mut targets = Vec::new();
        let mut hidden = HashSet::new();
        Self::append_chrome(output, evidence, &mut targets, &mut hidden);
        if let Some(search) = output.search.as_ref() {
            append_search_targets(&mut targets, &search.record, evidence);
            append_search_text_input_target(&mut targets, &search.record, evidence);
        }
        if output.context_menu.is_some()
            && output
                .context_menu
                .as_ref()
                .is_none_or(|value| value.record.is_none())
        {
            append_text_surface_context_target(&mut targets, evidence);
        }
        if let Some(menu) = output
            .context_menu
            .as_ref()
            .and_then(|value| value.record.as_ref())
        {
            append_context_menu_targets(&mut targets, menu, evidence);
        }
        append_generic_targets(&mut targets, evidence);
        /* WHY: 古いhidden情報より、現在のframeに結び付いたAccessKitの対象を優先する。 */
        for target in &targets {
            hidden.remove(&(target.action_identity.clone(), target.action_class));
        }
        (targets, hidden)
    }
    fn append_chrome(
        output: &EguiTextCommandSurfaceOutput,
        evidence: &[AccessKitEvidence],
        targets: &mut Vec<LocatorTarget>,
        hidden: &mut HashSet<(String, KucInteractionActionClass)>,
    ) {
        if let Some(toolbar) = output.toolbar.as_ref() {
            append_toolbar_targets(
                targets,
                &toolbar.record,
                KucInteractionActionClass::Toolbar,
                evidence,
            );
            for item_id in &toolbar.record.hidden_item_ids {
                hidden.insert((item_id.clone(), KucInteractionActionClass::DropdownItem));
            }
        }
        if let Some(floating) = output
            .floating
            .as_ref()
            .and_then(|value| value.record.as_ref())
        {
            append_toolbar_targets(
                targets,
                &floating.toolbar,
                KucInteractionActionClass::FloatingToolbar,
                evidence,
            );
        }
    }
}
