use super::*;

#[test]
fn actual_egui_surface_uses_kuc_raster_texture_and_one_frame_record() {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = surface();
    let mut render_result = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            render_result = Some(adapter.show(ui, &mut surface, &raster_style(), &paint_style()));
        },
    );

    assert!(render_result.is_some());
    let Some(render_result) = render_result else {
        return;
    };
    assert!(render_result.is_ok());
    let Ok(rendered) = render_result else {
        return;
    };
    assert!(!full_output.textures_delta.set.is_empty());
    full_output.textures_delta.clear();
    assert_eq!(
        vec![
            EguiTextSurfaceDrawLayer::Background,
            EguiTextSurfaceDrawLayer::Gutter,
            EguiTextSurfaceDrawLayer::Selection,
            EguiTextSurfaceDrawLayer::Preedit,
            EguiTextSurfaceDrawLayer::Annotation,
            EguiTextSurfaceDrawLayer::TextTexture,
            EguiTextSurfaceDrawLayer::Caret,
        ],
        rendered.record.layers
    );
    assert_eq!(
        rendered.record.frame.layout_identity,
        rendered.record.raster_identity
    );
    assert_eq!(1, rendered.record.frame.gutter.len());
    assert_eq!("active-line", rendered.record.frame.gutter[0].visual_role);
    let gutter_bounds = rendered.record.frame.gutter[0].bounds;
    let active_line_background = egui::Color32::from_rgba_unmultiplied(48, 64, 88, 255);
    assert!(full_output.shapes.iter().any(|clipped| {
        matches!(
            &clipped.shape,
            egui::epaint::Shape::Rect(shape)
                if shape.rect
                    == egui::Rect::from_min_size(
                        egui::pos2(gutter_bounds.x as f32, gutter_bounds.y as f32),
                        egui::vec2(gutter_bounds.width as f32, gutter_bounds.height as f32),
                    )
                    && shape.fill == active_line_background
        )
    }));
    assert!(rendered.record.texture_bounds.width > 0);
    assert!(rendered.record.texture_bounds.height > 0);
    assert!(rendered.record.frame.accessibility.root.selection.is_some());
    assert_eq!(rendered.record, rendered.artifact.record);
    assert_eq!(
        rendered.record.frame.surface_bounds,
        rendered.artifact.paint_plan.surface_bounds
    );
    assert_eq!(
        rendered.record.frame.viewport_bounds,
        rendered.artifact.paint_plan.viewport_bounds
    );
    assert_eq!(64, rendered.artifact.frame_record_hash.len());
    assert_eq!(64, rendered.artifact.paint_plan_hash.len());
    let keyboard_target = rendered.keyboard_context_target();
    assert_eq!(
        rendered.record.frame.selection.range,
        keyboard_target.selection()
    );
    assert_eq!(
        rendered.record.frame.viewport_bounds,
        keyboard_target.viewport_bounds()
    );
    let text_texture = rendered
        .artifact
        .paint_plan
        .operations
        .iter()
        .find_map(|operation| match (&operation.layer, &operation.kind) {
            (
                EguiTextSurfaceDrawLayer::TextTexture,
                TextSurfacePaintOperationKind::Texture { texture, .. },
            ) => Some(texture),
            _ => None,
        })
        .expect("the artifact paint plan did not contain the text raster texture");
    assert_eq!(rendered.record.raster_identity, text_texture.identity);
    assert_eq!(
        usize::try_from(text_texture.width)
            .unwrap_or_default()
            .saturating_mul(usize::try_from(text_texture.height).unwrap_or_default())
            .saturating_mul(4),
        text_texture.rgba_pixels.len()
    );
}

#[test]
fn actual_accesskit_root_reports_focus_and_readonly_state() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = readonly_surface();
    let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));
    let mut render_result = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            render_result = Some(adapter.show(ui, &mut surface, &raster_style(), &paint_style()));
        },
    );
    full_output.textures_delta.clear();

    assert!(render_result.is_some());
    let Some(render_result) = render_result else {
        return;
    };
    assert!(render_result.is_ok());
    let Some(update) = full_output.platform_output.accesskit_update else {
        panic!("the enabled egui context did not emit an AccessKit tree update");
    };
    let root = update
        .nodes
        .iter()
        .find(|(_, node)| node.role() == egui::accesskit::Role::MultilineTextInput);
    assert!(root.is_some());
    let Some((root_id, root)) = root else {
        return;
    };
    assert!(root.is_read_only());
    assert_eq!(*root_id, update.focus);
}
