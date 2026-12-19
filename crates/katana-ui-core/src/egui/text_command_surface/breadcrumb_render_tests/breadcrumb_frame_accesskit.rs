use super::*;

impl NavigationActionPort for Port {
    fn activate(
        &mut self,
        _: super::super::super::navigation_projection::NavigationTarget,
    ) -> Result<(), NavigationPortError> {
        Ok(())
    }
}

pub(super) fn breadcrumb_bounds() -> egui::Rect {
    egui::Rect {
        min: egui::Pos2 { x: 0.0, y: 0.0 },
        max: egui::Pos2 {
            x: BREADCRUMB_WIDTH,
            y: BREADCRUMB_HEIGHT_LIMIT,
        },
    }
}

pub(super) fn frame(
    context: &egui::Context,
    lease: &mut BreadcrumbProjectionLease,
    style: &TextCommandSurfaceStyle,
    events: Vec<egui::Event>,
) -> (egui::FullOutput, BreadcrumbOutput) {
    frame_in(context, lease, style, breadcrumb_bounds(), events)
}

pub(super) fn frame_in(
    context: &egui::Context,
    lease: &mut BreadcrumbProjectionLease,
    style: &TextCommandSurfaceStyle,
    bounds: egui::Rect,
    events: Vec<egui::Event>,
) -> (egui::FullOutput, BreadcrumbOutput) {
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(bounds),
            events,
            ..Default::default()
        },
        |ui| result = Some(show(ui, bounds, lease, style)),
    );
    output.textures_delta.clear();
    (
        output,
        result
            .expect("breadcrumb frame exists")
            .expect("breadcrumb render"),
    )
}

pub(super) fn button_node(output: &egui::FullOutput, label: &str) -> egui::accesskit::NodeId {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(node_id, node)| {
                (node.role() == egui::accesskit::Role::Button && node.label() == Some(label))
                    .then_some(*node_id)
            })
        })
        .expect("current breadcrumb button node")
}

pub(super) fn accesskit_click(node: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: node,
        data: None,
    })
}

pub(super) fn activate(
    context: &egui::Context,
    lease: &mut BreadcrumbProjectionLease,
    style: &TextCommandSurfaceStyle,
    node: egui::accesskit::NodeId,
) -> (egui::FullOutput, BreadcrumbOutput) {
    frame(context, lease, style, vec![accesskit_click(node)])
}

#[test]
fn active_parent_accesskit_click_closes_its_open_menu() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut lease = BreadcrumbProjectionLease::new(
        vec![
            NavigationEntry::new("root", "Root", "Root")
                .child(NavigationEntry::new("child", "Child", "Child")),
        ],
        Port,
    );
    let style = TextCommandSurfaceStyle::standard().expect("style");

    let (initial, _) = frame(&context, &mut lease, &style, Vec::new());
    let root = button_node(&initial, "Root");
    let (opened_frame, opened) = activate(&context, &mut lease, &style, root);
    assert!(opened.submissions.is_empty());
    assert_eq!(lease.open_path, vec!["root".to_owned()]);

    let root = button_node(&opened_frame, "Root");
    let (_, closed) = activate(&context, &mut lease, &style, root);
    assert!(closed.submissions.is_empty());
    assert!(lease.open_path.is_empty());
}

#[test]
fn crumb_menu_propagates_empty_leaf_paint_errors_at_each_call_boundary() {
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let direct = erroring_breadcrumb_result(
        NavigationEntry::new("root", "Root", "Root").child(NavigationEntry::new(
            "branch",
            "",
            "Empty branch",
        )),
        vec!["root"],
        &style,
    );
    let nested = erroring_breadcrumb_result(
        NavigationEntry::new("root", "Root", "Root").child(
            NavigationEntry::new("branch", "Branch", "Branch").child(NavigationEntry::new(
                "leaf",
                "",
                "Empty leaf",
            )),
        ),
        vec!["root", "branch"],
        &style,
    );

    assert!(direct.is_err());
    assert!(nested.is_err());
}

pub(super) fn erroring_breadcrumb_result(
    entry: NavigationEntry,
    open_path: Vec<&str>,
    style: &TextCommandSurfaceStyle,
) -> Result<BreadcrumbOutput, String> {
    let context = egui::Context::default();
    let mut lease = BreadcrumbProjectionLease::new(vec![entry], Port);
    lease.open_path = open_path
        .into_iter()
        .map(String::from)
        .collect::<Vec<String>>();
    let mut result = None;
    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        result = Some(show(ui, breadcrumb_bounds(), &mut lease, style));
    });
    result.expect("render result")
}
