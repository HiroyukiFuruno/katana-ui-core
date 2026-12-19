use super::*;

impl KucOrderedHistoryPort for HistoryProbe {
    fn resolve(
        &mut self,
        _: KucOrderedHistoryRequest,
    ) -> Result<Option<KucOrderedHistoryResponse>, KucOrderedHistoryPortError> {
        self.0.set(self.0.get().saturating_add(1));
        Ok(None)
    }
}

pub(super) fn accesskit_text_input_center(output: &egui::FullOutput, label: &str) -> egui::Pos2 {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AccessKit")
        .nodes
        .iter()
        .find_map(|(_, node)| {
            (node.label() == Some(label)
                && matches!(
                    node.role(),
                    egui::accesskit::Role::TextInput | egui::accesskit::Role::MultilineTextInput
                ))
            .then(|| node.bounds())
            .flatten()
            .map(|bounds| {
                egui::pos2(
                    (bounds.x0 + bounds.x1) as f32 / 2.0,
                    (bounds.y0 + bounds.y1) as f32 / 2.0,
                )
            })
        })
        .unwrap_or_else(|| panic!("{label} text input bounds"))
}

pub(super) fn focus_text_input(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    output: &egui::FullOutput,
    label: &str,
) -> egui::FullOutput {
    let point = accesskit_text_input_center(output, label);
    frame(
        context,
        root,
        [true, false]
            .map(|pressed| egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            })
            .to_vec(),
    );
    let (_, output) = frame(context, root, Vec::new());
    output
}

#[test]
fn public_opt_in_routes_enter_once_from_stable_replace_and_document_accesskit_focus() {
    use katana_ui_core::egui::text_command_surface::SearchNavigationFocusScope;

    for (target, label, shift, expected_active) in [
        ("search-fixture:replace", "Replace", false, 1),
        ("document", "", true, 1),
    ] {
        let context = egui::Context::default();
        context.enable_accesskit();
        let owner = Rc::new(RefCell::new(SearchOwner::default()));
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease_with_navigation_scope(
                1,
                Rc::clone(&owner),
                Some(2),
                Some(0),
                SearchNavigationFocusScope::AnyTextInputFocused,
                ReplaceMode::Visible,
            ))
            .expect("root");
        let history_requests = Rc::new(Cell::new(0));
        root.synchronize_with_lease(
            lease_with_navigation_scope(
                2,
                Rc::clone(&owner),
                Some(2),
                Some(0),
                SearchNavigationFocusScope::AnyTextInputFocused,
                ReplaceMode::Visible,
            )
            .with_ordered_history_port(Box::new(HistoryProbe(Rc::clone(&history_requests)))),
        )
        .expect("history probe lease");
        let (_, initial) = frame(&context, &mut root, Vec::new());
        let focused = if target == "document" {
            focus_document(&context, &mut root)
        } else {
            focus_text_input(&context, &mut root, &initial, label)
        };
        assert_text_input_focus(&focused, label);

        let before = owner.borrow().query.clone();
        let (_, after) = frame(&context, &mut root, key(egui::Key::Enter, shift));
        assert_text_input_focus(&after, label);
        {
            let state = owner.borrow();
            assert_eq!(state.query, before, "Enter must not edit the Find value");
            assert_eq!(
                state.document_changes, 0,
                "Enter must not dirty the document"
            );
            assert_eq!(
                state.replace_changes, 0,
                "Enter must not edit the Replace value"
            );
            assert_eq!(state.navigations, 1, "one RawInput key is delivered once");
            assert_eq!(state.active, expected_active);
        }
        assert_eq!(history_requests.get(), 0, "Enter must not request history");

        for ime in [
            egui::ImeEvent::Preedit {
                text: "変換中".to_owned(),
                active_range_chars: None,
            },
            egui::ImeEvent::Commit("確定".to_owned()),
        ] {
            frame(
                &context,
                &mut root,
                vec![
                    egui::Event::Ime(ime),
                    egui::Event::Key {
                        key: egui::Key::Enter,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
            assert_eq!(
                owner.borrow().navigations,
                1,
                "an Enter in the same RawInput as IME must not navigate"
            );
        }
    }
}
