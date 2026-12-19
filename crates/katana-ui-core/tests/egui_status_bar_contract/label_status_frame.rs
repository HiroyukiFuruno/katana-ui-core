use super::*;

#[test]
fn long_status_label_uploads_only_backend_sized_tiles() {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-texture-limit").expect("adapter");
    let mut status = StatusBar::new("長い状態")
        .mode(StatusBarMode::MultiSegment)
        .segment(StatusBarSegment::new("long", "長い状態 ".repeat(40)));
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            max_texture_side: Some(1024),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 80.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            result = Some(adapter.show(ui, &mut status));
        },
    );
    let status_result = result.expect("status output");
    let uploaded = output
        .textures_delta
        .set
        .values()
        .flat_map(|deltas| deltas.iter().map(|delta| delta.image.resolution()))
        .collect::<Vec<_>>();
    output.textures_delta.clear();
    assert!(status_result.is_ok());
    assert!(!uploaded.is_empty(), "status bar emitted no textures");
    assert!(
        uploaded
            .iter()
            .all(|size| size.iter().all(|side| *side <= 1024)),
        "status-bar texture upload exceeded backend limit"
    );
}

pub(super) fn frame(
    context: &egui::Context,
    adapter: &mut EguiStatusBarAdapter,
    status: &mut StatusBar,
    events: Vec<egui::Event>,
) -> Result<(egui::FullOutput, Vec<StatusBarEvent>), String> {
    let mut receipt = None;
    let mut output = context.run_ui(
        egui::RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 80.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                receipt = Some(adapter.show(ui, status));
            });
        },
    );
    output.textures_delta.clear();
    let receipt = receipt
        .ok_or_else(|| "status-bar receipt was not produced".to_owned())?
        .map_err(|error| error.to_string())?;
    Ok((output, receipt.events().to_vec()))
}

pub(super) fn frame_with_texture_limit(
    context: &egui::Context,
    adapter: &mut EguiStatusBarAdapter,
    status: &mut StatusBar,
    max_texture_side: usize,
) -> Result<egui::FullOutput, String> {
    let mut receipt = None;
    let output = context.run_ui(
        egui::RawInput {
            max_texture_side: Some(max_texture_side),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 80.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                receipt = Some(adapter.show(ui, status));
            });
        },
    );
    let receipt = match receipt {
        Some(receipt) => receipt,
        None => {
            let mut output = output;
            output.textures_delta.clear();
            return Err("status-bar receipt was not produced".to_owned());
        }
    };
    match receipt {
        Ok(_) => Ok(output),
        Err(error) => {
            let mut output = output;
            output.textures_delta.clear();
            Err(error.to_string())
        }
    }
}

pub(super) fn rects_overlap(a: UiRect, b: UiRect) -> bool {
    let a_left = a.x;
    let a_right = a.x + a.width as i32;
    let a_top = a.y;
    let a_bottom = a.y + a.height as i32;
    let b_left = b.x;
    let b_right = b.x + b.width as i32;
    let b_top = b.y;
    let b_bottom = b.y + b.height as i32;
    a_left < b_right && b_left < a_right && a_top < b_bottom && b_top < a_bottom
}

#[test]
fn noninteractive_status_segments_publish_label_bounds_without_click() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter =
        EguiStatusBarAdapter::new("status-passive-accesskit").map_err(|error| error.to_string())?;
    let mut status = StatusBar::new("status")
        .mode(StatusBarMode::MultiSegment)
        .segment(StatusBarSegment::new("ready", "Ready").accessibility_label("Status: Ready"))
        .segment(
            StatusBarSegment::new("dirty", "Unsaved changes")
                .accessibility_label("Status: Unsaved changes"),
        );
    let (output, events) = frame(&context, &mut adapter, &mut status, Vec::new())?;
    assert!(events.is_empty());
    let update = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or_else(|| "passive status AccessKit update missing".to_owned())?;
    for label in ["Status: Ready", "Status: Unsaved changes"] {
        let node = update
            .nodes
            .iter()
            .map(|(_, node)| node)
            .find(|node| node.label() == Some(label))
            .ok_or_else(|| format!("missing passive status node: {label}"))?;
        assert_eq!(node.role(), egui::accesskit::Role::Label);
        assert!(
            node.bounds()
                .is_some_and(|bounds| bounds.x1 > bounds.x0 && bounds.y1 > bounds.y0)
        );
        assert!(!node.supports_action(egui::accesskit::Action::Click));
    }
    Ok(())
}
