use super::*;

pub(in super::super) fn input_with_one_tab(revision: u64) -> SanitizedDocumentRootInput {
    input(revision, b"document", "本文 ⭐️").with_tab_projection(SanitizedTabProjection::new([
        SanitizedTabGroup::new(
            SanitizedTabGroupTarget::from_opaque_bytes([0]),
            0,
            "ドキュメント",
        )
        .tab(SanitizedTab::new(
            SanitizedTabTarget::from_opaque_bytes([1]),
            0,
            "最初",
        )),
    ]))
}

pub(in super::super) fn command_input(
    revision: u64,
    calls: Rc<RefCell<usize>>,
    enabled: bool,
    visible: bool,
    capability: bool,
    dropdown: bool,
    reject: bool,
) -> SanitizedDocumentRootInput {
    command_input_with_callbacks(
        revision,
        calls.clone(),
        calls,
        enabled,
        visible,
        capability,
        dropdown,
        reject,
    )
}

pub(in super::super) fn command_input_with_callbacks(
    revision: u64,
    direct_calls: Rc<RefCell<usize>>,
    dropdown_calls: Rc<RefCell<usize>>,
    enabled: bool,
    visible: bool,
    capability: bool,
    dropdown: bool,
    reject: bool,
) -> SanitizedDocumentRootInput {
    use crate::egui::text_command_surface::{
        SanitizedCommandDropdownItem, SanitizedCommandGroup, SanitizedCommandItem,
        SanitizedCommandProjection, SanitizedCommandTarget,
    };

    let target = |bytes: &[u8], calls: Rc<RefCell<usize>>| {
        let target = SanitizedCommandTarget::from_opaque_bytes(bytes.to_vec());
        if capability {
            target.with_unit_capability(move || {
                *calls.borrow_mut() += 1;
                if reject { Err(()) } else { Ok(()) }
            })
        } else {
            target
        }
    };
    let item = SanitizedCommandItem::new(
        target(b"direct-target-secret", direct_calls),
        0,
        "直接 日本語 ⭐️👩‍💻",
    )
    .enabled_state(enabled)
    .visible_state(visible);
    let item = if dropdown {
        item.dropdown_item(
            SanitizedCommandDropdownItem::new(
                target(b"dropdown-target-secret", dropdown_calls),
                0,
                "選択 日本語 ⭐️👩‍💻",
            )
            .enabled_state(enabled)
            .visible_state(visible),
        )
    } else {
        item
    };
    input(revision, b"command-document", "本文 日本語 ⭐️👩‍💻").with_command_projection(
        SanitizedCommandProjection::new([
            SanitizedCommandGroup::new(0, "操作 日本語 ⭐️👩‍💻").item(item)
        ]),
    )
}

pub(in super::super) fn floating_command_input(
    revision: u64,
    calls: Rc<RefCell<usize>>,
    enabled: bool,
    visible: bool,
    capability: bool,
    reject: bool,
) -> SanitizedDocumentRootInput {
    use crate::egui::text_command_surface::{
        SanitizedCommandGroup, SanitizedCommandItem, SanitizedCommandProjection,
        SanitizedCommandTarget,
    };

    let target = SanitizedCommandTarget::from_opaque_bytes(b"floating-target-secret".to_vec());
    let target = if capability {
        target.with_unit_capability(move || {
            *calls.borrow_mut() += 1;
            if reject { Err(()) } else { Ok(()) }
        })
    } else {
        target
    };
    let projection =
        SanitizedCommandProjection::new([SanitizedCommandGroup::new(0, "浮遊操作 日本語 ⭐️")
            .item(
                SanitizedCommandItem::new(target, 0, "太字 日本語 ⭐️")
                    .enabled_state(enabled)
                    .visible_state(visible),
            )]);
    input(revision, b"floating-document", "本文 日本語 ⭐️👩‍💻")
        .with_floating_command_projection(projection)
}

pub(in super::super) fn command_node(
    output: &egui::FullOutput,
    label: &str,
) -> (egui::accesskit::NodeId, egui::Rect) {
    accesskit_node(output, label, egui::accesskit::Role::Button)
}

pub(in super::super) fn context_menu_node(
    output: &egui::FullOutput,
    label: &str,
) -> (egui::accesskit::NodeId, egui::Rect) {
    accesskit_node(output, label, egui::accesskit::Role::MenuItem)
}

pub(in super::super) fn run_command_root_frame(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
    events: Vec<egui::Event>,
) -> (egui::FullOutput, super::super::SanitizedDocumentRootFrame) {
    let (output, frame) = run_command_root_frame_result(context, root, events);
    (output, frame.expect("command frame exists"))
}
