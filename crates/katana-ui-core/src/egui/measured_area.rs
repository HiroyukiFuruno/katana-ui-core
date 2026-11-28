pub(super) fn initialize(context: &egui::Context, id: egui::Id, bounds: egui::Rect) {
    if egui::containers::AreaState::load(context, id).is_some() {
        return;
    }
    /* WHY: KUCで計測済みの寸法を使い、初回から描画と操作ツリーを揃える。 */
    context.memory_mut(|memory| {
        memory.areas_mut().set_state(
            egui::LayerId::new(egui::Order::Foreground, id),
            egui::containers::AreaState {
                pivot_pos: Some(bounds.min),
                size: Some(bounds.size()),
                ..Default::default()
            },
        );
    });
}
