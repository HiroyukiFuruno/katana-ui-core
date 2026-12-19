use super::{
    CommandChromeAction, CommandChromeDisplayMode, CommandChromeDropdown,
    CommandChromeDropdownItem, CommandChromeDropdownTrigger, CommandChromeToolbarPresentation,
    ContextMenuItemKind, ContextMenuPresentation, ContextMenuPresentationItem,
    EguiTextCommandSurfaceFloatingPresentation, EguiTextCommandSurfacePresentation,
    FIND_FIXTURE_QUERY, FIXTURE_TEXT, FloatingCommandToolbarVisibility,
    FullTextCommandSurfaceScenarioError, FullTextCommandSurfaceScenarioId,
    GENERIC_LANGUAGE_CHOICE_LABELS, GENERIC_SEARCH_CURRENT_ROLE, GENERIC_SEARCH_MATCH_ROLE, HEIGHT,
    RICH_AUTHORING_AFFORDANCES, TextArea, TextCommandSurfaceStyle, TextSurface,
    TextSurfaceAnnotation, TextSurfaceAnnotationPaint, TextSurfaceAnnotationStyle,
    TextSurfaceAutomaticGutterPresentation, TextSurfacePresentation, TextSurfaceProps,
    TextSurfaceViewport, UiStateId, UiTextSelectionRange, WIDTH, search,
};

pub(in super::super) fn presentation(
    id: FullTextCommandSurfaceScenarioId,
) -> EguiTextCommandSurfacePresentation {
    presentation_for(id, false)
}

pub(in super::super) fn consumer_artifact_presentation() -> EguiTextCommandSurfacePresentation {
    presentation_for(FullTextCommandSurfaceScenarioId::Resting, true)
}

pub(super) fn presentation_for(
    id: FullTextCommandSurfaceScenarioId,
    consumer_artifact: bool,
) -> EguiTextCommandSurfacePresentation {
    let mut text = TextSurfacePresentation::from_props(
        TextSurface::new(
            TextSurfaceProps::new(
                TextArea::new("kuc-scenario-text").value(FIXTURE_TEXT),
                Vec::new(),
                TextSurfaceViewport::new(0, 0, WIDTH as u32, HEIGHT as u32),
            )
            .accessibility_label("Generic text surface"),
        )
        .props(),
    );
    text.automatic_gutter = Some(TextSurfaceAutomaticGutterPresentation::new());
    if consumer_artifact
        || matches!(
            id,
            FullTextCommandSurfaceScenarioId::Find
                | FullTextCommandSurfaceScenarioId::WorkspaceTabs
        )
    {
        text.annotations = generic_find_annotations(&text.value);
    }
    text.readonly = matches!(id, FullTextCommandSurfaceScenarioId::Readonly);
    let readonly = text.readonly;
    EguiTextCommandSurfacePresentation {
        text_state_id: Some(UiStateId::new("kuc-scenario-text")),
        text,
        toolbar: Some(toolbar(readonly)),
        floating: (consumer_artifact || matches!(id, FullTextCommandSurfaceScenarioId::Selection))
            .then(|| EguiTextCommandSurfaceFloatingPresentation {
                toolbar: toolbar(false),
                visibility: FloatingCommandToolbarVisibility::Visible,
            }),
        search: (consumer_artifact
            || matches!(
                id,
                FullTextCommandSurfaceScenarioId::Find
                    | FullTextCommandSurfaceScenarioId::WorkspaceTabs
            ))
        .then(search),
        context_menu: (consumer_artifact
            || matches!(id, FullTextCommandSurfaceScenarioId::Context))
        .then(|| context_menu(true)),
    }
}

pub(super) fn scenario_style()
-> Result<TextCommandSurfaceStyle, FullTextCommandSurfaceScenarioError> {
    let mut style = TextCommandSurfaceStyle::standard()
        .map_err(|_| FullTextCommandSurfaceScenarioError::InvalidProjection)?;
    style.text_paint.annotation_paints = vec![
        TextSurfaceAnnotationPaint::new(GENERIC_SEARCH_MATCH_ROLE, style.text_paint.selection_rgba),
        TextSurfaceAnnotationPaint::new(GENERIC_SEARCH_CURRENT_ROLE, style.text_paint.preedit_rgba),
    ];
    Ok(style)
}

pub(super) fn generic_find_annotations(value: &str) -> Vec<TextSurfaceAnnotation> {
    value
        .match_indices(FIND_FIXTURE_QUERY)
        .enumerate()
        .map(|(index, (start, _))| {
            let range = UiTextSelectionRange::new(start, start + FIND_FIXTURE_QUERY.len());
            if index == 0 {
                TextSurfaceAnnotation::new(
                    format!("kuc.fixture.find.current-{index}"),
                    range,
                    GENERIC_SEARCH_CURRENT_ROLE,
                    TextSurfaceAnnotationStyle::Fill,
                )
                .priority(1)
            } else {
                TextSurfaceAnnotation::new(
                    format!("kuc.fixture.find.match-{index}"),
                    range,
                    GENERIC_SEARCH_MATCH_ROLE,
                    TextSurfaceAnnotationStyle::Outline,
                )
            }
        })
        .collect()
}

pub(super) fn toolbar(disabled: bool) -> CommandChromeToolbarPresentation {
    CommandChromeToolbarPresentation {
        actions: RICH_AUTHORING_AFFORDANCES
            .into_iter()
            .map(|(icon, accessible_name, id)| {
                let action = CommandChromeAction::new(format!("kuc.rich.{id}"), accessible_name)
                    .icon(icon.icon_props())
                    .tooltip(accessible_name)
                    .accessibility_label(accessible_name)
                    .disabled(disabled);
                (id == "block-code")
                    .then(generic_language_choice_dropdown)
                    .map_or(action.clone(), |dropdown| action.dropdown(dropdown))
            })
            .collect(),
        groups: Vec::new(),
        display_mode: CommandChromeDisplayMode::IconOnly,
        density: Default::default(),
        overflow_strategy: Default::default(),
    }
}

pub(super) fn generic_language_choice_dropdown() -> CommandChromeDropdown {
    GENERIC_LANGUAGE_CHOICE_LABELS.into_iter().enumerate().fold(
        CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary),
        |dropdown, (index, label)| {
            dropdown.item(CommandChromeDropdownItem::new(
                format!("kuc.generic-language-{index:02}"),
                label,
            ))
        },
    )
}

pub(super) fn context_menu(visible: bool) -> ContextMenuPresentation {
    ContextMenuPresentation {
        visible,
        items: vec![
            ContextMenuPresentationItem::action("kuc.context.copy", "Copy"),
            ContextMenuPresentationItem::action("kuc.context.paste", "Paste"),
            ContextMenuPresentationItem {
                id: String::from("kuc.context.more"),
                label: String::from("More"),
                accessibility_label: String::new(),
                icon: None,
                enabled: true,
                checked: false,
                kind: ContextMenuItemKind::Submenu,
                children: vec![ContextMenuPresentationItem::action(
                    "kuc.context.more.generic",
                    "Generic action",
                )],
            },
        ],
    }
}
