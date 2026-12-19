use super::*;

pub(crate) fn expected_artifact_order(
    output: &EguiTextCommandSurfaceOutput,
) -> Vec<EguiTextCommandSurfaceChild> {
    output.artifact_order().to_vec()
}

pub(crate) fn assert_artifact_output_contract(
    output: &EguiTextCommandSurfaceOutput,
) -> Result<(), Box<dyn std::error::Error>> {
    let expected = expected_artifact_order(output);
    let plans = output.artifact_paint_plans()?;
    assert_eq!(output.artifact_order(), expected);
    assert_eq!(output.artifact_order().len(), plans.len());
    if output
        .artifact_order()
        .contains(&EguiTextCommandSurfaceChild::ContextMenu)
    {
        assert_eq!(
            output.artifact_order().last(),
            Some(&EguiTextCommandSurfaceChild::ContextMenu)
        );
    }

    for (position, (child, plan)) in output.artifact_order().iter().zip(plans.iter()).enumerate() {
        match (child, plan) {
            (EguiTextCommandSurfaceChild::Text, ArtifactPaintPlanRef::TextSurface(_)) => {}
            (EguiTextCommandSurfaceChild::Preview, ArtifactPaintPlanRef::TextSurface(_)) => {}
            (EguiTextCommandSurfaceChild::TabStrip, ArtifactPaintPlanRef::TabStrip(_))
            | (EguiTextCommandSurfaceChild::TabStripOverlay, ArtifactPaintPlanRef::TabStrip(_)) => {
            }
            (
                EguiTextCommandSurfaceChild::SourceAddress,
                ArtifactPaintPlanRef::SourceAddress(_),
            ) => {}
            (EguiTextCommandSurfaceChild::Toolbar, ArtifactPaintPlanRef::CommandChrome(_)) => {}
            (EguiTextCommandSurfaceChild::Search, ArtifactPaintPlanRef::CommandChrome(_)) => {}
            (EguiTextCommandSurfaceChild::Floating, ArtifactPaintPlanRef::CommandChrome(_)) => {}
            (EguiTextCommandSurfaceChild::ContextMenu, ArtifactPaintPlanRef::ContextMenu(_)) => {}
            (EguiTextCommandSurfaceChild::StatusBar, ArtifactPaintPlanRef::StatusBar(_)) => {}
            (
                EguiTextCommandSurfaceChild::DiagnosticsList,
                ArtifactPaintPlanRef::DiagnosticsList(_),
            ) => {}
            (other_child, other_plan) => {
                panic!(
                    "artifact plan at position {position} is {other_plan:?} but child is {other_child:?}"
                );
            }
        }
    }
    if output
        .context_menu
        .as_ref()
        .is_some_and(|context_menu| context_menu.artifact.is_some())
    {
        assert!(matches!(
            plans.last(),
            Some(ArtifactPaintPlanRef::ContextMenu(_))
        ));
    }
    Ok(())
}

pub(crate) fn assert_inside(child: UiRect, root: UiRect) {
    assert!(
        child.x >= root.x
            && child.y >= root.y
            && child.x.saturating_add_unsigned(child.width)
                <= root.x.saturating_add_unsigned(root.width)
            && child.y.saturating_add_unsigned(child.height)
                <= root.y.saturating_add_unsigned(root.height)
    );
}

pub(crate) fn assert_floating_within_root(output: &EguiTextCommandSurfaceOutput, root: UiRect) {
    let floating = output
        .floating
        .as_ref()
        .expect("floating output")
        .record
        .as_ref()
        .expect("floating toolbar expected");
    assert_inside(floating.panel_bounds, root);
    assert_inside(floating.toolbar.bounds, root);
}

pub(crate) fn assert_accesskit(
    full: &egui::FullOutput,
    root: UiRect,
    required_labels: &[&str],
    forbidden_labels: &[&str],
) {
    let update = full
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AccessKit update");
    let labels = accesskit_labels(&update.nodes);
    for expected in required_labels {
        let mut found = false;
        for (_, node) in &update.nodes {
            let Some(label) = node.label() else {
                continue;
            };
            if label.contains(expected) && node.bounds().is_some() {
                found = true;
                break;
            }
        }
        assert!(
            found,
            "missing AccessKit node label containing {expected} with bounds"
        );
    }
    for forbidden in forbidden_labels {
        assert!(
            labels.iter().all(|label| !label.contains(forbidden)),
            "unexpected AccessKit label containing {forbidden}"
        );
    }
    for (_, node) in &update.nodes {
        let bounds = node.bounds();
        if let Some(bounds) = bounds {
            assert!(
                bounds.x0 >= f64::from(root.x)
                    && bounds.y0 >= f64::from(root.y)
                    && bounds.x1 <= f64::from(root.x.saturating_add_unsigned(root.width))
                    && bounds.y1 <= f64::from(root.y.saturating_add_unsigned(root.height))
            );
        }
    }
    assert_labels_include_star(full);
}

pub(super) fn accesskit_labels(
    nodes: &[(egui::accesskit::NodeId, egui::accesskit::Node)],
) -> Vec<String> {
    nodes
        .iter()
        .filter_map(|(_, node)| node.label().map(ToString::to_string))
        .collect()
}

pub(super) fn assert_labels_include_star(full: &egui::FullOutput) {
    let update = full
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AccessKit update");
    assert!(
        update
            .nodes
            .iter()
            .any(|(_, node)| node.label().is_some_and(|label| label.contains(STAR_LABEL))),
        "expected an AccessKit label with star marker"
    );
}
