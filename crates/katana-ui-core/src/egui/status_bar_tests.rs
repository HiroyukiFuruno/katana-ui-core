use super::EguiStatusBarAdapter;
use crate::molecule::{
    ProgressMeterShape, ProgressMeterSpec, StatusBar, StatusBarAction, StatusBarEvent,
    StatusBarMode, StatusBarPopoverSpec, StatusBarSegment,
};
use crate::render_model::{RGBA_CHANNEL_COUNT, UiTone};

use crate::egui::status_bar::{
    StatusBarPaintOperation, StatusBarPaintOperationKind, StatusBarPaintTexture,
};

const LINEAR_PROGRESS_PERCENT: u8 = 50;
const RING_PROGRESS_PERCENT: u8 = 75;
const PIE_PROGRESS_PERCENT: u8 = 40;
const PROGRESS_FILL_HEIGHT_PX: u32 = 3;
const PROGRESS_BACKGROUND_RGBA: [u8; RGBA_CHANNEL_COUNT] = [80, 80, 80, 255];
const SUCCESS_PROGRESS_RGBA: [u8; RGBA_CHANNEL_COUNT] = [100, 210, 145, 255];
const WARNING_PROGRESS_RGBA: [u8; RGBA_CHANNEL_COUNT] = [240, 190, 75, 255];

#[test]
fn unit_adapter_renders_single_message_and_closes_an_open_popover_from_escape() {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-bar-unit-render")
        .expect("status bar adapter should retain its platform rasterizer");
    let mut single = StatusBar::new("single")
        .mode(StatusBarMode::SingleMessage)
        .message("ready");
    let mut single_output = None;
    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        single_output = Some(adapter.show(ui, &mut single));
    });
    assert!(
        single_output
            .expect("single-message frame runs")
            .expect("single-message frame renders")
            .events()
            .is_empty()
    );

    let mut with_popover = StatusBar::new("popover")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("details", "Details")
                .popover(StatusBarPopoverSpec::new("Status detail", "Current status")),
        );
    open_details_popover(&mut with_popover);

    let mut escaped_output = None;
    crate::egui::run_ui_discard(&context, escape_input(), |ui| {
        escaped_output = Some(adapter.show(ui, &mut with_popover))
    });
    let escaped = escaped_output
        .expect("escape frame runs")
        .expect("escape frame renders");
    assert!(
        escaped
            .events()
            .contains(&StatusBarEvent::SegmentPopoverClosed {
                id: "details".to_owned(),
            })
    );
    assert!(with_popover.state().open_popover().is_none());
}

fn open_details_popover(status: &mut StatusBar) {
    let opened = status.apply_action(&StatusBarAction::PressSegment {
        id: "details".to_owned(),
    });
    assert!(opened.contains(&StatusBarEvent::SegmentPopoverOpened {
        id: "details".to_owned()
    }));
}

fn escape_input() -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        ..egui::RawInput::default()
    }
}

#[test]
fn unit_adapter_only_activates_interactive_segment_when_it_has_focus() {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-bar-unit-focus-gating")
        .expect("status bar adapter should retain its platform rasterizer");
    let mut status = StatusBar::new("segments")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("segment-a", "Interactive A")
                .interactive(true)
                .tooltip("A"),
        )
        .segment(
            StatusBarSegment::new("segment-b", "Interactive B")
                .interactive(true)
                .tooltip("B"),
        );
    let enter_and_space = activation_keys();
    context.memory_mut(|memory| memory.request_focus(egui::Id::unique("editor-control")));

    for event in &enter_and_space {
        assert!(
            status_events_for_key(&context, &mut adapter, &mut status, event.clone()).is_empty(),
            "global keypress should not activate any segment without focus"
        );
    }

    context.memory_mut(|memory| {
        memory.request_focus(adapter.id.with("segment-a".to_owned()));
    });

    for event in &enter_and_space {
        assert_eq!(
            status_events_for_key(&context, &mut adapter, &mut status, event.clone()),
            &[StatusBarEvent::SegmentPressed {
                id: "segment-a".to_owned()
            }]
        );
    }
}

fn activation_keys() -> [egui::Event; 2] {
    [egui::Key::Enter, egui::Key::Space].map(|key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    })
}

fn status_events_for_key(
    context: &egui::Context,
    adapter: &mut EguiStatusBarAdapter,
    status: &mut StatusBar,
    event: egui::Event,
) -> Vec<StatusBarEvent> {
    let mut output = None;
    crate::egui::run_ui_discard(
        context,
        egui::RawInput {
            events: vec![event],
            ..egui::RawInput::default()
        },
        |ui| output = Some(adapter.show(ui, status).expect("status bar renders")),
    );
    output.expect("status-bar frame runs").events().to_vec()
}

