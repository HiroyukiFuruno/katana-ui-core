#![cfg(feature = "egui")]
#![cfg(feature = "storybook-artifacts")]

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceRootFactory,
    FullTextCommandSurfaceMotionPlan, FullTextCommandSurfaceScenarioFactory,
    FullTextCommandSurfaceScenarioId,
};

use katana_ui_core::egui::{
    MotionArtifactWriter, OpaqueMotionReceiptSequence, OpaqueRootArtifactReceiptWriter,
};

use sha2::{Digest, Sha256};

fn initial_motion_input() -> egui::RawInput {
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280.0, 720.0),
        )),
        ..egui::RawInput::default()
    };
    input.viewports.insert(
        egui::ViewportId::ROOT,
        egui::ViewportInfo {
            native_pixels_per_point: Some(1.0),
            ..egui::ViewportInfo::default()
        },
    );
    input
}

fn retain_root(scenario_id: FullTextCommandSurfaceScenarioId) -> EguiTextCommandSurfaceHostRoot {
    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue(scenario_id)
        .expect("every KUC-issued motion scenario must retain");
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            scenario
                .into_lease()
                .expect("a newly issued scenario owns one lease"),
        )
        .expect("KUC-issued scenario lease must retain a root")
}

fn sha256(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn accesskit_input_hash(node: &egui::accesskit::Node) -> Option<String> {
    #[derive(serde::Serialize)]
    struct Bounds {
        x0_bits: u64,
        y0_bits: u64,
        x1_bits: u64,
        y1_bits: u64,
    }
    #[derive(serde::Serialize)]
    struct Snapshot<'a> {
        role: &'static str,
        value: &'a str,
        scalar_sequence: Vec<u32>,
        bounds: Bounds,
    }
    let role = match node.role() {
        egui::accesskit::Role::TextInput => "text-input",
        egui::accesskit::Role::MultilineTextInput => "multiline-text-input",
        _ => return None,
    };
    let value = node.value()?;
    let bounds = node.bounds()?;
    if !value.contains("入力")
        || ![bounds.x0, bounds.y0, bounds.x1, bounds.y1]
            .into_iter()
            .all(f64::is_finite)
        || bounds.x1 <= bounds.x0
        || bounds.y1 <= bounds.y0
    {
        return None;
    }
    let material = Snapshot {
        role,
        value,
        scalar_sequence: value.chars().map(u32::from).collect(),
        bounds: Bounds {
            x0_bits: bounds.x0.to_bits(),
            y0_bits: bounds.y0.to_bits(),
            x1_bits: bounds.x1.to_bits(),
            y1_bits: bounds.y1.to_bits(),
        },
    };
    let canonical =
        serde_json::to_value(&material).expect("actual AccessKit projection must serialize");
    Some(sha256(canonical.to_string().as_bytes()))
}

#[test]
fn variable_viewport_consumer_rejects_an_empty_receipt_sequence() {
    let output_directory = tempfile::tempdir().expect("artifact directory must create");
    assert!(matches!(
        MotionArtifactWriter::new().write_opaque_variable_viewport(
            &OpaqueMotionReceiptSequence::new(),
            output_directory.path(),
        ),
        Err(
            katana_ui_core::egui::VariableViewportMotionArtifactError::Motion(
                katana_ui_core::egui::MotionArtifactError::EmptySequence
            )
        )
    ));
}

#[path = "egui_variable_viewport_full_motion_contract/full_motion_plan_exports.rs"]
mod full_motion_plan_exports;
