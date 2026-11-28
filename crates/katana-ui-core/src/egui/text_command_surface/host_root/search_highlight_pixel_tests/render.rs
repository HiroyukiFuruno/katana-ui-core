use super::*;
use crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame;
pub(super) struct RenderEvidence;
impl RenderEvidence {
    pub(super) fn render_highlighted_root(
        style: &TextCommandSurfaceStyle,
    ) -> (
        EguiTextCommandSurfaceHostRootFrame,
        egui::FullOutput,
        SearchHighlightProjection,
    ) {
        let context = egui::Context::default();
        context.enable_accesskit();
        let mut root = root(style.clone());
        root.synchronize_selection_dialog(lease(1, "", vec![]))
            .unwrap();
        for _ in 0..SETTLE_FRAMES {
            Self::render_frame(&context, &mut root, vec![]);
        }
        Self::render_frame(&context, &mut root, vec![egui::Event::Text("検索".into())]);
        let logical = HIGHLIGHT_LOGICAL_RANGES;
        let projected = SearchHighlightProjection::new("⭐️", &logical).unwrap();
        let row = SearchResultRow {
            target: target(2),
            label: "結果".into(),
            auxiliary_label: None,
            snippet: Some("⭐️".into()),
            highlights: projected.display_ranges().to_vec(),
            disabled: false,
        };
        root.synchronize_selection_dialog(lease(2, "検索", vec![row]))
            .unwrap();
        for _ in 0..SETTLE_FRAMES {
            Self::render_frame(&context, &mut root, vec![]);
        }
        let (frame, full) = Self::render_frame(&context, &mut root, vec![]);
        (frame, full, projected)
    }
    fn render_frame(
        context: &egui::Context,
        root: &mut EguiTextCommandSurfaceHostRoot,
        events: Vec<egui::Event>,
    ) -> (EguiTextCommandSurfaceHostRootFrame, egui::FullOutput) {
        let mut output = None;
        let mut full = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(WIDTH as f32, HEIGHT as f32),
                )),
                events,
                ..Default::default()
            },
            |ui| output = Some(root.show(ui).unwrap()),
        );
        full.textures_delta.clear();
        (output.unwrap(), full)
    }
}
