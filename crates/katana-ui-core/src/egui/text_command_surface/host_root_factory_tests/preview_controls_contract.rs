use super::navigation_contract::{Forwarder, Port, frame};
use super::*;
use crate::egui::text_command_surface::{
    NavigationEntry, NavigationTarget, PreviewControlsProjectionLease, PreviewOperation,
};
use std::{cell::RefCell, rc::Rc};
const HOVER_DELAY_MS: u16 = 300;

pub(super) fn projection(
    revision: u64,
    log: Rc<RefCell<Vec<String>>>,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let operations = vec![
        PreviewOperation::new("run", "Run", "run preview action")
            .action(NavigationTarget::new("preview-action")),
        PreviewOperation::new("hidden", "hidden", "hidden control")
            .enabled(false)
            .action(NavigationTarget::new("never")),
        PreviewOperation::new("outline", "Outline", "show outline")
            .icon("+")
            .outline(vec![
                NavigationEntry::new("parent", "parent", "outline parent").child(
                    NavigationEntry::new("leaf", "leaf", "outline leaf")
                        .target(NavigationTarget::new("opaque-leaf")),
                ),
            ]),
        PreviewOperation::new("empty", "Empty", "show empty outline"),
    ];
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"preview-controls",
        presentation(),
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    EguiTextCommandSurfaceHostProjectionLease::new(token, |_| Ok(None)).with_editor_viewport(
        EditorViewportProjectionLease::new(
            crate::render_model::UiImageSurfaceProps::new("image", 1, 1, vec![255; 4])
                .expect("image"),
        )
        .with_controls(
            PreviewControlsProjectionLease::new(operations, Port(log))
                .hover_delay_ms(HOVER_DELAY_MS)
                .current_target(NavigationTarget::new("opaque-leaf")),
        ),
    )
}

fn has_label(full: &egui::FullOutput, label: &str) -> bool {
    full.platform_output
        .accesskit_update
        .as_ref()
        .is_some_and(|update| {
            update
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some(label))
        })
}

#[test]
fn root_preview_outline_hierarchy_selects_once_and_omits_disabled_control() {
    for mode in ["pointer", "keyboard", "accesskit"] {
        check_outline_hierarchy(mode);
    }
}

fn check_outline_hierarchy(mode: &str) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(projection(1, log.clone()))
        .expect("root");
    let ctx = egui::Context::default();
    let (_, full) = frame(&ctx, &mut root, vec![]);
    assert!(!has_label(&full, "hidden control"));
    let (_, full) = super::input_actions::activate(&ctx, &mut root, &full, "show outline", mode);
    assert!(has_label(&full, "outline parent"));
    assert!(!has_label(&full, "outline leaf"));
    let (_, _) = super::input_actions::activate(&ctx, &mut root, &full, "outline parent", mode);
    let (_, full) = frame(&ctx, &mut root, vec![]);
    assert_outline_leaf_selected(&full);
    let (selected, _) =
        super::input_actions::activate(&ctx, &mut root, &full, "outline leaf", mode);
    assert!(log.borrow().is_empty());
    selected.forward_events_once(&mut Forwarder).expect("once");
    assert_eq!(&*log.borrow(), &["opaque-leaf"]);
    assert!(selected.forward_events_once(&mut Forwarder).is_err());
    assert_outline_closes_after_empty_selection(&ctx, &mut root, mode);
}

fn assert_outline_leaf_selected(full: &egui::FullOutput) {
    assert_eq!(
        full.platform_output
            .accesskit_update
            .as_ref()
            .expect("AX")
            .nodes
            .iter()
            .find(|(_, node)| node.label() == Some("outline leaf"))
            .expect("current outline item")
            .1
            .is_selected(),
        Some(true)
    );
}

fn assert_outline_closes_after_empty_selection(
    ctx: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    mode: &str,
) {
    let (_, full) = frame(ctx, root, vec![]);
    let (_, full) = super::input_actions::activate(ctx, root, &full, "show empty outline", mode);
    assert!(!has_label(&full, "outline parent"));
    let (_, full) = frame(
        ctx,
        root,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let (_, closed) = frame(ctx, root, vec![]);
    assert!(!has_label(&closed, "outline parent"));
    assert!(!has_label(&closed, "固定解除"));
    drop(full);
}
