#[path = "floating_lifecycle/fixtures.rs"]
mod fixtures;
use self::fixtures::*;
#[path = "floating_lifecycle/selection.rs"]
mod selection;
use self::selection::*;
#[path = "floating_lifecycle/activation.rs"]
mod activation;
use self::activation::*;
use super::command_support::assert_command_forwarded_once;
use super::root_frame_support::*;
use super::support::*;
use super::*;
#[test]
fn physical_text_selection_controls_floating_surface_lifecycle() {
    let top_calls = Rc::new(RefCell::new(0));
    let floating_calls = Rc::new(RefCell::new(0));
    let mut root = lifecycle_root(&top_calls, &floating_calls);
    let context = egui::Context::default();

    let (_, initial) = run_root_frame_events(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(egui::Pos2::ZERO)],
    );
    assert!(
        initial
            .output
            .evidence_text
            .record
            .frame
            .selection
            .range
            .is_collapsed()
    );
    assert!(
        initial
            .output
            .floating
            .as_ref()
            .is_none_or(|value| value.record.is_none())
    );

    select_initial_range(&context, &mut root, &initial);

    let collapsed = dismiss_then_collapse(&context, &mut root);

    let reselected = select_again(&context, &mut root, &collapsed);
    let floating_clicked = click_floating_action(&context, &mut root, &reselected);
    assert_lifecycle_command_once(&floating_clicked, &floating_calls, &top_calls);
    let outside = outside_both_regions(&reselected);

    dismiss_outside(&context, &mut root, outside);
}
