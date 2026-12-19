use super::*;

#[test]
fn family_projection_round_trips_and_distinct_families_render() {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token_with_command_families(
        1,
        b"family-target".to_vec(),
        host_context_presentation(),
        TextCommandSurfaceStyle::standard().expect("standard style"),
        EguiTextCommandSurfaceCommandFamilyProjection::new(
            Some(CommandChromeFamilyId::new("primary-family")),
            Some(CommandChromeFamilyId::new("floating-family")),
        ),
    )
    .expect("family token");
    let context = egui::Context::default();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain(token)
        .expect("distinct family root");
    let frame = host_frame(&context, &mut root, Vec::new());
    let record = frame.record();
    assert!(!record.identity().is_empty());
    assert_eq!(record.presentation_revision(), 1);
    assert_eq!(record.state_revision(), 0);
    assert!(record.dimensions().width() > 0);
    assert!(record.dimensions().height() > 0);
    assert!(!record.rgba_hash().is_empty());
    assert!(!record.paint_plan_hash().is_empty());
    assert!(!record.record_hash().is_empty());
    assert!(!record.accessibility_snapshot_hash().is_empty());
    assert!(format!("{frame:?}").contains("EguiTextCommandSurfaceHostRootFrame"));

    let legacy = EguiTextCommandSurfaceHostProjectionEncoder::token(
        2,
        b"family-target".to_vec(),
        host_context_presentation(),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("legacy synchronization token");
    let _ = root
        .synchronize(legacy)
        .expect("legacy synchronization must preserve compatibility");
}

#[cfg(feature = "native-ime-evidence")]
#[test]
fn live_unicode_observer_uses_the_same_root_frame_and_rejects_invalid_ranges() {
    let context = egui::Context::default();
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"unicode-observer-target".to_vec(),
        host_context_presentation(),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("unicode observer token");
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain(token)
        .expect("unicode observer root");
    let frame = host_frame(&context, &mut root, Vec::new());
    let text = "# API / KUC\n\n日本語 ⭐️";
    let start = text.find("日本語").expect("Japanese probe");
    let end = start + "日本語".len();
    let observed = frame
        .observe_unicode((start, end))
        .expect("live observation");
    assert_eq!((start, end), observed.observed_range());
    assert_eq!([0x65e5, 0x672c, 0x8a9e], observed.scalars());
    assert_eq!(frame.record().identity(), observed.root_id());
    assert_eq!(frame.record().record_hash(), observed.root_record_hash());
    assert_eq!(frame.record().rgba_hash(), observed.root_rgba_hash());
    assert_eq!(observed.root_frame_hash(), observed.root_record_hash());
    assert!(observed.frame_id().starts_with(observed.root_id()));
    assert!(!observed.crop().pixels.is_empty());
    assert_eq!(start, observed.hit_test().byte_start);
    assert!(observed.hit_test().byte_end > start);
    assert!(observed.hit_test().byte_end <= end);
    observed
        .validate_binding(
            observed.root_id(),
            observed.frame_id(),
            observed.root_record_hash(),
            observed.root_rgba_hash(),
        )
        .expect("observation binding");
    assert!(
        observed
            .validate_binding(
                "other-root",
                observed.frame_id(),
                observed.root_record_hash(),
                observed.root_rgba_hash()
            )
            .is_err()
    );
    assert!(
        observed
            .validate_binding(
                observed.root_id(),
                observed.frame_id(),
                "tampered",
                observed.root_rgba_hash()
            )
            .is_err()
    );
    let receipt = frame
        .forward_events_once(&mut live_unicode_support::LiveForwarder::default())
        .expect("forwarding receipt");
    assert!(
        observed
            .native_observations(&observed, &receipt, (0, "日本語".len()))
            .is_err()
    );

    let invalid_utf8 = frame.observe_unicode((start + 1, end));
    assert!(invalid_utf8.is_err(), "mid-scalar range must fail closed");
    let invalid_grapheme = frame.observe_unicode((0, start + 1));
    assert!(
        invalid_grapheme.is_err(),
        "partial grapheme range must fail closed"
    );
}

#[test]
fn versioned_same_family_token_fails_closed_at_root_render() {
    let family = CommandChromeFamilyId::new("same-family");
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token_with_command_families(
        1,
        b"duplicate-family-target".to_vec(),
        host_context_presentation(),
        TextCommandSurfaceStyle::standard().expect("standard style"),
        EguiTextCommandSurfaceCommandFamilyProjection::new(Some(family.clone()), Some(family)),
    )
    .expect("duplicate family token");
    let context = egui::Context::default();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain(token)
        .expect("token decode");
    let mut result = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 720.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| result = Some(root.show(ui)),
    );
    full_output.textures_delta.clear();
    assert!(matches!(
        result.expect("root frame"),
        Err(EguiTextCommandSurfaceRootFactoryError::Root(error))
            if error.contains("command family is mounted")
    ));
}
