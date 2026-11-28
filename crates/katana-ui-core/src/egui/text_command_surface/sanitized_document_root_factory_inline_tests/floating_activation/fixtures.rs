use super::*;

pub(super) fn keyboard_floating_root(
    top_calls: &Rc<RefCell<usize>>,
    floating_calls: &Rc<RefCell<usize>>,
) -> super::super::SanitizedDocumentRoot {
    use crate::egui::text_command_surface::{
        SanitizedCommandGroup, SanitizedCommandItem, SanitizedCommandProjection,
        SanitizedCommandTarget,
    };
    let mut input = command_input_with_callbacks(
        1,
        top_calls.clone(),
        Rc::new(RefCell::new(0)),
        false,
        true,
        true,
        false,
        false,
    );
    let floating_target =
        SanitizedCommandTarget::from_opaque_bytes(b"floating-keyboard-target-secret".to_vec())
            .with_unit_capability({
                let calls = floating_calls.clone();
                move || {
                    *calls.borrow_mut() += 1;
                    Ok::<(), ()>(())
                }
            });
    input = input.with_floating_command_projection(SanitizedCommandProjection::new([
        SanitizedCommandGroup::new(0, "浮遊操作 日本語 ⭐️").item(SanitizedCommandItem::new(
            floating_target,
            0,
            "太字 日本語 ⭐️",
        )),
    ]));

    SanitizedDocumentRootFactory::new()
        .retain(input)
        .expect("retain succeeds")
}

pub(super) fn accesskit_floating_root(
    calls: &Rc<RefCell<usize>>,
) -> super::super::SanitizedDocumentRoot {
    use crate::egui::text_command_surface::{
        SanitizedCommandGroup, SanitizedCommandItem, SanitizedCommandProjection,
        SanitizedCommandTarget,
    };
    let projection =
        SanitizedCommandProjection::new([SanitizedCommandGroup::new(0, "浮遊操作 日本語 ⭐️")
            .item(SanitizedCommandItem::new(
                SanitizedCommandTarget::from_opaque_bytes(
                    b"floating-accesskit-target-secret".to_vec(),
                )
                .with_unit_capability({
                    let calls = calls.clone();
                    move || {
                        *calls.borrow_mut() += 1;
                        Ok::<(), ()>(())
                    }
                }),
                0,
                "太字 日本語 ⭐️",
            ))]);
    SanitizedDocumentRootFactory::new()
        .retain(
            input(1, b"floating-accesskit-document", "本文 日本語 ⭐️👩‍💻")
                .with_floating_command_projection(projection),
        )
        .expect("retain succeeds")
}
