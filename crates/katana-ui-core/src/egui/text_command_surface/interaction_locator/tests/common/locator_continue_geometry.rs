use super::*;

pub(crate) fn locator(
    root: &str,
    revision: u64,
    targets: Vec<LocatorTarget>,
) -> KucInteractionLocator {
    KucInteractionLocator {
        root_identity: root.to_owned(),
        state_revision: revision,
        frame_serial: revision,
        correlation_fingerprint: format!("correlation-{revision}"),
        targets,
        ambiguous_bounds: Vec::new(),
        hidden: HashSet::new(),
        requested: RefCell::new(HashSet::new()),
        selection_geometry: None,
        selection_established: false,
        floating_visible: false,
        search_visible: false,
        search_query_focused: false,
    }
}

pub(crate) fn locator_for_continue(
    root: &str,
    revision: u64,
    targets: Vec<LocatorTarget>,
    search_visible: bool,
    search_query_focused: bool,
    selection_established: bool,
    floating_visible: bool,
) -> KucInteractionLocator {
    KucInteractionLocator {
        root_identity: root.to_owned(),
        state_revision: revision,
        frame_serial: revision,
        correlation_fingerprint: format!("correlation-{revision}"),
        targets,
        ambiguous_bounds: Vec::new(),
        hidden: HashSet::new(),
        requested: RefCell::new(HashSet::new()),
        selection_geometry: Some(TextSelectionGeometry {
            start: egui::pos2(TEXT_SELECTION_START_X, TEXT_SELECTION_Y),
            midpoint: egui::pos2(TEXT_SELECTION_MID_X, TEXT_SELECTION_Y),
            end: egui::pos2(TEXT_SELECTION_END_X, TEXT_SELECTION_Y),
        }),
        selection_established,
        floating_visible,
        search_visible,
        search_query_focused,
    }
}

pub(crate) fn click_geometry_locator(root: &str, revision: u64) -> KucInteractionLocator {
    locator_for_continue(root, revision, Vec::new(), false, false, true, false)
}

pub(crate) fn text_selection_locator_for_continue(
    root: &str,
    revision: u64,
) -> KucInteractionLocator {
    locator_for_continue(root, revision, Vec::new(), false, false, true, true)
}

pub(crate) fn search_locator_for_continue(
    root: &str,
    revision: u64,
    search_query_focused: bool,
    search_visible: bool,
) -> KucInteractionLocator {
    locator_for_continue(
        root,
        revision,
        vec![
            target("search-query", KucInteractionActionClass::TextInput, false),
            target(
                "search:next",
                KucInteractionActionClass::SearchControl,
                false,
            ),
            target(
                "search:previous",
                KucInteractionActionClass::SearchControl,
                false,
            ),
            target(
                "search:close",
                KucInteractionActionClass::SearchControl,
                false,
            ),
        ],
        search_visible,
        search_query_focused,
        true,
        true,
    )
}

pub(crate) fn target(id: &str, class: KucInteractionActionClass, disabled: bool) -> LocatorTarget {
    LocatorTarget {
        action_identity: id.to_owned(),
        action_class: class,
        disabled,
        evidence: AccessKitEvidence {
            response_id: egui::Id::unique(("test", id)),
            bounds: crate::render_model::UiRect::new(
                ZERO_I32,
                ZERO_I32,
                TEST_BOUNDS_SIZE_PX,
                TEST_BOUNDS_SIZE_PX,
            ),
            label: id.to_owned(),
            disabled,
            target_identity: id.to_owned(),
            target_class: accesskit_class(class),
        },
    }
}

pub(crate) fn click_selector(id: &str, class: KucInteractionActionClass) -> KucInteractionSelector {
    KucInteractionSelector::new(id.to_owned(), class)
}

pub(crate) fn evidence_for_toolbar_match(
    evidence: &[AccessKitEvidence],
    target: &str,
) -> AccessKitEvidence {
    evidence_for(evidence, target, KucInteractionActionClass::Toolbar, false)
        .expect("target exists for toolbar")
}

pub(crate) fn search_text_geometry() -> TextSelectionGeometry {
    TextSelectionGeometry {
        start: egui::pos2(TEXT_SELECTION_START_X, TEXT_SELECTION_Y),
        midpoint: egui::pos2(TEXT_SELECTION_MID_X, TEXT_SELECTION_Y),
        end: egui::pos2(TEXT_SELECTION_END_X, TEXT_SELECTION_Y),
    }
}

pub(crate) fn search_text_geometry_points() -> TextSelectionGeometry {
    search_text_geometry()
}
