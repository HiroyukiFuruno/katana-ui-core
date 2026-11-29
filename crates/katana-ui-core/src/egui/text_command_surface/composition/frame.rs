//! Child mounting and output accumulation during one composition pass.
use super::super::{
    EditorViewportProjectionLease,
    tab_strip_retained::{TabStripRetainedState, TabStripRootOutput},
};
use super::layout::{CompositionLayout, CompositionPresence};
use super::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceError,
    EguiTextCommandSurfaceOutput, RootChildOutputs, TextCommandSurfaceStyle,
};
use crate::egui::text_surface::{EguiTextSurfaceOutput, OrderedKeyboardInput};
use crate::molecule::{DiagnosticsList, StatusBar};
use crate::text_surface::TextSurfaceEvent;

pub(super) struct CompositionMounts<'a> {
    pub tab_strip: Option<&'a mut TabStripRetainedState>,
    pub status_bar: Option<&'a mut StatusBar>,
    pub diagnostics_list: Option<&'a mut DiagnosticsList>,
    pub editor_viewport: Option<&'a mut EditorViewportProjectionLease>,
}
pub(super) struct CompositionFrame<'a> {
    layout: CompositionLayout,
    mounts: CompositionMounts<'a>,
    text_rect: egui::Rect,
    preview_rect: Option<(egui::Rect, &'a mut EditorViewportProjectionLease)>,
    tab_strip: Option<TabStripRootOutput>,
    children: RootChildOutputs,
}
impl<'a> CompositionFrame<'a> {
    pub fn begin(
        adapter: &mut EguiTextCommandSurfaceAdapter,
        ui: &mut egui::Ui,
        surface: &EguiTextCommandSurface,
        style: &TextCommandSurfaceStyle,
        mut mounts: CompositionMounts<'a>,
    ) -> Result<Self, EguiTextCommandSurfaceError> {
        validate_mounts(surface)?;
        super::super::accesskit_evidence::begin_frame(ui.ctx());
        super::begin_metrics_frame(adapter, ui.ctx().pixels_per_point())?;
        let layout = adapter.measure_composition(
            ui,
            surface,
            style,
            CompositionPresence {
                tab_strip: mounts.tab_strip.is_some(),
                status_bar: mounts.status_bar.is_some(),
                diagnostics_list: mounts.diagnostics_list.is_some(),
            },
        )?;
        let (text_rect, preview_rect) = if let Some(viewport) = mounts.editor_viewport.take() {
            let split =
                super::super::editor_viewport_render::layout(ui, layout.body_rect, viewport);
            (split.document, Some((split.preview, viewport)))
        } else {
            (layout.body_rect, None)
        };
        Ok(Self {
            layout,
            mounts,
            text_rect,
            preview_rect,
            tab_strip: None,
            children: empty_children(),
        })
    }

    pub fn header(
        &mut self,
        adapter: &mut EguiTextCommandSurfaceAdapter,
        ui: &mut egui::Ui,
        surface: &mut EguiTextCommandSurface,
        style: &TextCommandSurfaceStyle,
    ) -> Result<(), EguiTextCommandSurfaceError> {
        self.tab_strip = self
            .mounts
            .tab_strip
            .take()
            .map(|state| {
                let mut child =
                    ui.new_child(egui::UiBuilder::new().max_rect(self.layout.tab_strip_rect));
                state.show(&mut child)
            })
            .transpose()?;
        self.children.source_address = surface
            .source_address
            .as_mut()
            .map(|strip| {
                let mut child =
                    ui.new_child(egui::UiBuilder::new().max_rect(self.layout.source_address_rect));
                let output = adapter.source_address.show(&mut child, strip)?;
                let paint_plan = adapter.source_address.required_paint_plan()?;
                Ok::<_, EguiTextCommandSurfaceError>(super::super::types::SourceAddressRootOutput {
                    output,
                    paint_plan,
                })
            })
            .transpose()?;
        self.children.toolbar = surface
            .toolbar
            .as_mut()
            .map(|toolbar| {
                adapter.show_in(ui, self.layout.toolbar_rect, |child, chrome| {
                    chrome.show_toolbar(child, toolbar, &style.chrome_raster, &style.chrome_paint)
                })
            })
            .transpose()?;
        Ok(())
    }

