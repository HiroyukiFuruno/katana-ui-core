use super::retained_lifecycle_presentation::LifecyclePresentation;
use super::{
    CommandChromeSearchEvent, KucOpaqueHostEffectBatch, KucRootEventBatchContext,
    ROOT_EVENT_FRAME_HEIGHT, ROOT_EVENT_FRAME_WIDTH, ROOT_EVENT_INPUT_X, ROOT_EVENT_INPUT_Y,
};
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceCommandFamilyProjection, EguiTextCommandSurfaceHostProjectionEncoder,
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfaceHostRootFrame, EguiTextCommandSurfaceRootFactory,
    TextCommandSurfaceStyle,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

pub(super) struct RetainedSearchFixture {
    root: EguiTextCommandSurfaceHostRoot,
    context: egui::Context,
    pub(super) router_seen_query: Rc<RefCell<Option<String>>>,
    pub(super) host_mutations: Rc<Cell<usize>>,
}
impl RetainedSearchFixture {
    pub(super) fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let presentation = LifecyclePresentation::root();
        let token = EguiTextCommandSurfaceHostProjectionEncoder::token_with_command_families(
            1,
            b"root-lifecycle-target".to_vec(),
            presentation,
            TextCommandSurfaceStyle::standard()?,
            EguiTextCommandSurfaceCommandFamilyProjection::new(None, None),
        )?;

        let router_seen_query = Rc::new(RefCell::new(None::<String>));
        let host_mutations = Rc::new(Cell::new(0));
        let router_seen_query_for_router = Rc::clone(&router_seen_query);
        let host_mutations_for_effect = Rc::clone(&host_mutations);
        let lease = EguiTextCommandSurfaceHostProjectionLease::new(
            token,
            move |context: KucRootEventBatchContext| {
                let query = context.search_events().iter().find_map(|event| match event {
            CommandChromeSearchEvent::Strip {
                event: crate::molecule::structured::SearchControlStripEvent::SearchQueryChanged(value),
            } => Some(value.clone()),
            _ => None,
        });
                if let Some(query) = query {
                    *router_seen_query_for_router.borrow_mut() = Some(query);
                    let host_mutations = Rc::clone(&host_mutations_for_effect);
                    return Ok(Some(KucOpaqueHostEffectBatch::from_handler(move || {
                        host_mutations.set(host_mutations.get() + 1);
                        Ok(())
                    })));
                }
                Ok(None)
            },
        );
        let root = EguiTextCommandSurfaceRootFactory::new().retain_with_lease(lease)?;
        Ok(Self {
            root,
            context: egui::Context::default(),
            router_seen_query,
            host_mutations,
        })
    }
    pub(super) fn query_frame(
        &mut self,
    ) -> Result<EguiTextCommandSurfaceHostRootFrame, Box<dyn std::error::Error>> {
        let _ = self.render_frame(Vec::new());
        self.render_frame(vec![
            egui::Event::PointerButton {
                pos: egui::pos2(ROOT_EVENT_INPUT_X, ROOT_EVENT_INPUT_Y),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
            egui::Event::PointerButton {
                pos: egui::pos2(ROOT_EVENT_INPUT_X, ROOT_EVENT_INPUT_Y),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::default(),
            },
            egui::Event::Text(String::from("⭐️")),
        ])
    }
    fn render_frame(
        &mut self,
        events: Vec<egui::Event>,
    ) -> Result<EguiTextCommandSurfaceHostRootFrame, Box<dyn std::error::Error>> {
        let mut frame = None;
        let mut output = self.context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(ROOT_EVENT_FRAME_WIDTH, ROOT_EVENT_FRAME_HEIGHT),
                )),
                events,
                ..egui::RawInput::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    frame = Some(self.root.show(ui));
                });
            },
        );
        output.textures_delta.clear();
        Ok(frame.ok_or_else(|| "root frame missing".to_owned())??)
    }
}
