fn context_input(
    revision: u64,
    calls: Rc<RefCell<usize>>,
    nested: bool,
    enabled: bool,
    visible: bool,
    capability: bool,
    reject: bool,
) -> SanitizedDocumentRootInput {
    let target = |bytes: &[u8], calls: Rc<RefCell<usize>>| {
        let target = SanitizedContextMenuTarget::from_opaque_bytes(bytes.to_vec());
        if capability {
            target.with_unit_capability(move || {
                *calls.borrow_mut() += 1;
                if reject { Err(()) } else { Ok(()) }
            })
        } else {
            target
        }
    };
    let leaf = SanitizedContextMenuItem::new(
        target(b"context-leaf-secret", calls.clone()),
        0,
        "葉 日本語 ⭐️👩‍💻",
    )
    .enabled_state(enabled);
    let item = if nested {
        SanitizedContextMenuItem::new(
            SanitizedContextMenuTarget::from_opaque_bytes(b"submenu-secret".to_vec()),
            0,
            "親 日本語 ⭐️👩‍💻",
        )
        .submenu_item(leaf)
    } else {
        leaf
    };
    let projection = SanitizedContextMenuProjectionBuilder::new()
        .item(item)
        .build();
    let projection = if visible {
        projection
    } else {
        SanitizedContextMenuProjection::default()
    };
    input(revision, b"context-document", "本文 日本語 ⭐️👩‍💻").with_context_projection(projection)
}

const COVERAGE_CONTEXT_OPEN_X: f32 = 20.0;

const COVERAGE_CONTEXT_OPEN_Y: f32 = 12.0;

#[path = "root_and_context_support/frame_root_run.rs"]
mod frame_root_run;
use frame_root_run::{
    coverage_discard_root_frame, coverage_open_context_menu, run_root_frame, run_root_frame_events,
    run_root_frame_result, secondary_button, select_floating_surface,
};
