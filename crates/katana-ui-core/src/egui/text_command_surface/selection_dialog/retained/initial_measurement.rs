use super::{
    SelectionDialogProjectionLease, SelectionDialogRetainedState, TextCommandSurfaceStyle,
};

impl SelectionDialogRetainedState {
    pub(super) fn initialize_modal_area(
        &self,
        context: &egui::Context,
        id: egui::Id,
        style: &TextCommandSurfaceStyle,
    ) -> Result<(), String> {
        if egui::containers::AreaState::load(context, id).is_some() {
            return Ok(());
        }
        /* WHY: 入力を持たない計測専用stateで初回寸法を確定し、実stateの操作を再実行しない。 */
        let mut measured = Self::new(self.measurement_lease(), &self.resources);
        let measurement = egui::Context::default();
        measurement.set_global_style((*context.global_style()).clone());
        measurement.set_pixels_per_point(context.pixels_per_point());
        let screen = context.content_rect();
        let mut result = Err("selection dialog measurement did not run".to_owned());
        let input = egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        };
        let mut output = measurement.run_ui(input, |ui| {
            let mut projection = measured.lease.projection.clone();
            let mut operations = Vec::new();
            let mut events = Vec::new();
            let close = super::SelectionDialogOperation::Closed;
            let shown = egui::Modal::new(id).show(ui.ctx(), |ui| {
                measured.show_contents(
                    ui,
                    screen,
                    &mut projection,
                    true,
                    &close,
                    style,
                    &mut operations,
                    &mut events,
                )
            });
            result = shown.inner.map(|()| shown.response.rect.size());
        });
        output.textures_delta.clear();
        let bounds = egui::Rect::from_center_size(screen.center(), result?);
        crate::egui::measured_area::initialize(context, id, bounds);
        Ok(())
    }

    fn measurement_lease(&self) -> SelectionDialogProjectionLease {
        SelectionDialogProjectionLease {
            revision: self.lease.revision,
            title: self.lease.title.clone(),
            controls: self.lease.controls.clone(),
            open: self.lease.open,
            disabled: self.lease.disabled,
            readonly: self.lease.readonly,
            projection: self.lease.projection.clone(),
            query_arrow_policies: self.lease.query_arrow_policies.clone(),
            search_mode_presentations: self.lease.search_mode_presentations.clone(),
        }
    }
}
