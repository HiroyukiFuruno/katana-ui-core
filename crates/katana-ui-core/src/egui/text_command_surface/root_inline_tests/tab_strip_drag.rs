#[path = "tab_strip_drag/drag_support.rs"]
mod drag_support;
use drag_support::{assert_cancel_case, assert_destination_case};

#[test]
fn tab_strip_drag_cancels_for_escape_or_a_host_rejected_destination()
-> Result<(), Box<dyn std::error::Error>> {
    for escape in [false, true] {
        assert_cancel_case(escape)?;
    }

    Ok(())
}

#[test]
fn tab_strip_drag_uses_only_host_projected_group_or_end_destinations()
-> Result<(), Box<dyn std::error::Error>> {
    for group_destination in [true, false] {
        assert_destination_case(group_destination)?;
    }

    Ok(())
}
