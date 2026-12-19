use super::{checked_u32, valid_hash};

use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfaceRootEventForwardingReceipt, EguiTextCommandSurfaceRootEventTransport,
    EguiTextCommandSurfaceRootFactory, KucLiveUnicodeObservation, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder,
};

use crate::egui::text_command_surface::{
    EguiTextCommandSurfacePresentation, TextCommandSurfaceStyle,
};

use crate::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};

use crate::molecule::selection::ContextMenuEvent;

use crate::render_model::{UiStateId, UiTextSpan};

use crate::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

const OBSERVATION_VIEWPORT_WIDTH: u32 = 1280;

const OBSERVATION_VIEWPORT_HEIGHT: u32 = 720;

#[derive(Default)]
struct Forwarder;

fn assert_corrupted_private_metadata_is_rejected(
    primary: KucLiveUnicodeObservation,
    control: &KucLiveUnicodeObservation,
    receipt: &EguiTextCommandSurfaceRootEventForwardingReceipt,
) {
    let mut missing_font = primary.clone();
    missing_font.font_identity.0 = None;

    let mut invalid_font = primary.clone();
    invalid_font.font_identity.0 = Some("invalid".into());

    let mut missing_accesskit = primary.clone();
    missing_accesskit.accesskit = None;

    let mut missing_node = primary.clone();
    missing_node.accesskit_node_id = None;

    let mut oversized_hit_range = primary.clone();
    oversized_hit_range.hit_test.byte_start = usize::MAX;
    for (name, corrupted) in [
        ("missing font", missing_font),
        ("invalid font", invalid_font),
        ("missing AccessKit", missing_accesskit),
        ("missing node", missing_node),
    ] {
        assert!(
            corrupted
                .native_observations(control, receipt, (0, "日本語".len()))
                .is_err(),
            "must reject {name}"
        );
    }
    assert!(matches!(
        oversized_hit_range.native_observations(control, receipt, (0, "日本語".len())),
        Err(crate::egui::text_command_surface::KucUnicodeColorGlyphEvidenceError::RootTrace(message))
            if message == "UTF-8 observation range exceeds the native format"
    ));
}

#[test]
fn native_observations_reject_corrupted_private_metadata() {
    let (primary, control, receipt) = valid_native_observations();
    assert_corrupted_private_metadata_is_rejected(primary, &control, &receipt);

    let (primary, mut control, receipt) = valid_native_observations();
    control.hit_test.byte_end = usize::MAX;
    assert!(matches!(
        primary.native_observations(&control, &receipt, (0, "日本語".len())),
        Err(crate::egui::text_command_surface::KucUnicodeColorGlyphEvidenceError::RootTrace(
            message
        )) if message == "UTF-8 observation range exceeds the native format"
    ));

    let (primary, control, _) = valid_native_observations();
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut other_root = root_with_identity(b"native-unit-other");
    let other_frame = frame(&context, &mut other_root);
    let mismatched_receipt = other_frame
        .forward_events_once(&mut Forwarder)
        .expect("other root forwarding");
    assert!(matches!(
        primary.native_observations(&control, &mismatched_receipt, (0, "日本語".len())),
        Err(crate::egui::text_command_surface::KucUnicodeColorGlyphEvidenceError::RootTrace(
            message
        )) if message == "Unicode forwarding receipt binding mismatch"
    ));
}

#[path = "native_tests/forwarder_root_native.rs"]
mod forwarder_root_native;
use forwarder_root_native::{frame, root_with_identity, valid_native_observations};

#[test]
fn native_observations_require_an_aligned_range_and_distinct_control() {
    let (primary, control, receipt) = valid_native_observations();
    assert!(
        primary
            .native_observations(&control, &receipt, (1, 2))
            .is_err()
    );
    assert!(matches!(
        primary.native_observations(&primary, &receipt, (0, "日本語".len())),
        Err(crate::egui::text_command_surface::KucUnicodeColorGlyphEvidenceError::RootTrace(
            message
        )) if message.contains("distinct exact scalar ranges")
    ));
}
