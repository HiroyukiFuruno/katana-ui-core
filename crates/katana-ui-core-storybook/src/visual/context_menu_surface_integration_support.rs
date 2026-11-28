use super::super::command_chrome_fixture::{FRAME_HEIGHT, FRAME_WIDTH};
pub(super) use super::context_menu_surface_integration_events::{
    accesskit_context_event, escape_event, pointer_anchor, pointer_event, pointer_from_bounds,
    run_combined_frame, run_text_frame, shift_f10_event,
};
use katana_ui_core::egui::artifact_compositor::{
    ArtifactCanvasBounds, ArtifactCompositeRequest, ArtifactCompositor, ArtifactPaintPlanRef,
};
use katana_ui_core::egui::context_menu::{
    ContextMenuPaintOperationKind, EguiContextMenuFrameRecord, EguiContextMenuOutput,
};
use katana_ui_core::egui::text_surface::EguiTextSurfaceOutput;
use katana_ui_core::render_model::{RGBA_CHANNEL_COUNT, UiRect};
use std::io;

const TEXT_TARGET_X: f32 = 940.0;
const TEXT_TARGET_Y: f32 = 260.0;
const ALPHA_CHANNEL: usize = RGBA_CHANNEL_COUNT - 1;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct ContextMenuEvidence {
    pub(super) pointer_clamped: bool,
    pub(super) composite_hash: String,
    pub(super) plan_hash: String,
    pub(super) frame_hash: String,
    pub(super) colored_star_texture: bool,
    pub(super) accesskit_labels: Vec<String>,
}

pub(super) fn compose_evidence(
    output: &(
        EguiTextSurfaceOutput,
        EguiContextMenuOutput,
        egui::FullOutput,
    ),
    record: &EguiContextMenuFrameRecord,
) -> Result<ContextMenuEvidence, Box<dyn std::error::Error>> {
    let menu = output
        .1
        .artifact
        .as_ref()
        .ok_or(io::Error::other("ContextMenu artifact was absent"))?;
    let plans = [
        ArtifactPaintPlanRef::TextSurface(&output.0.artifact.paint_plan),
        ArtifactPaintPlanRef::ContextMenu(&menu.paint_plan),
    ];
    let composite = ArtifactCompositor::compose(ArtifactCompositeRequest {
        canvas: ArtifactCanvasBounds::new(UiRect::new(
            0,
            0,
            FRAME_WIDTH as u32,
            FRAME_HEIGHT as u32,
        )),
        plans: &plans,
    })?;
    Ok(ContextMenuEvidence {
        pointer_clamped: record.bounds.x < TEXT_TARGET_X as i32
            && record.bounds.y < TEXT_TARGET_Y as i32,
        composite_hash: composite.pixel_hash,
        plan_hash: menu.paint_plan_hash.clone(),
        frame_hash: menu.frame_record_hash.clone(),
        colored_star_texture: menu.paint_plan.operations.iter().any(|operation| {
            let ContextMenuPaintOperationKind::Texture { texture, .. } = &operation.kind else {
                return false;
            };
            texture.identity.contains("⭐️")
                && texture
                    .rgba_pixels
                    .as_chunks::<RGBA_CHANNEL_COUNT>()
                    .0
                    .iter()
                    .any(|pixel| {
                        pixel[ALPHA_CHANNEL] > 0 && (pixel[0] != pixel[1] || pixel[1] != pixel[2])
                    })
        }),
        accesskit_labels: accesskit_labels(&output.2),
    })
}

pub(super) fn item_bounds(
    record: &EguiContextMenuFrameRecord,
    id: &str,
) -> Result<UiRect, io::Error> {
    record
        .items
        .iter()
        .find(|item| item.id == id)
        .map(|item| item.bounds)
        .ok_or_else(|| io::Error::other(format!("actual menu item `{id}` was absent")))
}

pub(super) fn text_root_id(
    output: &egui::FullOutput,
) -> Result<egui::accesskit::NodeId, io::Error> {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .into_iter()
        .flat_map(|update| update.nodes.iter())
        .find_map(|(id, node)| {
            (node.role() == egui::accesskit::Role::MultilineTextInput).then_some(*id)
        })
        .ok_or(io::Error::other("TextSurface AccessKit root was absent"))
}

