#![cfg(feature = "egui")]

use std::time::Duration;

use katana_ui_core::atom::TextArea;
use katana_ui_core::egui::text_command_surface::{
    EditorViewportProjectionLease, EguiTextCommandSurfaceHostProjectionEncoder,
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootFactory,
    KucOpaqueHostEffectError, KucRootEventBatchContext, NavigationActionPort, NavigationEntry,
    NavigationPortError, NavigationTarget, PreviewControlsProjectionLease, PreviewOperation,
    TextCommandSurfaceStyle,
};
use katana_ui_core::render_model::{UiImageSurfaceProps, UiTextSpan};
use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

const HOVER_DELAY: Duration = Duration::from_millis(300);
const VIEWPORT: egui::Vec2 = egui::vec2(900.0, 600.0);

struct Port;

impl NavigationActionPort for Port {
    fn activate(&mut self, _: NavigationTarget) -> Result<(), NavigationPortError> {
        Ok(())
    }
}

fn root() -> EguiTextCommandSurfaceHostRoot {
    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("host-root-unit").value("opaque text"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    ));
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: None,
        text: TextSurfacePresentation::from_props(text.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    let operations = vec![
        PreviewOperation::new("run", "Run", "run preview action")
            .action(NavigationTarget::new("preview-action")),
        PreviewOperation::new("hidden", "hidden", "hidden control")
            .enabled(false)
            .action(NavigationTarget::new("never")),
        PreviewOperation::new("outline", "Outline", "show outline")
            .icon("+")
            .outline(vec![
                NavigationEntry::new("parent", "parent", "outline parent").child(
                    NavigationEntry::new("leaf", "leaf", "outline leaf")
                        .target(NavigationTarget::new("opaque-leaf")),
                ),
            ]),
        PreviewOperation::new("empty", "Empty", "show empty outline"),
    ];
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"preview-controls",
        presentation,
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        |_context: KucRootEventBatchContext| Ok::<_, KucOpaqueHostEffectError>(None),
    )
    .with_editor_viewport(
        EditorViewportProjectionLease::new(
            UiImageSurfaceProps::new("preview", 1, 1, vec![255; 4]).expect("image"),
        )
        .with_controls(
            PreviewControlsProjectionLease::new(operations, Port)
                .hover_delay_ms(300)
                .current_target(NavigationTarget::new("opaque-leaf")),
        ),
    );
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .expect("retained root")
}

fn context() -> egui::Context {
    let context = egui::Context::default();
    context.global_style_mut(|style| style.animation_time = 0.0);
    context.options_mut(|options| options.sync_window_theme = false);
    context
}

fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    enabled: bool,
    time: f64,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    context.enable_accesskit();
    let mut record = None;
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
            time: Some(time),
            events,
            ..Default::default()
        },
        |ui| {
            let mut show = |ui: &mut egui::Ui| {
                record = Some(root.show(ui).expect("root frame"));
            };
            if enabled {
                show(ui);
            } else {
                ui.add_enabled_ui(false, show);
            }
        },
    );
    full.textures_delta.clear();
    record.expect("frame");
    full
}

fn bounds(output: &egui::FullOutput, label: &str) -> egui::Rect {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.role() == egui::accesskit::Role::Button && node.label() == Some(label))
                    .then(|| node.bounds())
                    .flatten()
            })
        })
        .map(|bounds| {
            egui::Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .expect("preview control bounds")
}

fn has_label(output: &egui::FullOutput, label: &str) -> bool {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .is_some_and(|update| {
            update
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some(label))
        })
}

fn repaint_delay(output: &egui::FullOutput) -> Duration {
    output.viewport_output[&egui::ViewportId::ROOT].repaint_delay
}

fn scheduled_delay(remaining: Duration) -> Duration {
    remaining
}

fn pointer(point: egui::Pos2) -> Vec<egui::Event> {
    vec![egui::Event::PointerMoved(point)]
}

#[test]
fn stationary_hover_reserves_only_the_remaining_delay_then_opens_at_the_deadline() {
    let context = context();
    let mut root = root();
    let _ = frame(&context, &mut root, true, 0.0, Vec::new());
    let settled = frame(&context, &mut root, true, 0.0, Vec::new());
    assert_eq!(repaint_delay(&settled), Duration::MAX);
    let point = bounds(&settled, "show outline").center();

    let started = frame(&context, &mut root, true, 1.0, pointer(point));
    assert!(!has_label(&started, "outline parent"));
    assert_eq!(
        context.input(|input| input.pointer.hover_pos()),
        Some(point)
    );
    assert!(bounds(&started, "show outline").contains(point));
    assert_eq!(repaint_delay(&started), Duration::ZERO);

    let pointer_refresh = frame(&context, &mut root, true, 1.0, Vec::new());
    assert!(!has_label(&pointer_refresh, "outline parent"));
    assert_eq!(
        context.input(|input| input.pointer.hover_pos()),
        Some(point)
    );
    assert!(bounds(&pointer_refresh, "show outline").contains(point));
    assert_eq!(repaint_delay(&pointer_refresh), Duration::ZERO);

    let pending = frame(&context, &mut root, true, 1.0, Vec::new());
    assert!(!has_label(&pending, "outline parent"));
    assert_eq!(repaint_delay(&pending), scheduled_delay(HOVER_DELAY));

    let still_pending = frame(&context, &mut root, true, 1.125, Vec::new());
    assert!(!has_label(&still_pending, "outline parent"));
    assert_eq!(
        repaint_delay(&still_pending),
        scheduled_delay(Duration::from_millis(175))
    );

    let later_pending = frame(&context, &mut root, true, 1.1875, Vec::new());
    assert!(!has_label(&later_pending, "outline parent"));
    assert_eq!(
        repaint_delay(&later_pending),
        scheduled_delay(Duration::from_millis(113))
    );

    let opened = frame(&context, &mut root, true, 1.3125, Vec::new());
    assert!(has_label(&opened, "outline parent"));
}

#[test]
fn leaving_or_disabling_the_parent_cancels_a_pending_hover_open() {
    let context = context();
    let mut root = root();
    let initial = frame(&context, &mut root, true, 0.0, Vec::new());
    let point = bounds(&initial, "show outline").center();
    let outside = egui::pos2(VIEWPORT.x - 1.0, VIEWPORT.y - 1.0);

    let _ = frame(&context, &mut root, true, 1.0, pointer(point));
    let left = frame(&context, &mut root, true, 1.125, pointer(outside));
    assert!(!has_label(&left, "outline parent"));
    let after_leave = frame(&context, &mut root, true, 1.3125, Vec::new());
    assert!(!has_label(&after_leave, "outline parent"));

    let disabled_start = frame(&context, &mut root, false, 2.0, pointer(point));
    assert!(!has_label(&disabled_start, "outline parent"));
    let reenabled = frame(&context, &mut root, true, 2.3125, Vec::new());
    assert!(!has_label(&reenabled, "outline parent"));
}
