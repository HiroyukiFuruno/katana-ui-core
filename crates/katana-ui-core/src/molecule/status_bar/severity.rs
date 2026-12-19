use super::{
    PlacementConsumer, PlacementEngine, PlacementRequest, PlacementResult, StatusBar, UiNode,
    UiNodeKind, UiTone, UiVariant, segment_nodes,
};

impl StatusBar {
    #[must_use]
    pub fn severity(mut self, value: UiTone) -> Self {
        self.status.severity = value;
        self
    }

    #[must_use]
    pub fn variant(mut self, value: UiVariant) -> Self {
        self.status.variant = value;
        self
    }

    #[must_use]
    pub const fn severity_value(&self) -> UiTone {
        self.status.severity
    }

    #[must_use]
    pub fn resolve_popover_placement(
        &self,
        id: &str,
        request: &PlacementRequest,
    ) -> Option<PlacementResult> {
        self.segments
            .iter()
            .any(|segment| segment.id == id && segment.popover.is_some())
            .then(|| PlacementEngine::resolve_for(PlacementConsumer::Popover, request))
    }
}

impl From<StatusBar> for UiNode {
    fn from(value: StatusBar) -> Self {
        let segment_nodes = segment_nodes(&value);
        let mut node = UiNode::from_state(UiNodeKind::StatusBar, value.label, value.state_id)
            .common(value.common)
            .status(value.status)
            .size(value.density.into());
        for child in value.children.into_iter().chain(segment_nodes) {
            node = node.child(child);
        }
        node
    }
}
