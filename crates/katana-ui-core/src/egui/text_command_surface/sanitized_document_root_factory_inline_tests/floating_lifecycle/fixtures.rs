use super::*;

pub(super) fn lifecycle_root(
    top_calls: &Rc<RefCell<usize>>,
    floating_calls: &Rc<RefCell<usize>>,
) -> super::super::SanitizedDocumentRoot {
    use crate::egui::text_command_surface::{
        SanitizedCommandGroup, SanitizedCommandItem, SanitizedCommandProjection,
        SanitizedCommandTarget,
    };

    let top_projection =
        SanitizedCommandProjection::new([SanitizedCommandGroup::new(1, "トップ操作 日本語 ⭐️")
            .item(SanitizedCommandItem::new(
                SanitizedCommandTarget::from_opaque_bytes(b"top-target-secret")
                    .with_unit_capability({
                        let calls = top_calls.clone();
                        move || {
                            *calls.borrow_mut() += 1;
                            Ok::<(), ()>(())
                        }
                    }),
                0,
                "トップ 日本語 ⭐️",
            ))]);
    let floating_projection =
        SanitizedCommandProjection::new([SanitizedCommandGroup::new(0, "選択操作 日本語 ⭐️")
            .item(SanitizedCommandItem::new(
                SanitizedCommandTarget::from_opaque_bytes(b"floating-target-secret")
                    .with_unit_capability({
                        let calls = floating_calls.clone();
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
            input(1, b"floating-document", "本文 日本語 ⭐️👩‍💻")
                .with_command_projection(top_projection)
                .with_floating_command_projection(floating_projection),
        )
        .expect("retain succeeds")
}