pub(super) fn accesskit_labels(output: &egui::FullOutput) -> Vec<String> {
    let mut labels = output
        .platform_output
        .accesskit_update
        .as_ref()
        .into_iter()
        .flat_map(|update| update.nodes.iter())
        .filter_map(|(_, node)| node.label().map(ToOwned::to_owned))
        .collect::<Vec<_>>();
    labels.sort();
    labels.dedup();
    labels
}

#[cfg(test)]
mod tests {
    use super::*;
    use katana_ui_core::render_model::UiRect;

    #[test]
    fn item_bounds_rejects_unknown_item_id() {
        let record = katana_ui_core::egui::context_menu::EguiContextMenuFrameRecord {
            bounds: UiRect::new(0, 0, 64, 64),
            viewport_bounds: UiRect::new(0, 0, 64, 64),
            highlighted_path: Vec::new(),
            focused: false,
            items: Vec::new(),
        };

        let error = item_bounds(&record, "missing");
        assert_eq!(
            Some(io::ErrorKind::Other),
            error.as_ref().err().map(io::Error::kind)
        );
        assert!(error.is_err_and(|error| {
            error
                .to_string()
                .contains("actual menu item `missing` was absent")
        }));
    }

    #[test]
    fn item_bounds_returns_matching_bounds() -> Result<(), io::Error> {
        let record = katana_ui_core::egui::context_menu::EguiContextMenuFrameRecord {
            bounds: UiRect::new(0, 0, 64, 64),
            viewport_bounds: UiRect::new(0, 0, 64, 64),
            highlighted_path: Vec::new(),
            focused: false,
            items: vec![
                katana_ui_core::egui::context_menu::EguiContextMenuItemFrame {
                    id: "target".to_string(),
                    bounds: UiRect::new(4, 8, 16, 12),
                    disabled: false,
                    checked: false,
                },
            ],
        };
        let bounds = item_bounds(&record, "target")?;
        assert_eq!(UiRect::new(4, 8, 16, 12), bounds);
        Ok(())
    }

    #[test]
    fn accesskit_labels_returns_sorted_unique_labels() {
        let mut first = egui::accesskit::Node::new(egui::accesskit::Role::Button);
        first.set_label("一重");
        let mut second = egui::accesskit::Node::new(egui::accesskit::Role::Button);
        second.set_label("二重");
        let update = egui::accesskit::TreeUpdate {
            nodes: vec![
                (egui::accesskit::NodeId(2), second),
                (egui::accesskit::NodeId(1), first),
            ],
            tree: None,
            tree_id: egui::accesskit::TreeId::ROOT,
            focus: egui::accesskit::NodeId(1),
        };
        let mut output = egui::FullOutput::default();
        output.platform_output.accesskit_update = Some(update);

        let labels = accesskit_labels(&output);
        assert_eq!(vec!["一重".to_string(), "二重".to_string()], labels);
    }

    #[test]
    fn accesskit_labels_is_empty_when_update_is_absent() {
        let output = egui::FullOutput::default();
        assert!(accesskit_labels(&output).is_empty());
    }

    #[test]
    fn text_root_id_selects_multiline_text_input_node() -> Result<(), io::Error> {
        let update = egui::accesskit::TreeUpdate {
            nodes: vec![
                (
                    egui::accesskit::NodeId(1),
                    egui::accesskit::Node::new(egui::accesskit::Role::Button),
                ),
                (
                    egui::accesskit::NodeId(2),
                    egui::accesskit::Node::new(egui::accesskit::Role::MultilineTextInput),
                ),
            ],
            tree: None,
            tree_id: egui::accesskit::TreeId::ROOT,
            focus: egui::accesskit::NodeId(1),
        };

        let mut output = egui::FullOutput::default();
        output.platform_output.accesskit_update = Some(update);
        assert_eq!(egui::accesskit::NodeId(2), text_root_id(&output)?);
        Ok(())
    }
}
