use super::*;

#[test]
fn resting_has_no_floating_output() {
    let mut root = retained(FullTextCommandSurfaceScenarioId::Resting);
    let output = render(&egui::Context::default(), &mut root, None);
    assert!(
        output
            .floating
            .as_ref()
            .and_then(|value| value.record.as_ref())
            .is_none()
    );
}

#[test]
fn selection_continuation_uses_only_the_public_root_facade() {
    let mut root = retained(FullTextCommandSurfaceScenarioId::Selection);
    let context = egui::Context::default();
    let initial = render_public(&context, &mut root, public_motion_input());
    let mut continuation = initial
        .interaction_locator()
        .begin_text_selection()
        .expect("current public root frame issues a selection continuation");
    for step in 0..5 {
        let mut input = public_motion_input();
        continuation
            .apply_to_raw_input_once(&mut input)
            .expect("KUC continuation applies once");
        let frame = render_public(&context, &mut root, input);
        match continuation
            .advance(frame.interaction_locator())
            .expect("KUC continuation advances through the next public root frame")
        {
            Some(next) => continuation = next,
            None => {
                assert_eq!(
                    step, 4,
                    "selection must require aim, press, move, move, release"
                );
                return;
            }
        }
    }
    panic!("selection continuation did not close after its release frame");
}

#[test]
fn selection_continuation_retains_actual_text_selection_between_steps() {
    let mut root = retained(FullTextCommandSurfaceScenarioId::Selection);
    let context = egui::Context::default();
    let initial = render_input(&context, &mut root, public_motion_input());
    let mut continuation = initial
        .interaction_locator()
        .begin_text_selection()
        .expect("current root issues a selection continuation");
    for step in 0..5 {
        let mut input = public_motion_input();
        continuation
            .apply_to_raw_input_once(&mut input)
            .expect("KUC continuation applies once");
        let output = render_input(&context, &mut root, input);
        if step == 4 {
            assert!(
                !output
                    .evidence_text
                    .record
                    .frame
                    .selection
                    .range
                    .is_collapsed(),
                "release must retain an actual text range; events={:?}",
                output.evidence_text.events
            );
        }
        match continuation
            .advance(output.interaction_locator())
            .expect("KUC continuation advances through the next root frame")
        {
            Some(next) => continuation = next,
            None => {
                assert_eq!(step, 4);
                return;
            }
        }
    }
    panic!("selection continuation did not close after its release frame");
}

#[test]
fn primary_toolbar_uses_generic_rich_authoring_icons_and_accessible_names() {
    let resting = presentation(FullTextCommandSurfaceScenarioId::Resting);
    let toolbar = resting.toolbar.expect("primary toolbar");
    assert_eq!(toolbar.actions.len(), RICH_AUTHORING_AFFORDANCES.len());
    assert_eq!(toolbar.display_mode, CommandChromeDisplayMode::IconOnly);
    assert!(toolbar.actions.iter().all(|action| {
        action.icon_model().is_some()
            && action.tooltip_model().is_some()
            && action.accessibility_label_model().is_some()
            && action.id().as_str().starts_with("kuc.rich.")
    }));
    let ids = toolbar
        .actions
        .iter()
        .map(|action| action.id().as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        ids,
        [
            "kuc.rich.inline-strong",
            "kuc.rich.inline-italic",
            "kuc.rich.inline-strike",
            "kuc.rich.inline-code",
            "kuc.rich.heading-one",
            "kuc.rich.heading-two",
            "kuc.rich.heading-three",
            "kuc.rich.list-unordered",
            "kuc.rich.list-ordered",
            "kuc.rich.blockquote",
            "kuc.rich.block-code",
            "kuc.rich.media-image",
        ]
    );
    let code_block = toolbar
        .actions
        .iter()
        .find(|action| action.id().as_str() == "kuc.rich.block-code")
        .expect("generic language-choice action exists");
    let dropdown = code_block.dropdown_model().expect("dropdown is configured");
    assert_eq!(
        dropdown
            .items()
            .iter()
            .map(|item| item.label_model())
            .collect::<Vec<_>>(),
        GENERIC_LANGUAGE_CHOICE_LABELS
    );
}

#[test]
fn readonly_toolbar_disables_every_action() {
    let readonly = super::super::presentation(FullTextCommandSurfaceScenarioId::Readonly)
        .toolbar
        .expect("readonly toolbar");
    assert!(
        readonly
            .actions
            .iter()
            .all(|action| action.disabled_model())
    );
}
