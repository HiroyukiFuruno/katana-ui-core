use crate::molecule::structured::{
    CloseableTab, CloseableTabClosePresentation, CloseableTabStrip, CloseableTabStripAction,
    CloseableTabStripEvent, CloseableTabStripIntent,
};
use egui::{Align, Layout};

pub(super) fn render_tab_list(
    ui: &mut egui::Ui,
    tabs: &[CloseableTab],
    strip: &mut CloseableTabStrip,
    rects: &mut Vec<(String, egui::Rect)>,
    #[cfg(test)] close_rects: &mut Vec<(String, egui::Rect)>,
    events: &mut Vec<CloseableTabStripEvent>,
) {
    for tab in tabs {
        render_tab(
            ui,
            tab,
            strip,
            rects,
            #[cfg(test)]
            close_rects,
            events,
        );
    }
}

pub(super) fn render_tab(
    ui: &mut egui::Ui,
    tab: &CloseableTab,
    strip: &mut CloseableTabStrip,
    rects: &mut Vec<(String, egui::Rect)>,
    #[cfg(test)] close_rects: &mut Vec<(String, egui::Rect)>,
    events: &mut Vec<CloseableTabStripEvent>,
) {
    let label = tab_label(tab);
    let close_presentation = close_presentation(tab);
    let (response, close_response) = ui
        .with_layout(Layout::left_to_right(Align::Center), |ui| {
            let response = render_tab_button(ui, tab, strip, label, events);
            let close_response =
                close_presentation.map(|presentation| render_close_button(ui, presentation));
            (response, close_response)
        })
        .inner;
    rects.push((tab.id.as_str().to_owned(), response.rect));
    apply_close_response(
        ui,
        tab,
        strip,
        close_response,
        #[cfg(test)]
        close_rects,
        events,
    );
}

fn tab_label(tab: &CloseableTab) -> egui::RichText {
    let mut label = egui::RichText::new(&tab.title);
    if tab.dirty {
        label = label.italics();
    }
    if tab.pinned {
        label = label.strong();
    }
    label
}

fn close_presentation(tab: &CloseableTab) -> Option<&CloseableTabClosePresentation> {
    tab.close_presentation
        .as_ref()
        .filter(|presentation| {
            tab.closeable && !tab.pinned && !presentation.visible_label.is_empty()
        })
        .map(Box::as_ref)
}

fn render_tab_button(
    ui: &mut egui::Ui,
    tab: &CloseableTab,
    strip: &mut CloseableTabStrip,
    label: egui::RichText,
    events: &mut Vec<CloseableTabStripEvent>,
) -> egui::Response {
    let response = ui
        .add(
            egui::Button::selectable(strip.state().active_tab_id.as_ref() == Some(&tab.id), label)
                .frame_when_inactive(true),
        )
        .on_hover_text(tab.tooltip.as_deref().unwrap_or(&tab.title));
    if response.clicked() || keyboard_activated(ui, &response) {
        events.extend(strip.apply_action(CloseableTabStripAction::SelectTab {
            tab_id: tab.id.clone(),
        }));
    }
    response
}

fn render_close_button(
    ui: &mut egui::Ui,
    presentation: &CloseableTabClosePresentation,
) -> egui::Response {
    let response = ui
        .button(presentation.visible_label.as_str())
        .on_hover_text(presentation.tooltip.as_str());
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(egui::accesskit::Role::Button);
        node.set_label(presentation.accessibility_label.as_str());
        node.add_action(egui::accesskit::Action::Click);
        if !response.enabled() {
            node.set_disabled();
        }
    });
    response
}

fn apply_close_response(
    ui: &egui::Ui,
    tab: &CloseableTab,
    strip: &mut CloseableTabStrip,
    close_response: Option<egui::Response>,
    #[cfg(test)] close_rects: &mut Vec<(String, egui::Rect)>,
    events: &mut Vec<CloseableTabStripEvent>,
) {
    let Some(response) = close_response else {
        return;
    };
    #[cfg(test)]
    close_rects.push((tab.id.as_str().to_owned(), response.rect));
    if !response.enabled() {
        return;
    }
    let accesskit_click = ui.input(|input| {
        input.has_accesskit_action_request(response.id, egui::accesskit::Action::Click)
    });
    if response.clicked() || accesskit_click || keyboard_activated(ui, &response) {
        events.extend(
            strip.apply_intent(CloseableTabStripIntent::RequestTabClose {
                tab_id: tab.id.clone(),
            }),
        );
    }
}

fn keyboard_activated(ui: &egui::Ui, response: &egui::Response) -> bool {
    response.enabled()
        && response.has_focus()
        && ui.input(|input| {
            input.key_pressed(egui::Key::Enter) || input.key_pressed(egui::Key::Space)
        })
}
