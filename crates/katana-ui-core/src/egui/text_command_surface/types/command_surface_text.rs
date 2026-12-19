use super::{
    Arc, ContextMenuPaintStyle, ContextMenuRasterStyle, EguiCommandChromeAdapter,
    EguiDiagnosticsListAdapter, EguiStatusBarAdapter, EguiTextCommandSurfaceAdapter,
    EguiTextCommandSurfaceChild, EguiTextCommandSurfaceError, EguiTextCommandSurfaceOutput,
    EguiTextSurfaceAdapter, EguiTextSurfaceOutput, PlatformTextRasterConfig,
    PlatformTextRasterResources, Rc, RefCell, RootChildOutputs, TextCommandSurfaceStyle, UiRect,
    UiSvgRasterConfig,
};

impl EguiTextCommandSurfaceAdapter {
    pub fn with_text_raster_config(
        config: PlatformTextRasterConfig,
    ) -> Result<Self, EguiTextCommandSurfaceError> {
        Ok(Self::with_resources(PlatformTextRasterResources::new(
            config,
        )))
    }

    pub(crate) fn with_resources(text_raster_resources: PlatformTextRasterResources) -> Self {
        let catalog = text_raster_resources.catalog();
        let metrics = Rc::new(RefCell::new(
            crate::text_raster::PlatformTextMetricsFrame::new(),
        ));
        let text = EguiTextSurfaceAdapter::with_resources_and_metrics(
            &text_raster_resources,
            Rc::clone(&metrics),
        );
        let chrome = EguiCommandChromeAdapter::with_resources_and_metrics(
            &text_raster_resources,
            UiSvgRasterConfig::default(),
            Rc::clone(&metrics),
        );
        let source_address =
            crate::egui::source_address_strip::EguiSourceAddressStripAdapter::with_resources_and_metrics(
                "source-address",
                &text_raster_resources,
                Rc::clone(&metrics),
            );
        let status_bar =
            EguiStatusBarAdapter::with_resources("root-status-bar", &text_raster_resources);
        let diagnostics_list = EguiDiagnosticsListAdapter::with_resources(
            "root-diagnostics-list",
            &text_raster_resources,
        );
        let preview_painter = super::super::navigation_paint::NavigationPainter::with_resources(
            &text_raster_resources,
        );
        Self {
            text,
            chrome,
            catalog: Arc::clone(&catalog),
            text_raster_config: text_raster_resources.config().clone(),
            text_raster_resources,
            floating_selection: None,
            closed_selection: None,
            context_menu: None,
            context_target: None,
            context_menu_enabled_resolver: None,
            metrics: Rc::clone(&metrics),
            source_address,
            status_bar,
            diagnostics_list,
            preview_texture: None,
            preview_painter,
        }
    }
}

impl TextCommandSurfaceStyle {
    pub fn standard() -> Result<Self, EguiTextCommandSurfaceError> {
        Self::from_theme(&crate::theme::ThemeSnapshot::dark())
    }

    pub fn from_theme(
        theme: &crate::theme::ThemeSnapshot,
    ) -> Result<Self, EguiTextCommandSurfaceError> {
        super::super::text_command_surface_style_factory::from_theme(theme)
    }

    #[must_use]
    pub fn context_menu_raster_style(&self) -> ContextMenuRasterStyle {
        let icon = self.chrome_raster.icon_color;
        ContextMenuRasterStyle {
            font: self.chrome_raster.font.clone(),
            text_color_rgba: self.chrome_raster.text_color_rgba,
            icon_color_rgba: [icon.red, icon.green, icon.blue, icon.alpha],
            line_height_px: self.chrome_raster.line_height_px,
        }
    }

    #[must_use]
    pub const fn context_menu_paint_style(&self) -> ContextMenuPaintStyle {
        ContextMenuPaintStyle {
            background_rgba: self.chrome_paint.action_rgba,
            highlighted_rgba: self.chrome_paint.hovered_action_rgba,
            disabled_rgba: self.chrome_paint.disabled_action_rgba,
        }
    }
}

impl EguiTextCommandSurfaceOutput {
    /// 現在のプレビューの縦スクロール位置（論理ピクセル）。
    #[must_use]
    pub fn preview_scroll_offset(&self) -> Option<f32> {
        self.preview.as_ref().map(|preview| preview.scroll_offset)
    }

    #[must_use]
    pub fn preview_back_to_top_visible(&self) -> bool {
        self.preview
            .as_ref()
            .is_some_and(|preview| preview.back_to_top_visible)
    }

    pub(in super::super) fn from_root(
        root_bounds: UiRect,
        text: EguiTextSurfaceOutput,
        children: RootChildOutputs,
    ) -> Self {
        Self {
            selection_dialog: None,
            navigation_submissions: Vec::new(),
            root_bounds,
            text,
            toolbar: children.toolbar,
            floating: children.floating,
            search: children.search,
            context_menu: children.context_menu,
            source_address: children.source_address,
            tab_strip: None,
            status_bar: children.status_bar,
            diagnostics_list: children.diagnostics_list,
            preview: children.preview,
            accesskit_evidence: children.accesskit_evidence,
            accesskit_text_input_nodes: children.accesskit_text_input_nodes,
            artifact_order: children.ordered_artifacts,
        }
    }

    pub(in super::super) fn with_tab_strip(
        mut self,
        tab_strip: Option<super::super::tab_strip_retained::TabStripRootOutput>,
    ) -> Self {
        self.tab_strip = tab_strip;
        self
    }

    #[must_use]
    pub fn artifact_order(&self) -> &[EguiTextCommandSurfaceChild] {
        &self.artifact_order
    }
}
