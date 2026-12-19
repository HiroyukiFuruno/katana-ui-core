use super::{
    TabStripCorrelation, TabStripDropPolicy, TabStripGroupDescriptor,
    TabStripNavigationPresentation, TabStripProjection, TabStripProjectionLease, TabStripRootItem,
    TabStripScrollPresentation, TabStripSurfaceCapabilities, TabStripTabDescriptor,
};

impl std::fmt::Debug for TabStripGroupDescriptor {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = self.label.value.len();
        let _ = self
            .accessibility_label
            .as_ref()
            .map(|value| value.value.len());
        let _ = self.tabs.len();
        let _ = self.groups.len();
        let _ = self.swatches.len();
        let _ = self.popup.as_ref().map(|value| value.entries.len());
        formatter
            .debug_struct("TabStripGroupDescriptor")
            .field("target", &self.target)
            .field("label", &"<opaque>")
            .field(
                "accessibility_label",
                &self.accessibility_label.as_ref().map(|_| "<opaque>"),
            )
            .field("capabilities", &self.capabilities)
            .field("tabs", &"<opaque>")
            .field("groups", &"<opaque>")
            .field("swatches", &"<opaque>")
            .finish()
    }
}

impl TabStripProjection {
    #[must_use]
    pub fn new(revision: u64, correlation: TabStripCorrelation) -> Self {
        Self {
            revision,
            correlation,
            groups: Vec::new(),
            tabs: Vec::new(),
            root_items: Vec::new(),
            capabilities: TabStripSurfaceCapabilities::new(),
            navigation: None,
            scroll_presentation: TabStripScrollPresentation::new(),
            drop_policy: TabStripDropPolicy::Region,
        }
    }

    #[must_use]
    pub fn tab(mut self, value: TabStripTabDescriptor) -> Self {
        let index = self.tabs.len();
        self.tabs.push(value);
        self.root_items.push(TabStripRootItem::Tab(index));
        self
    }

    #[must_use]
    pub fn group(mut self, value: TabStripGroupDescriptor) -> Self {
        let index = self.groups.len();
        self.groups.push(value);
        self.root_items.push(TabStripRootItem::Group(index));
        self
    }

    #[must_use]
    pub const fn capabilities(mut self, value: TabStripSurfaceCapabilities) -> Self {
        self.capabilities = value;
        self
    }

    #[must_use]
    pub fn navigation(mut self, value: TabStripNavigationPresentation) -> Self {
        self.navigation = Some(value);
        self
    }

    /// Sets the opt-in insertion boundary policy.
    #[must_use]
    pub const fn drop_policy(mut self, value: TabStripDropPolicy) -> Self {
        self.drop_policy = value;
        self
    }

    #[must_use]
    pub const fn scroll_presentation(mut self, value: TabStripScrollPresentation) -> Self {
        self.scroll_presentation = value;
        self
    }
}

impl TabStripCorrelation {
    #[must_use]
    pub fn from_opaque_bytes(payload: impl Into<Vec<u8>>) -> Self {
        Self {
            payload: payload.into().into_boxed_slice(),
        }
    }

    pub(crate) fn copy_for_route(&self) -> Self {
        Self::from_opaque_bytes(self.payload.to_vec())
    }
}

impl std::fmt::Debug for TabStripCorrelation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = self.payload.len();
        formatter.write_str("TabStripCorrelation(..)")
    }
}

impl TabStripProjectionLease {
    #[must_use]
    pub fn new(projection: TabStripProjection) -> Self {
        Self {
            projection,
            proposal_port: None,
        }
    }

    pub fn with_proposal_port<P>(mut self, port: P) -> Self
    where
        P: super::super::super::tab_strip_proposal_port::TabStripProposalPort + 'static,
    {
        self.proposal_port = Some(
            super::super::super::tab_strip_proposal_port::TabStripProposalPortHandle::new(port),
        );
        self
    }

    pub(crate) fn into_parts(
        self,
    ) -> (
        TabStripProjection,
        Option<super::super::super::tab_strip_proposal_port::TabStripProposalPortHandle>,
    ) {
        (self.projection, self.proposal_port)
    }
}
