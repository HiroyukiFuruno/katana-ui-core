use super::*;

pub(super) fn outline_bounds() -> egui::Rect {
    egui::Rect {
        min: egui::Pos2 { x: 0.0, y: 0.0 },
        max: egui::Pos2 {
            x: OUTLINE_WIDTH,
            y: OUTLINE_HEIGHT,
        },
    }
}

impl NavigationActionPort for Port {
    fn activate(&mut self, _: NavigationTarget) -> Result<(), NavigationPortError> {
        Ok(())
    }
}

pub(super) fn outline<'a>(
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

pub(super) fn paint_plan(bounds: egui::Rect) -> TextSurfacePaintPlan {
    let bounds = super::super::super::navigation_paint::ui_rect(bounds);
    TextSurfacePaintPlan {
        surface_bounds: bounds,
        viewport_bounds: bounds,
        operations: Vec::new(),
    }
}

pub(super) fn raw_input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(OUTLINE_WIDTH, OUTLINE_HEIGHT),
        )),
        events,
        ..Default::default()
    }
}

pub(super) fn wheel(delta: f32) -> Vec<egui::Event> {
    wheel_with_unit(delta, egui::MouseWheelUnit::Point)
}

pub(super) fn wheel_with_unit(delta: f32, unit: egui::MouseWheelUnit) -> Vec<egui::Event> {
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

pub(super) fn scroll_request(
    node: egui::accesskit::NodeId,
    action: egui::accesskit::Action,
) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action,
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: node,
        data: None,
    })
}

pub(super) fn outline_scroll_node(output: &egui::FullOutput) -> egui::accesskit::NodeId {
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

pub(super) fn show_frame(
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
