use super::*;

const CONTROL_X: f32 = 16.0;
const CONTROL_Y: f32 = 12.0;
const CONTROL_WIDTH: f32 = 80.0;
const CONTROL_HEIGHT: f32 = 24.0;

fn control_bounds() -> egui::Rect {
    egui::Rect::from_min_size(
        egui::pos2(CONTROL_X, CONTROL_Y),
        egui::vec2(CONTROL_WIDTH, CONTROL_HEIGHT),
    )
}

#[test]
fn disabled_response_clears_captured_press_before_reenable_coverage_regression()
-> Result<(), TabStripRetainedError> {
    let operations = std::rc::Rc::new(RefCell::new(Vec::new()));
    let mut state = state_with_recording_port(std::rc::Rc::clone(&operations));
    let context = egui::Context::default();

    assert!(!activation_frame(
        &context,
        &mut state,
        true,
        pointer_event(true)
    )?);
    assert!(state.overlay_input.primary_press.is_some());
    assert!(!activation_frame(&context, &mut state, false, Vec::new())?);
    assert!(state.overlay_input.primary_press.is_none());
    assert!(!activation_frame(
        &context,
        &mut state,
        true,
        pointer_event(false)
    )?);
    assert!(operations.borrow().is_empty());

    assert!(!activation_frame(
        &context,
        &mut state,
        true,
        pointer_event(true)
    )?);
    assert!(activation_frame(
        &context,
        &mut state,
        true,
        pointer_event(false)
    )?);
    assert_eq!(
        operations.borrow().as_slice(),
        &[TabStripProposalOperationClass::Other]
    );
    Ok(())
}

fn state_with_recording_port(
    operations: std::rc::Rc<RefCell<Vec<TabStripProposalOperationClass>>>,
) -> TabStripRetainedState {
    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .tab(
            TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(b"tab"),
                TabStripText::new("tab"),
            )
            .capabilities(TabStripTabCapabilities::new().selectable(true)),
        );
    let mut state = build_state_with_projection(projection);
    state.port = Some(TabStripProposalPortHandle::new(RecordingPort::new(
        operations,
    )));
    state
}

fn activation_frame(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    enabled: bool,
    events: Vec<egui::Event>,
) -> Result<bool, TabStripRetainedError> {
    let mut activated = Ok(false);
    let mut output = context.run_ui(
        egui::RawInput {
            events,
            ..Default::default()
        },
        |ui| {
            if enabled {
                activated = activate_control(ui, state);
            } else {
                ui.add_enabled_ui(false, |ui| activated = activate_control(ui, state));
            }
        },
    );
    output.textures_delta.clear();
    activated
}

fn activate_control(
    ui: &mut egui::Ui,
    state: &mut TabStripRetainedState,
) -> Result<bool, TabStripRetainedError> {
    let response = ui.interact(
        control_bounds(),
        egui::Id::unique("tab-strip-disabled-capture-coverage"),
        egui::Sense::click(),
    );
    state.routes.register_response(
        "root-tab-0-label",
        response.id,
        ui_rect(control_bounds()),
        "tab",
        false,
    );
    state.forward_response_activation(ui, &response)
}

fn pointer_event(pressed: bool) -> Vec<egui::Event> {
    let point = control_bounds().center();
    vec![
        egui::Event::PointerMoved(point),
        egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}
