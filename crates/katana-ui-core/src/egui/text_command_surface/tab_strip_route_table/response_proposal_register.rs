use super::{
    BTreeMap, BTreeSet, HashMap, TabStripCorrelation, TabStripFrameRoute, TabStripProjection,
    TabStripProposalOperation, TabStripRoute, TabStripRouteTable, UiRect, capabilities, identity,
    origin_for_path,
};

impl TabStripRouteTable {
    pub(in super::super) fn from_projection(projection: &TabStripProjection) -> Self {
        let mut routes = BTreeMap::new();
        if let Some(navigation) = projection.navigation.as_ref() {
            let _ = navigation;
            routes.insert("tab-strip-previous".to_owned(), TabStripRoute::Previous);
            routes.insert("tab-strip-next".to_owned(), TabStripRoute::Next);
            if projection
                .navigation
                .as_ref()
                .is_some_and(|value| value.overflow.is_some())
            {
                routes.insert("tab-strip-overflow".to_owned(), TabStripRoute::OpenOverflow);
            }
        }
        if projection.root_items.is_empty() {
            for (index, tab) in projection.tabs.iter().enumerate() {
                Self::insert_tab(&mut routes, tab, format!("root-tab-{index}"));
            }
            for (index, group) in projection.groups.iter().enumerate() {
                Self::insert_group(&mut routes, group, format!("root-group-{index}"));
            }
        } else {
            Self::insert_root_items(&mut routes, projection);
        }
        let blocked_paths: BTreeSet<_> = routes
            .iter()
            .filter(|(_, route)| !capabilities::RouteCapabilities::allows(projection, route))
            .map(|(path, _)| path.clone())
            .collect();
        routes.retain(|path, _| !blocked_paths.contains(path));
        Self {
            correlation: projection.correlation.copy_for_route(),
            routes,
            identities: identity::projection_identities(projection),
            blocked_paths,
            frame_response_paths: HashMap::new(),
            frame_routes: HashMap::new(),
        }
    }

    pub(in super::super) fn begin_frame(&mut self) {
        self.frame_response_paths.clear();
        self.frame_routes.clear();
    }

    pub(in super::super) fn correlation_for_proposal(&self) -> TabStripCorrelation {
        self.correlation.copy_for_route()
    }

    pub(in super::super) fn register_response(
        &mut self,
        path: &str,
        response_id: egui::Id,
        bounds: UiRect,
        label: &str,
        disabled: bool,
    ) {
        if self.routes.contains_key(path) || self.blocked_paths.contains(path) {
            self.frame_response_paths
                .insert(response_id, path.to_owned());
            self.frame_routes.insert(
                response_id,
                TabStripFrameRoute {
                    path: path.to_owned(),
                    bounds,
                    label: label.to_owned(),
                    disabled: disabled || self.blocked_paths.contains(path),
                },
            );
        }
    }

    /// Registers a current-frame interactive parent that intentionally has no host proposal.
    pub(in super::super) fn register_submenu_response(
        &mut self,
        path: &str,
        response_id: egui::Id,
        bounds: UiRect,
        label: &str,
        disabled: bool,
    ) {
        self.frame_response_paths
            .insert(response_id, path.to_owned());
        self.frame_routes.insert(
            response_id,
            TabStripFrameRoute {
                path: path.to_owned(),
                bounds,
                label: label.to_owned(),
                disabled,
            },
        );
    }

    pub(in super::super) fn proposal_for(
        &self,
        path: &str,
    ) -> Option<(TabStripCorrelation, TabStripProposalOperation)> {
        self.routes
            .get(path)
            .map(|route| (self.correlation.copy_for_route(), route.proposal()))
    }

    pub(in super::super) fn proposal_for_response(
        &self,
        response_id: egui::Id,
    ) -> Option<(TabStripCorrelation, TabStripProposalOperation)> {
        self.frame_routes
            .get(&response_id)
            .filter(|route| !route.disabled)
            .map(|route| route.path.as_str())
            .and_then(|path| self.proposal_for(path))
    }

    pub(in super::super) fn rename_proposal_for(
        &self,
        path: &str,
        name: super::super::tab_strip_projection_lease::TabStripText,
    ) -> Option<(TabStripCorrelation, TabStripProposalOperation)> {
        match self.routes.get(path)? {
            TabStripRoute::RenameGroup(group) => Some((
                self.correlation.copy_for_route(),
                TabStripProposalOperation::RenameGroup {
                    group: group.copy_for_route(),
                    name,
                },
            )),
            _ => None,
        }
    }

    pub(in super::super) fn route_for_response(
        &self,
        response_id: egui::Id,
    ) -> Option<(&UiRect, &str, bool)> {
        self.frame_routes.get(&response_id).map(|route| {
            let _ = &route.path;
            (&route.bounds, route.label.as_str(), route.disabled)
        })
    }

    pub(in super::super) fn origin_for_response(
        &self,
        response_id: egui::Id,
    ) -> Option<super::super::tab_strip_proposal_port::TabStripProposalOrigin> {
        let path = &self.frame_routes.get(&response_id)?.path;
        Some(origin_for_path(path))
    }

    pub(in super::super) fn response_is_disabled(&self, response_id: egui::Id) -> bool {
        self.frame_routes
            .get(&response_id)
            .is_some_and(|route| route.disabled)
    }
}