#[test]
fn unit_adapter_records_all_progress_shape_paint_contracts() {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-bar-progress-shapes")
        .expect("status bar adapter should retain its platform rasterizer");
    let mut status = progress_shape_status();

    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        adapter.show(ui, &mut status).expect("status bar renders");
    });

    let operations = &adapter
        .artifact_paint_plan()
        .expect("status bar produces a paint plan")
        .operations;
    assert_progress_texture_contract(operations);
    assert_linear_progress_operations(operations);
}

fn progress_shape_status() -> StatusBar {
    StatusBar::new("progress-shapes")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("linear", "Linear").progress(
                ProgressMeterSpec::new(ProgressMeterShape::Linear, LINEAR_PROGRESS_PERCENT)
                    .tone(UiTone::Accent),
            ),
        )
        .segment(
            StatusBarSegment::new("ring", "Ring").progress(
                ProgressMeterSpec::new(ProgressMeterShape::Ring, RING_PROGRESS_PERCENT)
                    .tone(UiTone::Success),
            ),
        )
        .segment(
            StatusBarSegment::new("ring-warning", "Ring warning").progress(
                ProgressMeterSpec::new(ProgressMeterShape::Ring, RING_PROGRESS_PERCENT)
                    .tone(UiTone::Warning),
            ),
        )
        .segment(
            StatusBarSegment::new("pie", "Pie").progress(
                ProgressMeterSpec::new(ProgressMeterShape::Pie, PIE_PROGRESS_PERCENT)
                    .tone(UiTone::Warning),
            ),
        )
}

fn assert_progress_texture_contract(operations: &[StatusBarPaintOperation]) {
    let ring = progress_texture(
        operations,
        "progress:ring:75:14x14:80-80-80-255:100-210-145-255",
    );
    let ring_warning = progress_texture(
        operations,
        "progress:ring:75:14x14:80-80-80-255:240-190-75-255",
    );
    let pie = progress_texture(operations, "progress:pie:40");
    assert_eq!(
        ring.identity,
        "status-bar-progress:ring:75:14x14:80-80-80-255:100-210-145-255"
    );
    assert_eq!(
        pie.identity,
        "status-bar-progress:pie:40:14x14:80-80-80-255:240-190-75-255"
    );
    assert_ne!(ring.identity, ring_warning.identity);
    assert_eq!(center_pixel(ring), [0; RGBA_CHANNEL_COUNT]);
    assert_eq!(center_pixel(pie), WARNING_PROGRESS_RGBA);
    for (texture, foreground) in [
        (ring, SUCCESS_PROGRESS_RGBA),
        (ring_warning, WARNING_PROGRESS_RGBA),
        (pie, WARNING_PROGRESS_RGBA),
    ] {
        let (pixel_chunks, remainder) = texture.rgba_pixels.as_chunks::<RGBA_CHANNEL_COUNT>();
        assert!(remainder.is_empty());
        assert!(pixel_chunks.iter().any(|pixel| pixel == &foreground));
        assert!(
            pixel_chunks
                .iter()
                .any(|pixel| pixel == &PROGRESS_BACKGROUND_RGBA)
        );
    }
}

fn progress_texture<'a>(
    operations: &'a [StatusBarPaintOperation],
    identity_fragment: &str,
) -> &'a StatusBarPaintTexture {
    operations
        .iter()
        .find_map(|operation| match &operation.kind {
            StatusBarPaintOperationKind::Texture { texture, .. }
                if texture.identity.contains(identity_fragment) =>
            {
                Some(texture)
            }
            _ => None,
        })
        .expect("shape-specific progress texture is recorded")
}

fn center_pixel(texture: &StatusBarPaintTexture) -> [u8; RGBA_CHANNEL_COUNT] {
    let pixel = (texture.height / 2 * texture.width + texture.width / 2) as usize;
    let start = pixel * RGBA_CHANNEL_COUNT;
    [
        texture.rgba_pixels[start],
        texture.rgba_pixels[start + 1],
        texture.rgba_pixels[start + 2],
        texture.rgba_pixels[start + RGBA_CHANNEL_COUNT - 1],
    ]
}

fn assert_linear_progress_operations(operations: &[StatusBarPaintOperation]) {
    let progress_fills = operations
        .iter()
        .filter(|operation| {
            matches!(
                operation.kind,
                StatusBarPaintOperationKind::Fill { bounds, .. }
                    if bounds.height == PROGRESS_FILL_HEIGHT_PX
                        && bounds.width > PROGRESS_FILL_HEIGHT_PX
            )
        })
        .count();
    assert_eq!(
        progress_fills, 2,
        "linear progress records its background and foreground fills"
    );
}
