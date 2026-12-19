use super::navigation_paint::{NavigationPainter, ui_rect};

use super::navigation_projection::{
    BreadcrumbProjectionLease, NavigationEntry, NavigationSubmission,
};

use super::types::TextCommandSurfaceStyle;

use crate::egui::text_surface::TextSurfacePaintPlan;

pub(super) const BREADCRUMB_HEIGHT: f32 = 30.0;

const MENU_WIDTH: f32 = 220.0;

const CRUMB_WIDTH: f32 = 140.0;

#[derive(Clone, Copy)]
enum MenuPlacement {
    Below,
    Submenu,
}

pub(super) struct BreadcrumbOutput {
    pub(super) plan: TextSurfacePaintPlan,
    pub(super) submissions: Vec<NavigationSubmission>,
}

fn entry_control(
    ui: &mut egui::Ui,
    painter: &mut NavigationPainter,
    plan: &mut TextSurfacePaintPlan,
    bounds: egui::Rect,
    entry: &NavigationEntry,
    path: &[String],
    generation: u64,
    style: &TextCommandSurfaceStyle,
) -> Result<bool, String> {
    let entry_enabled = entry.target.is_some() || !entry.children.is_empty();
    let id = ui.make_persistent_id(("kuc.breadcrumb", generation, path));
    let response = ui.interact(
        bounds,
        id,
        if entry_enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let enabled = entry_enabled && response.enabled();
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            if enabled {
                egui::Role::Button
            } else {
                egui::Role::Label
            },
            enabled,
            &entry.accessibility_label,
        )
    });
    let keyboard = enabled
        && response.has_focus()
        && ui.input_mut(|input| {
            input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                || input.consume_key(egui::Modifiers::NONE, egui::Key::Space)
                || input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight)
        });
    let accessible = enabled
        && ui.input(|input| input.has_accesskit_action_request(id, egui::accesskit::Action::Click));
    painter.label(ui, plan, bounds, &entry.label, style)?;
    Ok(enabled && (response.clicked() || keyboard || accessible))
}

fn render_crumbs(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    lease: &mut BreadcrumbProjectionLease,
    style: &TextCommandSurfaceStyle,
    output: &mut BreadcrumbOutput,
    active_bounds: &mut Vec<egui::Rect>,
) -> Result<(), String> {
    let mut x = rect.left();
    let entries = lease.entries.clone();
    for entry in &entries {
        let bounds = egui::Rect::from_min_size(
            egui::pos2(x, rect.top()),
            egui::vec2(
                CRUMB_WIDTH.min((rect.right() - x).max(0.0)),
                BREADCRUMB_HEIGHT,
            ),
        );
        if bounds.width() <= 0.0 {
            break;
        }
        let path = vec![entry.key.clone()];
        if entry_control(
            ui,
            &mut lease.painter,
            &mut output.plan,
            bounds,
            entry,
            &path,
            lease.identity,
            style,
        )? {
            activate_crumb(lease, entry, &path, output);
        }
        if lease.open_path.first() == Some(&entry.key) {
            show_menu(
                ui,
                lease,
                output,
                active_bounds,
                &entry.clone(),
                path,
                bounds,
                MenuPlacement::Below,
                style,
            )?;
        }
        x += CRUMB_WIDTH;
    }
    Ok(())
}

fn activate_crumb(
    lease: &mut BreadcrumbProjectionLease,
    entry: &NavigationEntry,
    path: &[String],
    output: &mut BreadcrumbOutput,
) {
    if entry.children.is_empty() {
        if let Some(target) = &entry.target {
            output.submissions.push(lease.port.submit(target.clone()));
        }
        lease.open_path.clear();
    } else if lease.open_path == path {
        lease.open_path.clear();
    } else {
        lease.open_path = path.to_vec();
    }
}

#[cfg(test)]
#[path = "breadcrumb_render_tests.rs"]
mod tests;

#[path = "breadcrumb_render/show_menu.rs"]
mod show_menu;
#[cfg(test)]
use show_menu::menu_bounds;
pub(super) use show_menu::show;
use show_menu::show_menu;
