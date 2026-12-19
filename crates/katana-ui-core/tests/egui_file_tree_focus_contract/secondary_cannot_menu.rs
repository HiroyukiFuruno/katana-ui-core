use super::*;

#[test]
fn disabled_secondary_pointer_cannot_retain_a_menu_for_later_keyboard_dispatch()
-> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiFileTreeAdapter::new("file-tree-disabled-secondary")
        .map_err(|error| error.to_string())?;
    let options = two_row_options();

    let point = tree_row_point(&context, &mut adapter, &options)?;
    secondary_gesture(&context, &mut adapter, &options, point, true)?;
    let (following, _, _) = frame(
        &context,
        &mut adapter,
        &options,
        vec![pressed_key(egui::Key::Enter)],
        false,
        false,
    )?;
    assert!(
        following.events.is_empty(),
        "a disabled secondary gesture must not retain an opened menu"
    );
    Ok(())
}

#[test]
fn clipped_out_secondary_pointer_cannot_open_a_file_tree_menu() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiFileTreeAdapter::new("file-tree-clipped-secondary")
        .map_err(|error| error.to_string())?;
    let options = two_row_options();
    let point = tree_row_point(&context, &mut adapter, &options)?;

    clipped_secondary_gesture(&context, &mut adapter, &options, point)?;
    assert_no_retained_menu(&context, &mut adapter, &options, "a clipped-out row")
}

#[test]
fn foreground_owned_secondary_pointer_cannot_open_a_file_tree_menu() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiFileTreeAdapter::new("file-tree-foreground-secondary")
        .map_err(|error| error.to_string())?;
    let options = two_row_options();
    let point = tree_row_point(&context, &mut adapter, &options)?;

    foreground_secondary_gesture(&context, &mut adapter, &options, point)?;
    assert_no_retained_menu(&context, &mut adapter, &options, "a foreground-owned row")
}

pub(super) fn secondary_gesture(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    point: egui::Pos2,
    disabled: bool,
) -> Result<(), String> {
    for pressed in [true, false] {
        let events = pointer_button(point, egui::PointerButton::Secondary, pressed);
        if disabled {
            let _ = disabled_frame(context, adapter, options, events)?;
        } else {
            let _ = frame(context, adapter, options, events, false, false)?;
        }
    }
    Ok(())
}

pub(super) fn clipped_secondary_gesture(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    point: egui::Pos2,
) -> Result<(), String> {
    for pressed in [true, false] {
        let _ = clipped_frame(
            context,
            adapter,
            options,
            pointer_button(point, egui::PointerButton::Secondary, pressed),
        )?;
    }
    Ok(())
}

pub(super) fn foreground_secondary_gesture(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    point: egui::Pos2,
) -> Result<(), String> {
    let _ = foreground_frame(context, adapter, options, Vec::new(), point)?;
    let _ = foreground_frame(context, adapter, options, Vec::new(), point)?;
    if context.layer_id_at(point) != Some(foreground_layer_id()) {
        return Err("the foreground control did not own the pointer coordinate".to_owned());
    }
    for pressed in [true, false] {
        let _ = foreground_frame(
            context,
            adapter,
            options,
            pointer_button(point, egui::PointerButton::Secondary, pressed),
            point,
        )?;
    }
    Ok(())
}

pub(super) fn frame(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    events: Vec<egui::Event>,
    show_other_control: bool,
    request_other_focus: bool,
) -> Result<(EguiFileTreeOutput, Option<egui::Id>, egui::Pos2), String> {
    let mut output = Err("the FileTree frame did not run".to_owned());
    let mut other_control_id = None;
    let mut tree_origin = None;
    let mut full_output = context.run_ui(raw_input(events), |ui| {
        if show_other_control {
            let other_control = ui.add(egui::Button::new("separate focus owner"));
            other_control_id = Some(other_control.id);
            if request_other_focus {
                other_control.request_focus();
            }
        }
        tree_origin = Some(ui.cursor().left_top());
        output = adapter.show(ui, options).map_err(|error| error.to_string());
    });
    full_output.textures_delta.clear();
    let tree_origin = tree_origin.ok_or_else(|| "the FileTree frame did not run".to_owned())?;
    Ok((output?, other_control_id, tree_origin))
}

pub(super) fn clipped_frame(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    events: Vec<egui::Event>,
) -> Result<EguiFileTreeOutput, String> {
    let mut output = Err("the clipped FileTree frame did not run".to_owned());
    let mut full_output = context.run_ui(raw_input(events), |ui| {
        ui.set_clip_rect(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            CLIPPED_VIEWPORT_SIZE,
        ));
        output = adapter.show(ui, options).map_err(|error| error.to_string());
    });
    full_output.textures_delta.clear();
    output
}

pub(super) fn pressed_key(key: egui::Key) -> egui::Event {
    pressed_key_with_modifiers(key, egui::Modifiers::NONE)
}
