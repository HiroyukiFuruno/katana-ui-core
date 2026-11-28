//! History, candidate and submission controls after the input draft is current.
use super::adapter::EguiSourceAddressStripAdapter;
use super::interaction::Interaction;
use super::raster::Raster;
use super::types::{
    EguiSourceAddressStripError, EguiSourceAddressStripOutput, SourceAddressPaintPlan,
    SourceAddressRenderStyle,
};
use crate::molecule::structured::source_address_strip::{SourceAddressAction, SourceAddressStrip};

impl EguiSourceAddressStripAdapter {
    pub(super) fn show_controls(
        &mut self,
        ui: &mut egui::Ui,
        strip: &mut SourceAddressStrip,
        style: &SourceAddressRenderStyle,
        plan: &mut SourceAddressPaintPlan,
        output: &mut EguiSourceAddressStripOutput,
    ) -> Result<(), EguiSourceAddressStripError> {
        self.show_toggle(ui, strip, style, plan, output, true)?;
        self.show_toggle(ui, strip, style, plan, output, false)?;
        let submit = Raster::raster_button(
            self,
            plan,
            ui,
            "開く",
            strip.presentation().accessibility(),
            strip.enabled(),
            style,
        )?;
        Interaction::publish_button_accessibility(
            ui,
            submit.id,
            submit.rect,
            "開く",
            strip.enabled(),
        );
        if Interaction::activated(ui, &submit)
            && let Some(event) = strip.apply_action(SourceAddressAction::Submit)
        {
            output.record(event);
        }
        Ok(())
    }

    fn show_toggle(
        &mut self,
        ui: &mut egui::Ui,
        strip: &mut SourceAddressStrip,
        style: &SourceAddressRenderStyle,
        plan: &mut SourceAddressPaintPlan,
        output: &mut EguiSourceAddressStripOutput,
        history: bool,
    ) -> Result<(), EguiSourceAddressStripError> {
        if if history {
            strip.history().is_empty()
        } else {
            strip.candidates().is_empty()
        } {
            return Ok(());
        }
        let open = if history {
            strip.history_open()
        } else {
            strip.candidates_open()
        };
        let label = match (history, open) {
            (true, true) => "履歴を閉じる",
            (true, false) => "履歴を開く",
            (false, true) => "候補を閉じる",
            (false, false) => "候補を開く",
        };
        let button = Raster::raster_button(
            self,
            plan,
            ui,
            label,
            if history { "履歴" } else { "候補" },
            strip.enabled(),
            style,
        )?;
        Interaction::publish_button_accessibility(
            ui,
            button.id,
            button.rect,
            label,
            strip.enabled(),
        );
        if Interaction::activated(ui, &button) {
            let action = match (history, open) {
                (true, true) => SourceAddressAction::CloseHistory,
                (true, false) => SourceAddressAction::OpenHistory,
                (false, true) => SourceAddressAction::CloseCandidates,
                (false, false) => SourceAddressAction::OpenCandidates,
            };
            if let Some(event) = strip.apply_action(action) {
                output.record(event);
            }
        }
        Ok(())
    }
}
