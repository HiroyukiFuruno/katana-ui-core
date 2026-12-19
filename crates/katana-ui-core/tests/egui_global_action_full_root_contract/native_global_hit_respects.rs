use super::*;

#[test]
fn native_global_hit_respects_cover_disabled_clip_and_outside_release() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, false, true, Rc::new(RefCell::new(Vec::new()))))
        .expect("root");
    let (_, initial) = guarded_frame(&context, &mut root, Vec::new(), false, false, false);
    let pos = button(&initial, "Global actions").expect("menu").1.center();
    assert!(
        button(&initial, "Global action").is_none(),
        "closed menu is absent"
    );
    let (clipped_frame, clipped) =
        guarded_frame(&context, &mut root, Vec::new(), false, true, false);
    assert!(
        clipped_frame
            .interaction_locator()
            .request(KucGlobalActionsProjection::new("Global actions").menu_selector())
            .is_err()
    );
    assert!(
        button(&clipped, "Global actions").is_none(),
        "clipped menu has no accessible hit"
    );
    let (disabled, _) = guarded_frame(
        &context,
        &mut root,
        vec![egui::Event::Key {
            key: egui::Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        }],
        true,
        false,
        false,
    );
    let mut f = Forwarder(None);
    root.forward_global_events_once(&disabled, &mut f)
        .expect("forward disabled");
    let mut d = Dispatcher { seen: Vec::new() };
    f.0.take()
        .expect("transport")
        .dispatch_once(&mut d)
        .expect("dispatch");
    assert!(d.seen.is_empty(), "disabled root suppresses shortcuts");
    let _ = guarded_frame(&context, &mut root, Vec::new(), false, false, true);
    let _ = guarded_frame(&context, &mut root, Vec::new(), false, false, true);
    let (_, covered) = guarded_frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(pos),
            pointer(pos, true),
            pointer(pos, false),
        ],
        false,
        false,
        true,
    );
    assert!(
        button(&covered, "Global action").is_none(),
        "cover owns pointer"
    );
    let _ = guarded_frame(&context, &mut root, Vec::new(), false, false, false);
    let _ = guarded_frame(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(pos), pointer(pos, true)],
        false,
        false,
        false,
    );
    let outside = egui::pos2(600.0, 400.0);
    let _ = guarded_frame(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(outside), pointer(outside, false)],
        false,
        false,
        false,
    );
    let _ = guarded_frame(
        &context,
        &mut root,
        vec![pointer(outside, true)],
        false,
        false,
        false,
    );
    let (_, after) = guarded_frame(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(pos), pointer(pos, false)],
        false,
        false,
        false,
    );
    assert!(
        button(&after, "Global action").is_none(),
        "outside release clears capture"
    );
}
