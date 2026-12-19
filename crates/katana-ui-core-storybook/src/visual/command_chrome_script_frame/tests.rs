use super::*;
use crate::visual::command_chrome_script::run_scripted_sequence;

#[test]
fn bounds_helpers_fail_closed_for_absent_script_targets() -> Result<(), CommandChromeScriptError> {
    let mut sequence = run_scripted_sequence()?;
    assert!(toolbar_action(&sequence.frames, "absent-toolbar").is_err());
    assert!(toolbar_secondary(&sequence.frames, "toolbar-bold").is_err());
    assert!(search_control(&sequence.frames, "absent-control").is_err());
    assert!(toolbar_action(&[], "absent-frame").is_err());

    let frame = sequence
        .frames
        .last_mut()
        .ok_or(CommandChromeScriptError::message("script has no frame"));
    frame?.search.record.replace = None;
    assert!(replace_bounds(&sequence.frames).is_err());

    let closed_indices = sequence
        .frames
        .iter()
        .enumerate()
        .filter_map(|(index, frame)| frame.floating.record.is_none().then_some(index))
        .collect::<Vec<_>>();
    assert!(!closed_indices.is_empty());
    for closed_index in closed_indices {
        assert!(floating_action(&sequence.frames[..=closed_index]).is_err());
    }
    Ok(())
}
