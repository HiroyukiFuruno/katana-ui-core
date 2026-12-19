use super::{
    BoundAccessKitEvidence, EguiTextCommandSurfaceOutput, HashSet, KucInteractionActionClass,
    KucInteractionLocator, KucInteractionLocatorError, KucInteractionRequestError,
    KucInteractionSelector, KucOpaqueClickContinuation, KucOpaqueInteractionRequest,
    KucRootEventBatchContext, OpaqueClickPhase, RefCell, TEXT_SURFACE_CONTEXT_TARGET_ID,
    TextSelectionGeometry, center, overlapping_enabled_bounds,
};

impl KucInteractionLocator {
    #[must_use]
    pub const fn state_revision(&self) -> u64 {
        self.state_revision
    }

    pub(crate) fn from_output(
        root_identity: &str,
        context: &KucRootEventBatchContext,
        frame_serial: u64,
        output: &EguiTextCommandSurfaceOutput,
        bound_evidence: &BoundAccessKitEvidence,
    ) -> Self {
        let evidence = bound_evidence.matching_entries(context, root_identity);
        let (targets, hidden) =
            super::super::collection::LocatorTargetCollection::collect(output, evidence);
        let search_visible = output.search.is_some();
        let search_query_focused = output.search.as_ref().is_some_and(|search| {
            search.record.focused_target.as_deref() == Some(search.record.query.hit_target.as_str())
        });
        Self {
            root_identity: root_identity.to_owned(),
            state_revision: context.state_revision(),
            frame_serial,
            correlation_fingerprint: context.correlation_fingerprint().to_owned(),
            ambiguous_bounds: overlapping_enabled_bounds(&targets),
            targets,
            hidden,
            requested: RefCell::new(HashSet::new()),
            selection_geometry: TextSelectionGeometry::from_output(output),
            selection_established: !output.text.record.frame.selection.range.is_collapsed(),
            floating_visible: output
                .floating
                .as_ref()
                .and_then(|floating| floating.record.as_ref())
                .is_some(),
            search_visible,
            search_query_focused,
        }
    }

    pub fn request(
        &self,
        selector: KucInteractionSelector,
    ) -> Result<KucOpaqueInteractionRequest, KucInteractionLocatorError> {
        let key = (selector.action_identity.clone(), selector.action_class);
        if !self.requested.borrow_mut().insert(key.clone()) {
            return Err(KucInteractionLocatorError::Duplicate);
        }
        if self.hidden.contains(&key) {
            return Err(KucInteractionLocatorError::Hidden);
        }
        let mut selected = None;
        let mut duplicate = false;
        for target in self.targets.iter().filter(|target| {
            target.action_identity == selector.action_identity
                && target.action_class == selector.action_class
        }) {
            if selected.is_some() {
                duplicate = true;
                break;
            }
            selected = Some(target);
        }
        let target = selected.ok_or(KucInteractionLocatorError::Missing)?;
        if duplicate
            || (!target.disabled && self.ambiguous_bounds.contains(&target.evidence.bounds))
        {
            return Err(KucInteractionLocatorError::Ambiguous);
        }
        if target.disabled {
            return Err(KucInteractionLocatorError::Disabled);
        }
        Ok(KucOpaqueInteractionRequest {
            root_identity: self.root_identity.clone(),
            state_revision: self.state_revision,
            correlation_fingerprint: self.correlation_fingerprint.clone(),
            events: Self::pointer_request_events(selector.action_class, target.evidence.bounds),
            queued: false,
        })
    }

    pub(super) fn pointer_request_events(
        action_class: KucInteractionActionClass,
        bounds: crate::render_model::UiRect,
    ) -> Vec<egui::Event> {
        let point = center(bounds);
        let modifiers = egui::Modifiers::default();
        vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button: if action_class == KucInteractionActionClass::TextSurfaceContextTarget {
                    egui::PointerButton::Secondary
                } else {
                    egui::PointerButton::Primary
                },
                pressed: true,
                modifiers,
            },
            egui::Event::PointerButton {
                pos: point,
                button: if action_class == KucInteractionActionClass::TextSurfaceContextTarget {
                    egui::PointerButton::Secondary
                } else {
                    egui::PointerButton::Primary
                },
                pressed: false,
                modifiers,
            },
        ]
    }

    pub fn begin_click(
        &self,
        selector: KucInteractionSelector,
    ) -> Result<KucOpaqueClickContinuation, KucInteractionLocatorError> {
        let request = self.request(selector.clone())?;
        let event = self.click_event(&selector, OpaqueClickPhase::Aim)?;
        Ok(KucOpaqueClickContinuation {
            root_identity: request.root_identity,
            frame_serial: self.frame_serial,
            selector,
            event,
            phase: OpaqueClickPhase::Aim,
            applied: false,
        })
    }

    /// Requests the generic physical context-menu opener for this frame's text surface.
    ///
    /// The target identity and geometry are resolved and retained inside KUC. The caller only
    /// receives an opaque request that can be applied to the next root input frame.
    pub fn request_context_open(
        &self,
    ) -> Result<KucOpaqueInteractionRequest, KucInteractionLocatorError> {
        self.request(KucInteractionSelector::new(
            TEXT_SURFACE_CONTEXT_TARGET_ID,
            KucInteractionActionClass::TextSurfaceContextTarget,
        ))
    }

    pub fn queue_request(
        &self,
        mut request: KucOpaqueInteractionRequest,
        input: &mut egui::RawInput,
    ) -> Result<(), KucInteractionRequestError> {
        if request.root_identity != self.root_identity {
            return Err(KucInteractionRequestError::RootMismatch);
        }
        if request.state_revision != self.state_revision
            || request.correlation_fingerprint != self.correlation_fingerprint
        {
            return Err(KucInteractionRequestError::Stale);
        }
        request.apply_to_raw_input_once(input)
    }
}
