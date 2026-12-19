use super::{
    OVERLAY_PADDING_PX, OVERLAY_ROW_HEIGHT_PX, OVERLAY_WIDTH_PX, TabStripGroupTarget,
    TabStripProposalOperation, TabStripProposalPortHandle, TabStripText, TextArea,
    TextAreaNewlineKey, TextAreaSubmitKey, TextAreaWrapPolicy, TextSurface, TextSurfaceAction,
    TextSurfaceFocusRequest, TextSurfaceFocusRequestToken, TextSurfaceProps, TextSurfaceViewport,
    pass_commit, tab_strip_projection_lease,
};

#[derive(Clone)]
pub(super) enum TabStripOverlayState {
    Closed,
    TabMenu {
        path: String,
        anchor: egui::Pos2,
        submenu_path: Vec<usize>,
    },
    GroupPopup {
        path: String,
        anchor: egui::Pos2,
        submenu_path: Vec<usize>,
        rename: Option<Box<TabStripRenameDraft>>,
    },
}

#[derive(Clone)]
pub(super) struct TabStripRenameDraft {
    pub(super) surface: TextSurface,
    pub(super) initial: String,
    pub(super) requested_start: bool,
    pub(super) batch_submitted: bool,
}

impl TabStripRenameDraft {
    pub(super) fn new(initial: &str, placeholder: &str) -> Self {
        let text_area = TextArea::new("kuc.overlay.single-line-input")
            .stable_state_id("kuc.overlay.single-line-input")
            .value(initial)
            .placeholder(placeholder)
            .min_rows(1)
            .max_rows(1)
            .auto_grow(false)
            .wrap_policy(TextAreaWrapPolicy::None)
            .submit_key(TextAreaSubmitKey::Enter)
            .newline_key(TextAreaNewlineKey::Disabled)
            .ime_enabled(true);
        let mut props = TextSurfaceProps::new(
            text_area,
            Vec::new(),
            TextSurfaceViewport::new(
                0,
                0,
                (OVERLAY_WIDTH_PX - OVERLAY_PADDING_PX * 2.0) as u32,
                OVERLAY_ROW_HEIGHT_PX as u32,
            ),
        );
        props.accessibility_label = placeholder.to_owned();
        props.focus_request = Some(TextSurfaceFocusRequest::new(
            TextSurfaceFocusRequestToken::new("kuc.overlay.single-line-input.focus"),
            true,
        ));
        let mut surface = TextSurface::new(props);
        let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));
        Self {
            surface,
            initial: initial.to_owned(),
            requested_start: false,
            batch_submitted: false,
        }
    }

    pub(super) fn value(&self) -> &str {
        &self.surface.state().text_area.value
    }

    pub(super) fn changed(&self) -> bool {
        self.value() != self.initial
    }
}

pub(super) struct TabStripPendingRenameStart {
    pub(super) target: TabStripGroupTarget,
    pub(super) correlation: tab_strip_projection_lease::TabStripCorrelation,
    pub(super) port: TabStripProposalPortHandle,
    pub(super) commit: pass_commit::TabStripPassCommit,
}

pub(super) struct TabStripPendingRenameChanges {
    pub(super) target: TabStripGroupTarget,
    pub(super) correlation: tab_strip_projection_lease::TabStripCorrelation,
    pub(super) port: TabStripProposalPortHandle,
    pub(super) commit: pass_commit::TabStripPassCommit,
    pub(super) names: Vec<TabStripText>,
    pub(super) before: Option<TabStripOverlayState>,
}

pub(super) struct TabStripPendingProposalBatch {
    pub(super) correlation: tab_strip_projection_lease::TabStripCorrelation,
    pub(super) port: TabStripProposalPortHandle,
    pub(super) commit: pass_commit::TabStripPassCommit,
    pub(super) operations: Vec<TabStripProposalOperation>,
}
