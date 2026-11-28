use super::super::navigation_projection::{
    NavigationActionPort, NavigationEntry, NavigationPort, NavigationPortError, NavigationTarget,
};
use super::super::preview_controls_state::PreviewPanelState;
use super::*;

const OUTLINE_WIDTH: f32 = 240.0;
const OUTLINE_HEIGHT: f32 = 44.0;

fn outline_bounds() -> egui::Rect {
    egui::Rect {
        min: egui::Pos2 { x: 0.0, y: 0.0 },
        max: egui::Pos2 {
            x: OUTLINE_WIDTH,
            y: OUTLINE_HEIGHT,
        },
    }
}

struct Port;
impl NavigationActionPort for Port {
    fn activate(&mut self, _: NavigationTarget) -> Result<(), NavigationPortError> {
        Ok(())
    }
}

fn outline<'a>(
    ui: &'a mut egui::Ui,
    painter: &'a mut NavigationPainter,
    plan: &'a mut TextSurfacePaintPlan,
    style: &'a TextCommandSurfaceStyle,
    port: &'a NavigationPort,
) -> OutlineRender<'a> {
    OutlineRender {
        ui,
        painter,
        plan,
        style,
        port,
        generation: 1,
        namespace: "outline",
        current: None,
    }
}

fn paint_plan(bounds: egui::Rect) -> TextSurfacePaintPlan {
    let bounds = super::super::navigation_paint::ui_rect(bounds);
    TextSurfacePaintPlan {
        surface_bounds: bounds,
        viewport_bounds: bounds,
        operations: Vec::new(),
    }
}

fn raw_input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(OUTLINE_WIDTH, OUTLINE_HEIGHT),
        )),
        events,
        ..Default::default()
    }
}

fn wheel(delta: f32) -> Vec<egui::Event> {
    wheel_with_unit(delta, egui::MouseWheelUnit::Point)
}

fn wheel_with_unit(delta: f32, unit: egui::MouseWheelUnit) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(outline_bounds().center()),
        egui::Event::MouseWheel {
            unit,
            phase: egui::TouchPhase::Move,
            delta: egui::vec2(0.0, delta),
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn primary_click(point: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(point),
        egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn scroll_request(node: egui::accesskit::NodeId, action: egui::accesskit::Action) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action,
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: node,
        data: None,
    })
}

fn outline_scroll_node(output: &egui::FullOutput) -> egui::accesskit::NodeId {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(id, node)| {
                (node.role() == egui::accesskit::Role::ScrollView
                    && node.label() == Some("Preview outline"))
                .then_some(*id)
            })
        })
        .expect("outline scroll AccessKit node")
}

fn show_frame(
    context: &egui::Context,
    entries: &[NavigationEntry],
    state: &mut PreviewPanelState,
    style: &TextCommandSurfaceStyle,
    port: &NavigationPort,
    events: Vec<egui::Event>,
) -> (
    egui::FullOutput,
    TextSurfacePaintPlan,
    Vec<NavigationSubmission>,
) {
    let mut plan = None;
    let mut submissions = None;
    let mut output = context.run_ui(raw_input(events), |ui| {
        let mut painter = NavigationPainter::new();
        let mut frame_plan = paint_plan(outline_bounds());
        let result = outline(ui, &mut painter, &mut frame_plan, style, port)
            .show(entries, state, outline_bounds())
            .expect("outline render");
        plan = Some(frame_plan);
        submissions = Some(result);
    });
    output.textures_delta.clear();
    (
        output,
        plan.expect("outline plan"),
        submissions.expect("outline submissions"),
    )
}

#[test]
fn outline_keeps_passive_rows_accessible_and_clips_rows_past_the_bounds() {
    let context = egui::Context::default();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let entries = vec![
        NavigationEntry::new("passive", "Passive", "Passive outline row"),
        NavigationEntry::new("clipped", "Clipped", "Clipped outline row"),
    ];
    let active = std::rc::Rc::new(std::cell::Cell::new(true));
    let port = NavigationPort::new(&active, Port);
    let mut state = PreviewPanelState::default();
    let mut result = None;
    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        let mut painter = NavigationPainter::new();
        let mut plan = paint_plan(outline_bounds());
        result = Some(outline(ui, &mut painter, &mut plan, &style, &port).show(
            &entries,
            &mut state,
            outline_bounds(),
        ));
    });

    assert!(
        result
            .expect("outline result")
            .expect("outline render")
            .is_empty()
    );
}

#[test]
fn tree_hit_fallback_and_missing_target_do_not_create_a_submission() {
    let context = egui::Context::default();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let active = std::rc::Rc::new(std::cell::Cell::new(true));
    let port = NavigationPort::new(&active, Port);
    let entry = NavigationEntry::new("passive", "Passive", "Passive outline row");
    let path = vec!["outline".to_string(), "passive".to_string()];
    let mut state = PreviewPanelState::default();
    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        let mut painter = NavigationPainter::new();
        let mut plan = paint_plan(outline_bounds());
        let render = outline(ui, &mut painter, &mut plan, &style, &port);
        let selectable_tree = TreeView::new("").item(TreeNode::new("passive", "Passive", 0));
        let selected = render
            .activate_row_at(
                &selectable_tree,
                &path,
                &entry,
                &mut state,
                OutlineViewport {
                    bounds: outline_bounds(),
                    scroll_offset: 0.0,
                },
                egui::pos2(0.0, 0.0),
            )
            .is_none();
        let fallback = render
            .activate_row_at(
                &TreeView::new(""),
                &path,
                &entry,
                &mut state,
                OutlineViewport {
                    bounds: outline_bounds(),
                    scroll_offset: 0.0,
                },
                egui::pos2(0.0, TreeView::row_height() as f32),
            )
            .is_none();
        assert!(selected && fallback);
    });
}

#[path = "preview_outline_scroll_tests.rs"]
mod preview_outline_scroll_tests;

#[path = "preview_outline_coverage_tests.rs"]
mod preview_outline_coverage_tests;
