use super::{
    EguiCommandChromeAdapter, EguiCommandChromeError, EguiTextCommandSurface,
    EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceError, EguiTextCommandSurfaceOutput,
    EguiTextSurfaceInputPolicy, EguiTextSurfaceOutput, FloatingCommandToolbarVisibility,
    OrderedKeyboardInput, Rect, RootChildOutputs, TextCommandSurfaceStyle, TextSurface, UiRect,
};

pub(in super::super) fn finish_root_output(
    root: UiRect,
    text: EguiTextSurfaceOutput,
    mut children: RootChildOutputs,
    tab_strip: Option<super::super::super::tab_strip_retained::TabStripRootOutput>,
) -> EguiTextCommandSurfaceOutput {
    children.ordered_artifacts = super::super::super::artifact::artifact_order_for_root(
        super::super::super::artifact::RootArtifactChildren {
            tab_strip: tab_strip.is_some(),
            tab_strip_overlay: tab_strip
                .as_ref()
                .is_some_and(|value| value.overlay_paint_plan.is_some()),
            source_address: children.source_address.is_some(),
            toolbar: children.toolbar.is_some(),
            toolbar_dropdown_open: children
                .toolbar
                .as_ref()
                .is_some_and(|value| value.record.dropdown.is_some()),
            search: children.search.is_some(),
            floating_open: children
                .floating
                .as_ref()
                .is_some_and(|value| value.artifact.is_some()),
            context_menu_open: children
                .context_menu
                .as_ref()
                .is_some_and(|value| value.artifact.is_some()),
            status_bar: children.status_bar.is_some(),
            diagnostics_list: children.diagnostics_list.is_some(),
            preview: children.preview.is_some(),
        },
    );
    EguiTextCommandSurfaceOutput::from_root(root, text, children).with_tab_strip(tab_strip)
}

impl EguiTextCommandSurfaceAdapter {
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        surface: &mut EguiTextCommandSurface,
        style: &TextCommandSurfaceStyle,
    ) -> Result<EguiTextCommandSurfaceOutput, EguiTextCommandSurfaceError> {
        self.show_with_tab_strip(ui, surface, style, None, None, None, None, None)
    }

    pub(in super::super) fn show_text_in(
        &mut self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        surface: &mut TextSurface,
        style: &TextCommandSurfaceStyle,
        context_menu_open: bool,
        suppress_enter: bool,
        ordered: Option<&mut dyn OrderedKeyboardInput>,
    ) -> Result<EguiTextSurfaceOutput, EguiTextCommandSurfaceError> {
        surface.use_adapter_measured_viewport();
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        let input_policy = document_input_policy(context_menu_open, suppress_enter);
        if context_menu_open {
            self.text
                .show_with_input_policy(
                    &mut child,
                    surface,
                    &style.text_raster,
                    &style.text_paint,
                    &input_policy,
                )
                .map_err(Into::into)
        } else if let Some(ordered) = ordered {
            self.text
                .show_with_ordered_input(
                    &mut child,
                    surface,
                    &style.text_raster,
                    &style.text_paint,
                    &input_policy,
                    ordered,
                )
                .map_err(Into::into)
        } else if suppress_enter {
            self.text
                .show_with_input_policy(
                    &mut child,
                    surface,
                    &style.text_raster,
                    &style.text_paint,
                    &input_policy,
                )
                .map_err(Into::into)
        } else {
            self.text
                .show(&mut child, surface, &style.text_raster, &style.text_paint)
                .map_err(Into::into)
        }
    }

    pub(in super::super) fn show_in<T>(
        &mut self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        render: impl FnOnce(
            &mut egui::Ui,
            &mut EguiCommandChromeAdapter,
        ) -> Result<T, EguiCommandChromeError>,
    ) -> Result<T, EguiTextCommandSurfaceError> {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        render(&mut child, &mut self.chrome).map_err(Into::into)
    }
}

pub(super) fn rect(value: UiRect) -> Rect {
    Rect::new(value.x, value.y, value.width, value.height)
}

pub(super) fn caret_toolbar_visible(
    surface: &EguiTextCommandSurface,
    selection: (usize, usize),
) -> bool {
    /* WHY: キャレット表示は明示指定かつ編集可能な本文のフォーカス中だけ許可する。 */
    selection.0 == selection.1
        && surface.text.state().text_area.focused
        && !surface.text.state().text_area.readonly
        && !surface.text.state().text_area.disabled
        && surface.floating_visibility_controlled
        && surface.floating_visibility == FloatingCommandToolbarVisibility::VisibleAtCaret
}

pub(super) fn document_input_policy(
    context_menu_open: bool,
    suppress_enter: bool,
) -> EguiTextSurfaceInputPolicy {
    let input_policy = if context_menu_open {
        EguiTextSurfaceInputPolicy::context_menu()
    } else {
        EguiTextSurfaceInputPolicy::default()
    };
    if suppress_enter {
        input_policy.suppress(crate::egui::text_surface::EguiTextSurfaceKey::Enter)
    } else {
        input_policy
    }
}
