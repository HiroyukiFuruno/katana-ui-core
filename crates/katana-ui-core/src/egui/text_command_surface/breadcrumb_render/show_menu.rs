use super::{
    BREADCRUMB_HEIGHT, BreadcrumbOutput, BreadcrumbProjectionLease, MENU_WIDTH, MenuPlacement,
    NavigationEntry, NavigationPainter, TextCommandSurfaceStyle, TextSurfacePaintPlan,
    entry_control, render_crumbs, ui_rect,
};

pub(in super::super) fn show(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    lease: &mut BreadcrumbProjectionLease,
    style: &TextCommandSurfaceStyle,
) -> Result<BreadcrumbOutput, String> {
    let mut output = BreadcrumbOutput {
        plan: TextSurfacePaintPlan {
            surface_bounds: ui_rect(ui.max_rect()),
            viewport_bounds: ui_rect(ui.max_rect()),
            operations: Vec::new(),
        },
        submissions: Vec::new(),
    };
    let mut active_bounds = vec![rect];
    render_crumbs(ui, rect, lease, style, &mut output, &mut active_bounds)?;
    let escape = !lease.open_path.is_empty()
        && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
    let outside = ui.input(|input| {
        input.pointer.primary_pressed()
            && input
                .pointer
                .interact_pos()
                .is_some_and(|point| !active_bounds.iter().any(|bounds| bounds.contains(point)))
    });
    if escape || outside {
        lease.open_path.clear();
    }
    Ok(output)
}

pub(super) fn show_menu(
    ui: &mut egui::Ui,
    lease: &mut BreadcrumbProjectionLease,
    output: &mut BreadcrumbOutput,
    active_bounds: &mut Vec<egui::Rect>,
    parent: &NavigationEntry,
    path: Vec<String>,
    anchor: egui::Rect,
    placement: MenuPlacement,
    style: &TextCommandSurfaceStyle,
) -> Result<(), String> {
    let menu = menu_bounds(ui.max_rect(), parent.children.len(), anchor, placement);
    active_bounds.push(menu);
    NavigationPainter::background(ui, &mut output.plan, menu, style.text_paint.background_rgba);
    for (index, entry) in parent.children.iter().enumerate() {
        let bounds = egui::Rect::from_min_size(
            menu.min + egui::vec2(0.0, index as f32 * BREADCRUMB_HEIGHT),
            egui::vec2(menu.width(), BREADCRUMB_HEIGHT),
        );
        let mut child_path = path.clone();
        child_path.push(entry.key.clone());
        if entry_control(
            ui,
            &mut lease.painter,
            &mut output.plan,
            bounds,
            entry,
            &child_path,
            lease.identity,
            style,
        )? {
            if entry.children.is_empty() {
                if let Some(target) = &entry.target {
                    output.submissions.push(lease.port.submit(target.clone()));
                }
                lease.open_path.clear();
            } else {
                lease.open_path = child_path.clone();
            }
        }
        if lease.open_path.starts_with(&child_path) {
            show_menu(
                ui,
                lease,
                output,
                active_bounds,
                entry,
                child_path,
                bounds,
                MenuPlacement::Submenu,
                style,
            )?;
        }
    }
    Ok(())
}

pub(super) fn menu_bounds(
    viewport: egui::Rect,
    item_count: usize,
    anchor: egui::Rect,
    placement: MenuPlacement,
) -> egui::Rect {
    let size = egui::vec2(
        MENU_WIDTH.min(viewport.width().max(0.0)),
        (BREADCRUMB_HEIGHT * item_count as f32).min(viewport.height().max(0.0)),
    );
    let desired = match placement {
        MenuPlacement::Below => egui::pos2(anchor.left(), anchor.bottom()),
        MenuPlacement::Submenu => {
            let right = anchor.right();
            let left = anchor.left() - size.x;
            if right + size.x <= viewport.right() || left < viewport.left() {
                egui::pos2(right, anchor.top())
            } else {
                egui::pos2(left, anchor.top())
            }
        }
    };
    let max_x = (viewport.right() - size.x).max(viewport.left());
    let max_y = (viewport.bottom() - size.y).max(viewport.top());
    egui::Rect::from_min_size(
        egui::pos2(
            desired.x.clamp(viewport.left(), max_x),
            desired.y.clamp(viewport.top(), max_y),
        ),
        size,
    )
}
