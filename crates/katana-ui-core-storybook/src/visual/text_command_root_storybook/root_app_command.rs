use super::{
    ContextMenuItemKind, ContextMenuPresentation, ContextMenuPresentationItem,
    EguiTextCommandSurfaceFloatingPresentation, EguiTextCommandSurfaceHostProjectionEncoder,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootFactory, EguiTextCommandSurfaceSearchPresentation, FRAME_HEIGHT,
    FRAME_WIDTH, FULL_ROOT_FRAME_COUNT, FullRootArtifactError, PAGE, Path, ROOT_IDENTITY,
    STRICT_HARNESS_CONTRACT, SearchNavigationFocusScope, TextCommandRootStorybookApp,
    TextCommandSurfaceStyle, WINDOW_TITLE, artifact, chrome_paint_style, chrome_raster_style,
    chrome_search_style, egui, floating_toolbar_presentation, model, search_presentation,
    text_paint_style, text_presentation, text_raster_style, toolbar_presentation,
};

pub(in super::super) fn handles_page(page: &str) -> bool {
    let _ = STRICT_HARNESS_CONTRACT;
    page == PAGE
}

pub(in super::super) fn open_window(frames: usize) -> Result<(), eframe::Error> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(egui::vec2(FRAME_WIDTH, FRAME_HEIGHT)),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        WINDOW_TITLE,
        native_options,
        Box::new(move |_| Ok(Box::new(TextCommandRootStorybookApp::new(frames)?))),
    )
}

pub(in super::super) fn write_artifact(output_dir: &Path) -> Result<(), FullRootArtifactError> {
    artifact::write_artifact(output_dir)
}

pub(super) fn validate_full_root_frame_count(
    sequence: &model::FullRootSequence,
) -> Result<(), FullRootArtifactError> {
    if sequence.steps.len() < FULL_ROOT_FRAME_COUNT {
        return Err(FullRootArtifactError::Contract(format!(
            "full-root trace must contain at least {FULL_ROOT_FRAME_COUNT} steps"
        )));
    }
    Ok(())
}

impl TextCommandRootStorybookApp {
    pub(super) fn new(frames: usize) -> Result<Self, FullRootArtifactError> {
        Ok(Self {
            root: build_root()?,
            frames_remaining: (frames > 0).then_some(frames),
        })
    }
}

impl eframe::App for TextCommandRootStorybookApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let _ = self.root.show(ui);
        let Some(remaining) = self.frames_remaining.as_mut() else {
            return;
        };
        *remaining = remaining.saturating_sub(1);
        if *remaining == 0 {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

pub(super) fn build_root() -> Result<EguiTextCommandSurfaceHostRoot, FullRootArtifactError> {
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: Some(ROOT_IDENTITY.into()),
        text: text_presentation(),
        toolbar: Some(toolbar_presentation()),
        floating: Some(EguiTextCommandSurfaceFloatingPresentation {
            toolbar: floating_toolbar_presentation(),
            visibility:
                katana_ui_core::molecule::command_chrome::FloatingCommandToolbarVisibility::Visible,
        }),
        search: Some(EguiTextCommandSurfaceSearchPresentation {
            state_id: "storybook.command-chrome.search".into(),
            query_focus_request: None,
            navigation_focus_scope: SearchNavigationFocusScope::QueryFocused,
            label: "検索と置換".to_string(),
            value: search_presentation(),
        }),
        context_menu: Some(context_menu_fixture()),
    };
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        ROOT_IDENTITY.as_bytes().to_vec(),
        presentation,
        style(),
    );
    let token = token?;
    Ok(EguiTextCommandSurfaceRootFactory::new().retain(token)?)
}

pub(super) fn style() -> TextCommandSurfaceStyle {
    TextCommandSurfaceStyle {
        text_raster: text_raster_style(),
        text_paint: text_paint_style(),
        chrome_raster: chrome_raster_style(),
        chrome_paint: chrome_paint_style(),
        search: chrome_search_style(),
    }
}

pub(super) fn context_menu_fixture() -> ContextMenuPresentation {
    let mut format = ContextMenuPresentationItem::action("format", "整形 ⭐️");
    format.kind = ContextMenuItemKind::Submenu;
    format = format
        .child(ContextMenuPresentationItem::action(
            "format-markdown",
            "Markdown",
        ))
        .child(ContextMenuPresentationItem::action(
            "format-plain",
            "プレーンテキスト",
        ));
    ContextMenuPresentation {
        visible: true,
        items: vec![
            ContextMenuPresentationItem::action("save", "保存"),
            format,
            ContextMenuPresentationItem::action("copy", "コピー"),
            ContextMenuPresentationItem::action("paste", "貼り付け"),
            ContextMenuPresentationItem::action("diagnostic", "診断を表示 ⭐️"),
        ],
    }
}

pub(super) fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

pub(super) fn pointer_button(
    position: egui::Pos2,
    button: egui::PointerButton,
    pressed: bool,
) -> egui::Event {
    egui::Event::PointerButton {
        pos: position,
        button,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}
