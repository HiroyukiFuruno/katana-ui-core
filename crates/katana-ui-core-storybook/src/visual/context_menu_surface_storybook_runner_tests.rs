use super::context_menu_surface_storybook_runner_state::ContextMenuStorybookState;
use super::run_storybook_context_menu;

#[test]
fn run_storybook_context_menu_contracts_yield_stable_evidence()
-> Result<(), Box<dyn std::error::Error>> {
    let evidence = run_storybook_context_menu()?;
    assert!(evidence.pointer_clamped);
    assert!(!evidence.composite_hash.is_empty());
    assert!(!evidence.plan_hash.is_empty());
    assert!(!evidence.frame_hash.is_empty());
    assert!(!evidence.accesskit_labels.is_empty());
    assert!(
        evidence
            .accesskit_labels
            .iter()
            .all(|label| !label.is_empty())
    );
    Ok(())
}

#[test]
fn stateful_runner_records_escape_and_outside_closure_events()
-> Result<(), Box<dyn std::error::Error>> {
    let mut state = ContextMenuStorybookState::new()?;
    state.assert_pointer_escape_and_outside_closures()
}

#[test]
fn pointer_invocation_preserves_an_anchored_menu_before_follow_up_events()
-> Result<(), Box<dyn std::error::Error>> {
    let mut state = ContextMenuStorybookState::new()?;
    let evidence = state.open_pointer_menu()?;

    assert!(evidence.pointer_clamped);
    assert!(!evidence.plan_hash.is_empty());
    assert!(!evidence.frame_hash.is_empty());
    Ok(())
}
