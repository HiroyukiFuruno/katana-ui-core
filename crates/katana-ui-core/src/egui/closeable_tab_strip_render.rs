use crate::molecule::structured::{CloseableTabStripAction, CloseableTabStripEvent};
use egui::{Align, Button, Layout};

use super::closeable_tab_strip_data::TabStripItems;
use super::closeable_tab_strip_tab::{render_tab, render_tab_list};

pub(super) struct RenderedCloseableTabStripLayout {
    pub(super) widget_rect: egui::Rect,
    pub(super) tab_rects: Vec<(String, egui::Rect)>,
    #[cfg(test)]
    pub(super) close_rects: Vec<(String, egui::Rect)>,
    pub(super) group_rects: Vec<(String, egui::Rect)>,
}

pub(super) fn render_tab_strip(
    ui: &mut egui::Ui,
    items: &TabStripItems,
    strip: &mut crate::molecule::structured::CloseableTabStrip,
    events: &mut Vec<CloseableTabStripEvent>,
) -> RenderedCloseableTabStripLayout {
    let mut tabs = Vec::new();
    #[cfg(test)]
    let mut close_rects = Vec::new();
    let mut groups = Vec::new();

    let widget_rect = render_root_contents(
        ui,
        items,
        strip,
        &mut tabs,
        #[cfg(test)]
        &mut close_rects,
        &mut groups,
        events,
    );

    RenderedCloseableTabStripLayout {
        widget_rect,
        tab_rects: tabs,
        #[cfg(test)]
        close_rects,
        group_rects: groups,
    }
}

fn render_root_contents(
    ui: &mut egui::Ui,
    items: &TabStripItems,
    strip: &mut crate::molecule::structured::CloseableTabStrip,
    tabs: &mut Vec<(String, egui::Rect)>,
    #[cfg(test)] close_rects: &mut Vec<(String, egui::Rect)>,
    groups: &mut Vec<(String, egui::Rect)>,
    events: &mut Vec<CloseableTabStripEvent>,
) -> egui::Rect {
    ui.scope(|ui| {
        ui.horizontal_wrapped(|ui| {
            render_tab_list(
                ui,
                &items.pinned_tabs,
                strip,
                tabs,
                #[cfg(test)]
                close_rects,
                events,
            );
            for group in &items.root_groups {
                render_group(
                    ui,
                    group,
                    items,
                    strip,
                    tabs,
                    #[cfg(test)]
                    close_rects,
                    groups,
                    events,
                );
            }
            render_tab_list(
                ui,
                &items.unknown_group_tabs,
                strip,
                tabs,
                #[cfg(test)]
                close_rects,
                events,
            );
            render_tab_list(
                ui,
                &items.ungrouped_tabs,
                strip,
                tabs,
                #[cfg(test)]
                close_rects,
                events,
            );
        });
    })
    .response
    .rect
}

fn render_group(
    ui: &mut egui::Ui,
    group: &crate::molecule::structured::CloseableTabGroup,
    items: &TabStripItems,
    strip: &mut crate::molecule::structured::CloseableTabStrip,
    tab_rects: &mut Vec<(String, egui::Rect)>,
    #[cfg(test)] close_rects: &mut Vec<(String, egui::Rect)>,
    group_rects: &mut Vec<(String, egui::Rect)>,
    events: &mut Vec<CloseableTabStripEvent>,
) {
    let rendered = ui.group(|ui| {
        let header =
            ui.add(Button::selectable(group.collapsed, &group.label).frame_when_inactive(true));
        if header.clicked()
            || header.has_focus()
                && ui.input(|input| {
                    input.key_pressed(egui::Key::Enter) || input.key_pressed(egui::Key::Space)
                })
        {
            events.extend(
                strip.apply_action(CloseableTabStripAction::ToggleGroupCollapse {
                    group_id: group.id.clone(),
                }),
            );
        }
        if !group.collapsed {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                for tab in items.tabs_for_group(&group.id).filter(|tab| !tab.pinned) {
                    render_tab(
                        ui,
                        tab,
                        strip,
                        tab_rects,
                        #[cfg(test)]
                        close_rects,
                        events,
                    );
                }
                for child in items.groups_for_parent(&group.id) {
                    render_group(
                        ui,
                        child,
                        items,
                        strip,
                        tab_rects,
                        #[cfg(test)]
                        close_rects,
                        group_rects,
                        events,
                    );
                }
            });
        }
    });
    group_rects.push((group.id.as_str().to_owned(), rendered.response.rect));
}
