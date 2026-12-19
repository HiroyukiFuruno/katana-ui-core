#![cfg(feature = "egui")]

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceFloatingPresentation, EguiTextCommandSurfaceHostProjectionEncoder,
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfaceHostRootFrame, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootEventTransport, EguiTextCommandSurfaceRootFactory,
    KucRootEventBatchContext, KucRootEventBatchForwarder, KucTextSelectionContinuationError,
    TextCommandSurfaceStyle,
};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeDisplayMode, CommandChromeToolbarPresentation,
    FloatingCommandToolbarVisibility,
};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

use std::{cell::Cell, rc::Rc};

struct Forwarder(usize);

struct Fixture {
    root: EguiTextCommandSurfaceHostRoot,
    presentation: EguiTextCommandSurfacePresentation,
    selection: Rc<Cell<(usize, usize)>>,
    changes: Rc<Cell<usize>>,
    revision: u64,
}

#[test]
fn full_root_selection_continuation_handles_empty_short_and_trailing_lines_with_lease_echo() {
    for source in [
        "# Sample document\n\n日本語⭐️を編集してください。\n\n\u{0060}\u{0060}\u{0060}rust\nfn main() {}\n\u{0060}\u{0060}\u{0060}\n",
        "A\n\nB\n",
    ] {
        for synchronize in [false, true] {
            let context = egui::Context::default();
            let mut fixture = Fixture::new(source);
            let initial = fixture.frame(&context, Default::default());
            let mut continuation = initial
                .interaction_locator()
                .begin_text_selection()
                .expect("geometry");
            let mut completed = false;
            for step in 0..5 {
                if synchronize {
                    fixture.synchronize();
                }
                let mut input = egui::RawInput::default();
                continuation
                    .apply_to_raw_input_once(&mut input)
                    .expect("apply");
                assert!(matches!(
                    continuation.apply_to_raw_input_once(&mut input),
                    Err(KucTextSelectionContinuationError::AlreadyApplied)
                ));
                let frame = fixture.frame(&context, input);
                match continuation.advance(frame.interaction_locator()) {
                    Ok(Some(next)) => continuation = next,
                    Ok(None) => {
                        assert_eq!(step, 4);
                        completed = true;
                        break;
                    }
                    Err(error) => panic!("step {step}, sync={synchronize}: {error:?}"),
                }
            }
            assert!(completed);
            assert_ne!(fixture.selection.get().0, fixture.selection.get().1);
            assert_eq!(fixture.changes.get(), 0);
        }
    }
}

#[path = "egui_text_selection_continuation_issue_contract/frame.rs"]
mod frame;
