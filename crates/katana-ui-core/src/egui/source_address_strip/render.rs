use super::adapter::EguiSourceAddressStripAdapter;
use super::interaction::Interaction;
use super::raster::Raster;
use super::types::{
    EguiSourceAddressStripError, EguiSourceAddressStripOutput, SourceAddressFrameEventClass,
    SourceAddressPaintPlan, SourceAddressRenderStyle,
};
use crate::molecule::structured::source_address_strip::{
    SourceAddressAction, SourceAddressEvent, SourceAddressStrip,
};

impl EguiSourceAddressStripOutput {
    pub(super) fn record(&mut self, event: SourceAddressEvent) {
        self.event_classes.push(match event {
            SourceAddressEvent::DraftChanged => SourceAddressFrameEventClass::DraftChanged,
            SourceAddressEvent::EnabledChanged => SourceAddressFrameEventClass::EnabledChanged,
            SourceAddressEvent::Focused => SourceAddressFrameEventClass::Focused,
            SourceAddressEvent::Blurred => SourceAddressFrameEventClass::Blurred,
            SourceAddressEvent::HistoryOpened => SourceAddressFrameEventClass::HistoryOpened,
            SourceAddressEvent::HistoryClosed => SourceAddressFrameEventClass::HistoryClosed,
            SourceAddressEvent::CandidatesOpened => SourceAddressFrameEventClass::CandidatesOpened,
            SourceAddressEvent::CandidatesClosed => SourceAddressFrameEventClass::CandidatesClosed,
            SourceAddressEvent::HistorySelected => SourceAddressFrameEventClass::HistorySelected,
            SourceAddressEvent::CandidateSelected => {
                SourceAddressFrameEventClass::CandidateSelected
            }
            SourceAddressEvent::Submitted(submission) => {
                self.submissions.push(submission);
                SourceAddressFrameEventClass::Submitted
            }
        });
    }

    pub(super) fn record_all(&mut self, events: Vec<SourceAddressEvent>) {
        for event in events {
            self.record(event);
        }
    }
}

pub(super) fn show_entries(
    adapter: &mut EguiSourceAddressStripAdapter,
    paint_plan: &mut SourceAddressPaintPlan,
    ui: &mut egui::Ui,
    strip: &mut SourceAddressStrip,
    history: bool,
    style: &SourceAddressRenderStyle,
) -> Result<Vec<SourceAddressEvent>, EguiSourceAddressStripError> {
    let entries = entry_presentations(strip, history);
    render_entries(adapter, paint_plan, ui, strip, history, style, &entries)
}

type EntryPresentation = (String, String, String);

fn entry_presentations(strip: &SourceAddressStrip, history: bool) -> Vec<EntryPresentation> {
    let entries = if history {
        strip.history()
    } else {
        strip.candidates()
    };
    entries
        .iter()
        .map(|entry| {
            let presentation = entry.presentation();
            (
                presentation.visible().to_owned(),
                presentation.tooltip().to_owned(),
                presentation.accessibility().to_owned(),
            )
        })
        .collect()
}

fn render_entries(
    adapter: &mut EguiSourceAddressStripAdapter,
    paint_plan: &mut SourceAddressPaintPlan,
    ui: &mut egui::Ui,
    strip: &mut SourceAddressStrip,
    history: bool,
    style: &SourceAddressRenderStyle,
    entries: &[EntryPresentation],
) -> Result<Vec<SourceAddressEvent>, EguiSourceAddressStripError> {
    let mut events = Vec::new();
    for (index, (visible, tooltip, accessibility)) in entries.iter().enumerate() {
        let button = Raster::raster_button(
            adapter,
            paint_plan,
            ui,
            visible,
            tooltip,
            strip.enabled(),
            style,
        )?;
        Interaction::publish_button_accessibility(
            ui,
            button.id,
            button.rect,
            accessibility,
            strip.enabled(),
        );
        if Interaction::activated(ui, &button) {
            let action = if history {
                SourceAddressAction::SelectHistory(index)
            } else {
                SourceAddressAction::SelectCandidate(index)
            };
            if let Some(event) = strip.apply_action(action) {
                events.push(event);
            }
        }
    }
    Ok(events)
}
