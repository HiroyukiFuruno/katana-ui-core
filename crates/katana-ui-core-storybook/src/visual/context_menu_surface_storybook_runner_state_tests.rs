use super::ContextMenuStorybookState;
use crate::visual::text_surface_fixture;
use katana_ui_core::text_surface::TextSurface;

const NARROW_VIEWPORT_WIDTH_PX: u32 = 128;

#[test]
fn state_runner_exercises_pointer_keyboard_and_accesskit_context_paths()
-> Result<(), Box<dyn std::error::Error>> {
    let mut state = ContextMenuStorybookState::new()?;
    let mut evidence = state.open_pointer_menu()?;
    state.exercise_typeahead_disabled_and_submenu(&mut evidence)?;
    state.assert_keyboard_and_accesskit_closures()?;
    state.assert_pointer_escape_and_outside_closures()?;

    assert!(!evidence.accesskit_labels.is_empty());
    Ok(())
}

#[test]
fn open_pointer_menu_propagates_the_actual_missing_pointer_anchor()
-> Result<(), Box<dyn std::error::Error>> {
    let mut state = state_with_narrow_text_surface()?;

    let error = state
        .open_pointer_menu()
        .err()
        .ok_or_else(|| std::io::Error::other("a narrow surface must reject the pointer anchor"))?;

    assert_eq!(
        "actual secondary-click did not produce an anchor",
        error.to_string()
    );
    Ok(())
}

#[test]
fn pointer_closure_propagates_the_actual_missing_pointer_anchor()
-> Result<(), Box<dyn std::error::Error>> {
    let mut state = state_with_narrow_text_surface()?;

    let error = state
        .assert_pointer_escape_and_outside_closures()
        .err()
        .ok_or_else(|| std::io::Error::other("a narrow surface must reject the pointer anchor"))?;

    assert_eq!(
        "actual secondary-click did not produce an anchor",
        error.to_string()
    );
    Ok(())
}

fn state_with_narrow_text_surface() -> Result<ContextMenuStorybookState, Box<dyn std::error::Error>>
{
    let mut state = ContextMenuStorybookState::new()?;
    let mut props = text_surface_fixture::text_surface_fixture().props().clone();
    props.viewport.width = NARROW_VIEWPORT_WIDTH_PX;
    state.text_surface = TextSurface::new(props);
    Ok(state)
}
