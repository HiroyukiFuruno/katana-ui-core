//! KUC-private structural routes for the retained tab-strip renderer.
//!
//! Projection descriptors carry host-issued opaque targets only while the lease
//! is consumed. Pointer and keyboard paths resolve through this table, so the
//! renderer never derives a proposal directly from a visible descriptor.

use super::tab_strip_projection_lease::{
    TabStripCorrelation, TabStripGroupDescriptor, TabStripGroupTarget, TabStripProjection,
    TabStripSwatchTarget, TabStripTabTarget,
};
use super::tab_strip_proposal_port::TabStripProposalOperation;
use crate::render_model::UiRect;
use std::collections::{BTreeMap, BTreeSet, HashMap};

mod build;
mod capabilities;
mod identity;

#[cfg(test)]
#[path = "tab_strip_route_table/identity_tests.rs"]
mod identity_tests;
mod menu_routes;
#[cfg(test)]
mod menu_tests;
mod proposal;

#[cfg(test)]
#[path = "tab_strip_route_table/coverage_tests.rs"]
mod coverage_tests;

pub(super) struct TabStripRouteTable {
    correlation: TabStripCorrelation,
    routes: BTreeMap<String, TabStripRoute>,
    identities: BTreeMap<String, egui::Id>,
    blocked_paths: BTreeSet<String>,
    frame_response_paths: HashMap<egui::Id, String>,
    frame_routes: HashMap<egui::Id, TabStripFrameRoute>,
}

struct TabStripFrameRoute {
    path: String,
    bounds: UiRect,
    label: String,
    disabled: bool,
}

enum TabStripRoute {
    SelectTab(TabStripTabTarget),
    Previous,
    Next,
    OpenOverflow,
    RequestClose(TabStripTabTarget),
    CloseOthers(TabStripTabTarget),
    CloseAll,
    CloseToLeft(TabStripTabTarget),
    CloseToRight(TabStripTabTarget),
    RestoreClosed,
    Unpin(TabStripTabTarget),
    Pin(TabStripTabTarget),
    CreateGroup(TabStripTabTarget),
    MoveTabToGroup {
        tab: TabStripTabTarget,
        group: TabStripGroupTarget,
    },
    RemoveFromGroup(TabStripTabTarget),
    SetGroupCollapsed {
        group: TabStripGroupTarget,
        collapsed: bool,
    },
    RenameGroup(TabStripGroupTarget),
    RecolorGroup {
        group: TabStripGroupTarget,
        swatch: TabStripSwatchTarget,
    },
    Ungroup(TabStripGroupTarget),
    CloseGroup(TabStripGroupTarget),
}

