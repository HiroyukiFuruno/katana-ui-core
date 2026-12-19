use super::*;

#[test]
fn document_root_render_record_accessors_and_forwarders() {
    let mut root = SanitizedDocumentRootFactory::new()
        .retain(input_base())
        .expect("retain succeeds");

    let context = egui::Context::default();
    let mut frame = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 480.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            frame = Some(root.show(ui).expect("show succeeds"));
        },
    );
    output.textures_delta.clear();

    let frame = frame.expect("frame exists");
    let record = frame.record();
    assert_eq!(record.revision(), 1);
    assert_eq!(record.presentation_revision(), 1);
    assert_eq!(record.state_revision(), 0);
    assert!(!record.rgba_hash().is_empty());
    assert!(!record.paint_plan_hash().is_empty());
    assert!(!record.record_hash().is_empty());
    assert!(!record.accessibility_snapshot_hash().is_empty());

    let dims = record.dimensions();
    assert!(dims.width() > 0);
    assert!(dims.height() > 0);

    let record_debug = format!("{:?}", record);
    assert!(!record_debug.contains("payload"));
    assert!(!record_debug.contains("[1, 2, 3]"));

    let frame_debug = format!("{:?}", frame);
    assert!(!frame_debug.contains("payload"));
    assert!(!frame_debug.contains("[1, 2, 3]"));

    let mut forwarder = CountingForwarder::default();
    let receipt = frame
        .forward_events_once(&mut forwarder)
        .expect("forward once succeeds");
    assert_eq!(forwarder.calls, 1);
    assert_eq!(receipt.event_cardinality(), 0);
    assert_eq!(receipt.state_revision(), record.state_revision());
    assert!(!receipt.correlation_fingerprint().is_empty());
    assert_eq!(
        frame.forward_events_once(&mut forwarder),
        Err(SanitizedDocumentRootEventForwardError::AlreadyConsumed)
    );

    let mut rejecting_root = SanitizedDocumentRootFactory::new()
        .retain(input_base())
        .expect("rejecting root retain succeeds");
    let mut rejecting_frame = None;
    let mut rejecting_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 480.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            rejecting_frame = Some(rejecting_root.show(ui).expect("rejecting show succeeds"));
        },
    );
    rejecting_output.textures_delta.clear();
    let rejecting_frame = rejecting_frame.expect("rejecting frame exists");
    let mut rejecting_forwarder = CountingForwarder {
        calls: 0,
        reject_text: true,
        reject_opaque: false,
    };
    rejecting_frame
        .forward_events_once(&mut rejecting_forwarder)
        .expect("host handles the typed child rejection");
    assert_eq!(rejecting_forwarder.calls, 1);

    let mut opaque_root = SanitizedDocumentRootFactory::new()
        .retain(input_base())
        .expect("opaque root retain succeeds");
    let mut opaque_frame = None;
    let mut opaque_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 480.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            opaque_frame = Some(opaque_root.show(ui).expect("opaque show succeeds"));
        },
    );
    opaque_output.textures_delta.clear();
    let opaque_frame = opaque_frame.expect("opaque frame exists");
    let mut opaque_forwarder = CountingForwarder {
        calls: 0,
        reject_text: false,
        reject_opaque: true,
    };
    opaque_frame
        .forward_events_once(&mut opaque_forwarder)
        .expect("host observes the typed opaque rejection");
    assert_eq!(opaque_forwarder.calls, 1);
}
