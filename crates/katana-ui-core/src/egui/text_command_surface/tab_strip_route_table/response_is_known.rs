use super::TabStripRouteTable;

impl TabStripRouteTable {
    pub(in super::super) fn response_is_known(&self, response_id: egui::Id) -> bool {
        self.frame_routes.contains_key(&response_id)
    }
}

pub(super) fn origin_for_path(
    path: &str,
) -> super::super::tab_strip_proposal_port::TabStripProposalOrigin {
    use super::super::tab_strip_proposal_port::TabStripProposalOrigin as Origin;
    if path.starts_with("tab-strip-") {
        return Origin::Navigation;
    }
    if path.contains("-popup-") {
        return Origin::GroupPopup;
    }
    if path.contains("-menu-") {
        return Origin::ContextMenu;
    }
    if path.ends_with("-trailing") {
        return Origin::TrailingControl;
    }
    if path.ends_with("-header") {
        return Origin::GroupHeader;
    }
    Origin::TabBody
}