impl TabStripRouteTable {
    pub(super) fn from_projection(projection: &TabStripProjection) -> Self {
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

    pub(super) fn begin_frame(&mut self) {
        self.frame_response_paths.clear();
        self.frame_routes.clear();
    }

    pub(super) fn correlation_for_proposal(&self) -> TabStripCorrelation {
        self.correlation.copy_for_route()
    }

    pub(super) fn register_response(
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
    pub(super) fn register_submenu_response(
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

    pub(super) fn proposal_for(
        &self,
        path: &str,
    ) -> Option<(TabStripCorrelation, TabStripProposalOperation)> {
        self.routes
            .get(path)
            .map(|route| (self.correlation.copy_for_route(), route.proposal()))
    }

    pub(super) fn proposal_for_response(
        &self,
        response_id: egui::Id,
    ) -> Option<(TabStripCorrelation, TabStripProposalOperation)> {
        self.frame_routes
            .get(&response_id)
            .filter(|route| !route.disabled)
            .map(|route| route.path.as_str())
            .and_then(|path| self.proposal_for(path))
    }

    pub(super) fn rename_proposal_for(
        &self,
        path: &str,
        name: super::tab_strip_projection_lease::TabStripText,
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

    pub(super) fn route_for_response(
        &self,
        response_id: egui::Id,
    ) -> Option<(&UiRect, &str, bool)> {
        self.frame_routes.get(&response_id).map(|route| {
            let _ = &route.path;
            (&route.bounds, route.label.as_str(), route.disabled)
        })
    }

    pub(super) fn origin_for_response(
        &self,
        response_id: egui::Id,
    ) -> Option<super::tab_strip_proposal_port::TabStripProposalOrigin> {
        let path = &self.frame_routes.get(&response_id)?.path;
        Some(origin_for_path(path))
    }

    pub(super) fn response_is_disabled(&self, response_id: egui::Id) -> bool {
        self.frame_routes
            .get(&response_id)
            .is_some_and(|route| route.disabled)
    }

    pub(super) fn response_is_known(&self, response_id: egui::Id) -> bool {
        self.frame_routes.contains_key(&response_id)
    }
}

fn origin_for_path(path: &str) -> super::tab_strip_proposal_port::TabStripProposalOrigin {
    use super::tab_strip_proposal_port::TabStripProposalOrigin as Origin;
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

#[cfg(test)]
mod tests {
    use super::super::tab_strip_proposal_port::TabStripProposalOperation;
    use super::TabStripRouteTable;
    use crate::egui::text_command_surface::TabStripControlPresentation;
    use crate::egui::text_command_surface::{
        TabStripContextMenuPresentation, TabStripCorrelation, TabStripGroupCapabilities,
        TabStripGroupDescriptor, TabStripGroupPopupPresentation, TabStripGroupTarget,
        TabStripMenuEntry, TabStripMenuOperation, TabStripProjection, TabStripSurfaceCapabilities,
        TabStripTabCapabilities, TabStripTabDescriptor, TabStripTabTarget, TabStripText,
    };
    use crate::render_model::UiRect;

    #[test]
    fn routes_visible_controls_without_requiring_renderer_descriptor_access() {
        let projection =
            TabStripProjection::new(9, TabStripCorrelation::from_opaque_bytes(b"correlation"))
                .capabilities(
                    TabStripSurfaceCapabilities::new()
                        .previous_available(true)
                        .next_available(true),
                )
                .tab(
                    TabStripTabDescriptor::new(
                        TabStripTabTarget::from_opaque_bytes(b"tab"),
                        TabStripText::new("label"),
                    )
                    .capabilities(TabStripTabCapabilities::new().selectable(true)),
                )
                .group(
                    TabStripGroupDescriptor::new(
                        TabStripGroupTarget::from_opaque_bytes(b"group"),
                        TabStripText::new("group"),
                    )
                    .capabilities(TabStripGroupCapabilities::new().collapsible(true)),
                );
        let routes = TabStripRouteTable::from_projection(&projection);

        assert!(matches!(
            routes.proposal_for("root-tab-0-label"),
            Some((_, TabStripProposalOperation::SelectTab(_)))
        ));
        assert!(matches!(
            routes.proposal_for("root-group-0-header"),
            Some((
                _,
                TabStripProposalOperation::SetGroupCollapsed {
                    collapsed: true,
                    ..
                }
            ))
        ));
        assert!(routes.proposal_for("tab-strip-next").is_none());
        assert!(routes.proposal_for("missing").is_none());
    }

    #[test]
    fn routes_nested_group_controls_and_tabs_recursively() {
        let nested = TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(b"nested-group"),
            TabStripText::new("nested"),
        )
        .capabilities(TabStripGroupCapabilities::new().collapsible(true))
        .tab(
            TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(b"nested-tab"),
                TabStripText::new("nested tab"),
            )
            .capabilities(TabStripTabCapabilities::new().selectable(true)),
        );
        let projection =
            TabStripProjection::new(10, TabStripCorrelation::from_opaque_bytes(b"correlation"))
                .group(
                    TabStripGroupDescriptor::new(
                        TabStripGroupTarget::from_opaque_bytes(b"parent-group"),
                        TabStripText::new("parent"),
                    )
                    .group(nested),
                );
        let routes = TabStripRouteTable::from_projection(&projection);

        assert!(matches!(
            routes.proposal_for("root-group-0-group-0-header"),
            Some((
                _,
                TabStripProposalOperation::SetGroupCollapsed {
                    collapsed: true,
                    ..
                }
            ))
        ));
        assert!(matches!(
            routes.proposal_for("root-group-0-group-0-tab-0-label"),
            Some((_, TabStripProposalOperation::SelectTab(_)))
        ));
    }

    #[test]
    fn routes_include_overflow_and_navigation_controls_when_navigation_is_present() {
        let projection =
            TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"correlation"))
                .capabilities(
                    TabStripSurfaceCapabilities::new()
                        .previous_available(true)
                        .next_available(true)
                        .overflow_available(true),
                )
                .navigation(
                    crate::egui::text_command_surface::TabStripNavigationPresentation::new(
                        crate::egui::text_command_surface::TabStripControlPresentation::new(
                            TabStripText::new("prev"),
                            TabStripText::new("prev a11y"),
                        ),
                        crate::egui::text_command_surface::TabStripControlPresentation::new(
                            TabStripText::new("next"),
                            TabStripText::new("next a11y"),
                        ),
                    )
                    .overflow(
                        crate::egui::text_command_surface::TabStripControlPresentation::new(
                            TabStripText::new("more"),
                            TabStripText::new("more a11y"),
                        ),
                    ),
                )
                .tab(
                    TabStripTabDescriptor::new(
                        TabStripTabTarget::from_opaque_bytes(b"tab"),
                        TabStripText::new("tab"),
                    )
                    .capabilities(TabStripTabCapabilities::new().selectable(true)),
                );
        let routes = TabStripRouteTable::from_projection(&projection);

        assert!(matches!(
            routes.proposal_for("tab-strip-previous"),
            Some((_, TabStripProposalOperation::SelectPrevious))
        ));
        assert!(matches!(
            routes.proposal_for("tab-strip-next"),
            Some((_, TabStripProposalOperation::SelectNext))
        ));
        assert!(matches!(
            routes.proposal_for("tab-strip-overflow"),
            Some((_, TabStripProposalOperation::OpenOverflow))
        ));
    }

    #[test]
    fn tab_trailing_routes_distinguish_closeable_and_pinned_behavior() {
        let projection =
            TabStripProjection::new(2, TabStripCorrelation::from_opaque_bytes(b"correlation"))
                .tab(
                    TabStripTabDescriptor::new(
                        TabStripTabTarget::from_opaque_bytes(b"closeable-tab"),
                        TabStripText::new("closeable"),
                    )
                    .capabilities(
                        TabStripTabCapabilities::new()
                            .selectable(true)
                            .closeable(true),
                    )
                    .trailing_control(TabStripControlPresentation::new(
                        TabStripText::new("close"),
                        TabStripText::new("close a11y"),
                    )),
                )
                .tab(
                    TabStripTabDescriptor::new(
                        TabStripTabTarget::from_opaque_bytes(b"pinned-tab"),
                        TabStripText::new("pinned"),
                    )
                    .capabilities(TabStripTabCapabilities::new().selectable(true).pinned(true))
                    .trailing_control(TabStripControlPresentation::new(
                        TabStripText::new("pin"),
                        TabStripText::new("pin a11y"),
                    )),
                );
        let routes = TabStripRouteTable::from_projection(&projection);

        assert!(matches!(
            routes.proposal_for("root-tab-0-trailing"),
            Some((_, TabStripProposalOperation::RequestClose(_)))
        ));
        assert!(matches!(
            routes.proposal_for("root-tab-1-trailing"),
            Some((
                _,
                TabStripProposalOperation::SetPinned { pinned: false, .. }
            ))
        ));
    }

    #[test]
    fn rename_proposal_is_only_defined_for_group_popup_rename_paths() {
        let projection =
            TabStripProjection::new(3, TabStripCorrelation::from_opaque_bytes(b"correlation"))
                .group(
                    TabStripGroupDescriptor::new(
                        TabStripGroupTarget::from_opaque_bytes(b"group"),
                        TabStripText::new("group"),
                    )
                    .popup(
                        TabStripGroupPopupPresentation::new()
                            .rename_placeholder(TabStripText::new("rename"))
                            .entry(TabStripMenuEntry::action(
                                TabStripText::new("Ungroup"),
                                TabStripText::new("Ungroup"),
                                TabStripMenuOperation::Ungroup,
                            )),
                    )
                    .capabilities(
                        TabStripGroupCapabilities::new()
                            .collapsible(true)
                            .renamable(true)
                            .ungroupable(true),
                    ),
                )
                .tab(
                    TabStripTabDescriptor::new(
                        TabStripTabTarget::from_opaque_bytes(b"tab"),
                        TabStripText::new("tab"),
                    )
                    .capabilities(TabStripTabCapabilities::new().selectable(true)),
                );
        let routes = TabStripRouteTable::from_projection(&projection);

        assert!(matches!(
            routes.rename_proposal_for(
                "root-group-0-popup-rename",
                TabStripText::new("renamed-group"),
            ),
            Some((_, TabStripProposalOperation::RenameGroup { .. }))
        ));
        assert!(
            routes
                .rename_proposal_for("root-tab-0-label", TabStripText::new("ignored"))
                .is_none()
        );
        assert!(matches!(
            routes.proposal_for("root-group-0-popup-0"),
            Some((_, TabStripProposalOperation::Ungroup(_)))
        ));
    }

    #[test]
    fn nested_menu_entries_are_inserted_recursively_for_set_pinned_and_group_popups() {
        let projection =
            TabStripProjection::new(4, TabStripCorrelation::from_opaque_bytes(b"correlation"))
                .tab(
                    TabStripTabDescriptor::new(
                        TabStripTabTarget::from_opaque_bytes(b"tab"),
                        TabStripText::new("tab"),
                    )
                    .capabilities(TabStripTabCapabilities::new().selectable(true))
                    .context_menu(
                        TabStripContextMenuPresentation::new().entry(
                            TabStripMenuEntry::submenu(
                                TabStripText::new("pin-state"),
                                TabStripText::new("pin-state"),
                            )
                            .child(TabStripMenuEntry::action(
                                TabStripText::new("Pin state"),
                                TabStripText::new("Pin state"),
                                TabStripMenuOperation::SetPinned(false),
                            )),
                        ),
                    ),
                )
                .group(
                    TabStripGroupDescriptor::new(
                        TabStripGroupTarget::from_opaque_bytes(b"group"),
                        TabStripText::new("group"),
                    )
                    .popup(nested_group_popup_fixture())
                    .capabilities(
                        TabStripGroupCapabilities::new()
                            .collapsible(true)
                            .ungroupable(true),
                    ),
                );
        let routes = TabStripRouteTable::from_projection(&projection);

        assert!(matches!(
            routes.proposal_for("root-tab-0-menu-0-0"),
            Some((
                _,
                TabStripProposalOperation::SetPinned { pinned: false, .. }
            ))
        ));
        assert!(matches!(
            routes.proposal_for("root-group-0-popup-0-0"),
            Some((_, TabStripProposalOperation::Ungroup(_)))
        ));
        assert!(routes.proposal_for("root-group-0-popup-0-0-0").is_none());
    }

    fn nested_group_popup_fixture() -> TabStripGroupPopupPresentation {
        TabStripGroupPopupPresentation::new().entry(
            TabStripMenuEntry::submenu(TabStripText::new("nested"), TabStripText::new("nested"))
                .child(
                    TabStripMenuEntry::action(
                        TabStripText::new("Ungroup"),
                        TabStripText::new("Ungroup"),
                        TabStripMenuOperation::Ungroup,
                    )
                    .child(TabStripMenuEntry::action(
                        TabStripText::new("Remove"),
                        TabStripText::new("Remove"),
                        TabStripMenuOperation::RemoveFromGroup,
                    )),
                ),
        )
    }

    #[test]
    #[should_panic(expected = "rename proposals require their one-shot name")]
    fn route_proposal_for_rename_is_contractual_panic() {
        let route =
            super::TabStripRoute::RenameGroup(TabStripGroupTarget::from_opaque_bytes(b"group"));
        let _ = route.proposal();
    }

    #[test]
    fn response_id_resolves_only_the_current_frame_structural_route() {
        let projection =
            TabStripProjection::new(9, TabStripCorrelation::from_opaque_bytes(b"correlation")).tab(
                TabStripTabDescriptor::new(
                    TabStripTabTarget::from_opaque_bytes(b"tab"),
                    TabStripText::new("label"),
                )
                .capabilities(TabStripTabCapabilities::new().selectable(true)),
            );
        let mut routes = TabStripRouteTable::from_projection(&projection);
        let response_id = egui::Id::unique("response");
        routes.register_response(
            "root-tab-0-label",
            response_id,
            UiRect::new(0, 0, 20, 20),
            "label",
            false,
        );

        assert!(matches!(
            routes.proposal_for_response(response_id),
            Some((_, TabStripProposalOperation::SelectTab(_)))
        ));
        routes.begin_frame();
        assert!(routes.proposal_for_response(response_id).is_none());
    }

    #[test]
    fn disabled_response_route_cannot_produce_a_proposal() {
        let projection =
            TabStripProjection::new(9, TabStripCorrelation::from_opaque_bytes(b"correlation")).tab(
                TabStripTabDescriptor::new(
                    TabStripTabTarget::from_opaque_bytes(b"tab"),
                    TabStripText::new("label"),
                )
                .capabilities(TabStripTabCapabilities::new().selectable(true)),
            );
        let mut routes = TabStripRouteTable::from_projection(&projection);
        let response_id = egui::Id::unique("disabled-response");
        routes.register_response(
            "root-tab-0-label",
            response_id,
            UiRect::new(0, 0, 20, 20),
            "label",
            true,
        );

        assert!(routes.proposal_for_response(response_id).is_none());
    }
}
