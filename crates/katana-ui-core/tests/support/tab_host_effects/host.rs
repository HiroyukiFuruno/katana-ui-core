use super::*;

impl TabStripProposalPort for HostPort {
    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        let operation = proposal.into_operation();
        let mut host = self.0.lock().expect("host state mutex");
        host.operations += 1;
        match operation {
            TabStripProposalOperation::SelectTab(target) => host.selected = Some(target),
            TabStripProposalOperation::RequestClose(target)
            | TabStripProposalOperation::ConfirmClose(target) => {
                host.tab_order.retain(|value| value != &target);
                host.closed.push(target);
            }
            TabStripProposalOperation::SetPinned { tab, pinned } => {
                if pinned {
                    host.pinned.push(tab);
                } else {
                    host.pinned.retain(|value| value != &tab);
                }
            }
            TabStripProposalOperation::MoveTabToGroup { tab, group } => {
                host.moved_tabs.push((tab, group));
                let (tab, group) = host.moved_tabs.last().cloned().unwrap();
                host.group_membership.retain(|(value, _)| value != &tab);
                host.group_membership.push((tab, group));
            }
            TabStripProposalOperation::RemoveFromGroup(tab) => {
                host.removed_tabs.push(tab.clone());
                host.group_membership.retain(|(value, _)| value != &tab);
            }
            TabStripProposalOperation::SetGroupCollapsed { group, collapsed } => {
                host.collapsed_groups.retain(|(value, _)| value != &group);
                host.collapsed_groups.push((group, collapsed));
            }
            TabStripProposalOperation::RenameGroup { group, name } => {
                host.renamed_groups.retain(|(value, _)| value != &group);
                host.renamed_groups.push((group, name.as_str().to_owned()));
            }
            TabStripProposalOperation::RecolorGroup { group, swatch } => {
                host.recolored_groups.retain(|(value, _)| value != &group);
                host.recolored_groups.push((group, swatch));
            }
            TabStripProposalOperation::Ungroup(group) => {
                host.ungrouped.push(group.clone());
                host.group_order.retain(|value| value != &group);
                host.group_membership.retain(|(_, owner)| owner != &group);
            }
            TabStripProposalOperation::CloseGroup(group) => {
                host.closed_groups.push(group.clone());
                host.group_order.retain(|value| value != &group);
                let members = host
                    .group_membership
                    .iter()
                    .filter(|(_, owner)| owner == &group)
                    .map(|(tab, _)| tab.clone())
                    .collect::<Vec<_>>();
                host.closed.extend(members);
                let closed = host.closed.clone();
                host.tab_order
                    .retain(|tab| !closed.iter().any(|value| value == tab));
                host.group_membership.retain(|(_, owner)| owner != &group);
            }
            TabStripProposalOperation::CreateGroup(tab) => host.created_groups.push(tab),
            TabStripProposalOperation::StartDrag(tab) => host.active_drag = Some(tab),
            TabStripProposalOperation::CancelDrag => host.active_drag = None,
            TabStripProposalOperation::FinishDrag {
                committed: true,
                destination: Some(destination),
            } => {
                if let Some(source) = host.active_drag.take() {
                    let source_index = host
                        .tab_order
                        .iter()
                        .position(|tab| tab == &source)
                        .unwrap();
                    let value = host.tab_order.remove(source_index);
                    let index = match destination {
                        katana_ui_core::egui::text_command_surface::TabStripTabPlacement::Before(target) => host.tab_order.iter().position(|tab| tab == &target),
                        katana_ui_core::egui::text_command_surface::TabStripTabPlacement::After(target) => host.tab_order.iter().position(|tab| tab == &target).map(|index| index + 1),
                        katana_ui_core::egui::text_command_surface::TabStripTabPlacement::EndOfStrip => Some(host.tab_order.len()),
                        _ => None,
                    };
                    if let Some(index) = index {
                        let length = host.tab_order.len();
                        host.tab_order.insert(index.min(length), value);
                    }
                }
            }
            TabStripProposalOperation::FinishDrag { .. } => host.active_drag = None,
            TabStripProposalOperation::ReorderGroup {
                source,
                destination,
            } => {
                if let Some(index) = host.group_order.iter().position(|value| value == &source) {
                    let value = host.group_order.remove(index);
                    let destination_index = match destination {
                        katana_ui_core::egui::text_command_surface::TabStripGroupPlacement::Before(target) => host.group_order.iter().position(|item| item == &target),
                        katana_ui_core::egui::text_command_surface::TabStripGroupPlacement::After(target) => host.group_order.iter().position(|item| item == &target).map(|index| index + 1),
                        katana_ui_core::egui::text_command_surface::TabStripGroupPlacement::EndOfStrip => Some(host.group_order.len()),
                    };
                    if let Some(index) = destination_index {
                        let length = host.group_order.len();
                        host.group_order.insert(index.min(length), value);
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }
}

pub fn token(
    revision: u64,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfacePresentationToken {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("host-effects").value("host"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 1280, 720),
    ));
    EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"host-effects",
        EguiTextCommandSurfacePresentation {
            text_state_id: Some(UiStateId::new("host-effects-text")),
            text: TextSurfacePresentation::from_props(surface.props()),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        TextCommandSurfaceStyle::standard().unwrap(),
    )
    .unwrap()
}

pub fn root_with_host(
    projection: TabStripProjection,
    host: Arc<Mutex<HostState>>,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot {
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            EguiTextCommandSurfaceHostProjectionLease::new(token(1), |_context| Ok(None))
                .with_tab_strip(
                    TabStripProjectionLease::new(projection).with_proposal_port(HostPort(host)),
                ),
        )
        .unwrap()
}
