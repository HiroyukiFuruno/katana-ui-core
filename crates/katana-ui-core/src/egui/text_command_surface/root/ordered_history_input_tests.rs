use super::ordered_history_input::OrderedHistoryInput;
use crate::atom::TextArea;
use crate::egui::text_command_surface::{
    KucOrderedHistoryDelivery, KucOrderedHistoryPort, KucOrderedHistoryPortError,
    KucOrderedHistoryRequest,
};
use crate::egui::text_surface::OrderedKeyboardInput;
use crate::text_surface::{TextSurface, TextSurfaceProps, TextSurfaceViewport};
use std::sync::Arc;

struct NeverResolve;

impl KucOrderedHistoryPort for NeverResolve {
    fn resolve(
        &mut self,
        _: KucOrderedHistoryRequest,
    ) -> Result<
        Option<crate::egui::text_command_surface::KucOrderedHistoryResponse>,
        KucOrderedHistoryPortError,
    > {
        panic!("a duplicate delivery must not resolve history again")
    }
}

#[test]
fn duplicate_ordered_history_delivery_is_consumed_without_resolving_twice() {
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("history"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 320, 120),
    ));
    let delivery = KucOrderedHistoryDelivery::new(7, 3);
    let mut deliveries = vec![delivery];
    let mut port = NeverResolve;
    let root = Arc::new(());
    let mut changed = false;
    let mut input = OrderedHistoryInput {
        port: &mut port,
        deliveries: &mut deliveries,
        frame: 7,
        selection_root: &root,
        selection_visible: true,
        changed: &mut changed,
    };

    assert!(input.before(&mut surface, &history_key(), 3, &[]));
    assert_eq!(vec![delivery], deliveries);
    assert!(!changed);
}

fn history_key() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::Z,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    }
}