    pub fn body(
        &mut self,
        adapter: &mut EguiTextCommandSurfaceAdapter,
        ui: &mut egui::Ui,
        surface: &mut EguiTextCommandSurface,
        style: &TextCommandSurfaceStyle,
        ordered: Option<&mut dyn OrderedKeyboardInput>,
    ) -> Result<EguiTextSurfaceOutput, EguiTextCommandSurfaceError> {
        self.consume_preview_scroll(ui);
        let (search, suppress_enter) = adapter.show_search_before_document(
            ui,
            surface,
            style,
            self.layout.search_rect,
            self.layout.search_visible,
        )?;
        self.children.search = search;
        adapter
            .text
            .set_pointer_exclusion_bounds(adapter.chrome.floating_pointer_exclusions().to_vec());
        let context_menu_open = adapter
            .context_menu
            .as_ref()
            .is_some_and(crate::egui::context_menu::EguiContextMenuAdapter::is_open);
        let text = adapter.show_text_in(
            ui,
            self.text_rect,
            &mut surface.text,
            style,
            context_menu_open,
            suppress_enter,
            ordered,
        )?;
        if text
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::SelectionChanged { .. }))
        {
            adapter.closed_selection = None;
        }
        Ok(text)
    }

    fn consume_preview_scroll(&self, ui: &egui::Ui) {
        let pointer_over_preview = self
            .preview_rect
            .as_ref()
            .is_some_and(|(rect, _)| ui.is_enabled() && ui.rect_contains_pointer(*rect));
        if pointer_over_preview {
            ui.input_mut(|input| input.smooth_scroll_delta = egui::Vec2::ZERO);
        }
    }

    pub fn footer(
        &mut self,
        adapter: &mut EguiTextCommandSurfaceAdapter,
        ui: &mut egui::Ui,
        style: &TextCommandSurfaceStyle,
    ) -> Result<(), EguiTextCommandSurfaceError> {
        self.children.preview = self
            .preview_rect
            .take()
            .map(|(rect, viewport)| {
                super::super::editor_viewport_render::render_preview(
                    ui,
                    rect,
                    viewport,
                    &mut adapter.preview_texture,
                    &mut adapter.preview_painter,
                    style,
                    style.text_paint.background_rgba,
                )
                .map_err(EguiTextCommandSurfaceError::Preview)
            })
            .transpose()?;
        self.children.diagnostics_list = self
            .mounts
            .diagnostics_list
            .take()
            .map(|diagnostics| {
                let mut child =
                    ui.new_child(egui::UiBuilder::new().max_rect(self.layout.diagnostics_rect));
                adapter.diagnostics_list.show(&mut child, diagnostics)
            })
            .transpose()?;
        self.children.status_bar = self
            .mounts
            .status_bar
            .take()
            .map(|status| {
                let mut child =
                    ui.new_child(egui::UiBuilder::new().max_rect(self.layout.status_rect));
                adapter.status_bar.show(&mut child, status)
            })
            .transpose()?;
        Ok(())
    }

    pub fn overlays(
        &mut self,
        adapter: &mut EguiTextCommandSurfaceAdapter,
        ui: &mut egui::Ui,
        surface: &mut EguiTextCommandSurface,
        text: &EguiTextSurfaceOutput,
        style: &TextCommandSurfaceStyle,
    ) -> Result<(), EguiTextCommandSurfaceError> {
        let (floating, context_menu) = adapter.show_overlays(ui, surface, text, style)?;
        self.children.floating = floating;
        self.children.context_menu = context_menu;
        Ok(())
    }

    pub fn finish(
        mut self,
        ui: &mut egui::Ui,
        text: EguiTextSurfaceOutput,
    ) -> EguiTextCommandSurfaceOutput {
        ui.allocate_rect(self.layout.root, egui::Sense::hover());
        let accesskit = super::super::accesskit_evidence::finish_frame(ui.ctx());
        self.children.accesskit_evidence = accesskit.entries;
        self.children.accesskit_text_input_nodes = accesskit.text_input_nodes;
        super::helpers::finish_root_output(
            super::ui_rect(self.layout.root),
            text,
            self.children,
            self.tab_strip,
        )
    }
}

fn empty_children() -> RootChildOutputs {
    RootChildOutputs {
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
        source_address: None,
        accesskit_evidence: Vec::new(),
        accesskit_text_input_nodes: Vec::new(),
        ordered_artifacts: Vec::new(),
        status_bar: None,
        diagnostics_list: None,
        preview: None,
    }
}
fn validate_mounts(surface: &EguiTextCommandSurface) -> Result<(), EguiTextCommandSurfaceError> {
    if let (Some(primary), Some(floating)) = (
        surface.primary_command_family(),
        surface.floating_command_family(),
    ) && primary == floating
    {
        return Err(EguiTextCommandSurfaceError::DuplicateCommandFamilyMount {
            family: primary.clone(),
        });
    }
    Ok(())
}
