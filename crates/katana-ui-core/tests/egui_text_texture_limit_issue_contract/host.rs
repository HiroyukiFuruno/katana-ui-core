use super::*;

#[test]
fn long_text_scrolls_to_last_line_and_preserves_geometry_at_both_limits()
-> Result<(), Box<dyn std::error::Error>> {
    let source = (1..=240)
        .map(|line| format!("KUC texture limit row {line:03}"))
        .collect::<Vec<_>>()
        .join("\n");
    for limit in [4096, 2048] {
        let context = egui::Context::default();
        let mut adapter = EguiTextSurfaceAdapter::new(PlatformTextRasterConfig::default());
        let mut surface = TextSurface::new(TextSurfaceProps::new(
            TextArea::new("texture-limit-scroll").value(source.clone()),
            vec![UiTextSpan::plain(&source)],
            TextSurfaceViewport::new(0, 0, 960, 720),
        ));
        let (initial_sizes, initial_visible, _) =
            render(&context, &mut adapter, &mut surface, limit, Vec::new())?;
        assert!(!initial_sizes.is_empty());
        assert!(initial_visible, "initial tile must contain rendered pixels");
        assert_texture_limit(&initial_sizes, limit);
        let mut presentation = TextSurfacePresentation::from_props(surface.props());
        presentation.scroll_request = Some(TextSurfaceScrollRequest::new(
            TextSurfaceScrollRequestToken::new(format!("last-line-{limit}")),
            TextSurfaceScrollTarget::ByteOffset {
                byte_offset: source.len().saturating_sub(1),
            },
            TextSurfaceScrollAlignment::End,
        ));
        assert!(surface.synchronize_presentation(presentation));
        let (scrolled_sizes, _scrolled_visible, scrolled_frame) =
            render(&context, &mut adapter, &mut surface, limit, Vec::new())?;
        assert!(!scrolled_frame.visible_logical_rows.is_empty());
        if !scrolled_sizes.is_empty() {
            assert_texture_limit(&scrolled_sizes, limit);
        }
        let max_y = surface.state().scroll_bounds.expect("scroll bounds").max_y;
        assert!(surface.state().scroll_y >= max_y.saturating_sub(24));
        assert_eq!(surface.state().text_area.value, source);
        assert!(scrolled_frame.visible_logical_rows.contains(&239));
    }
    Ok(())
}

#[cfg(feature = "native-ime-evidence")]
impl katana_ui_core::egui::text_command_surface::KucRootEventBatchForwarder for HostForwarder {
    type Error = ();

    fn forward_root_event_batch(
        &mut self,
        _: katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
}

#[cfg(feature = "native-ime-evidence")]
pub(super) fn host_lease(
    revision: u64,
    presentation: &EguiTextCommandSurfacePresentation,
    selection: Rc<Cell<(usize, usize)>>,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"texture-limit-host-root".to_vec(),
        presentation.clone(),
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("host token");
    EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        move |context: KucRootEventBatchContext| {
            for event in context.text_events() {
                if let TextSurfaceEvent::SelectionChanged {
                    selection_start,
                    selection_end,
                } = event
                {
                    selection.set((*selection_start, *selection_end));
                }
            }
            Ok(None)
        },
    )
}

#[cfg(feature = "native-ime-evidence")]
pub(super) fn host_frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    limit: usize,
    events: Vec<egui::Event>,
) -> EguiTextCommandSurfaceHostRootFrame {
    let mut frame = None;
    let mut output = context.run_ui(
        egui::RawInput {
            max_texture_side: Some(limit),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 720.0),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                frame = Some(root.show(ui).expect("host root frame"));
            });
        },
    );
    output.textures_delta.clear();
    frame.expect("host frame")
}
