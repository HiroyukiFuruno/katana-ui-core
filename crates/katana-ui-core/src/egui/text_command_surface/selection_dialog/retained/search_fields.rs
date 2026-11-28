use super::super::model::SearchFilterValidity;
use super::super::search_model::SearchModePresentation;
use super::{
    SelectionDialogEvent, SelectionDialogOperation, SelectionDialogRetainedState,
    TextCommandSurfaceStyle, TextSurfacePaintOperation, activated,
};

impl SelectionDialogRetainedState {
    pub(super) fn search_filters(
        &mut self,
        ui: &mut egui::Ui,
        mode: &mut super::SearchResultMode,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
        events: &mut Vec<SelectionDialogEvent>,
    ) -> Result<(), String> {
        let target = mode.target.clone();
        let mode_key = target.interaction_key();
        let mode_presentation = self.lease.search_mode_presentation_for(&target);
        for (include, value) in [(true, &mut mode.include), (false, &mut mode.exclude)] {
            if let Some(value) = value {
                let label = if include {
                    self.lease.controls.include.clone()
                } else {
                    self.lease.controls.exclude.clone()
                };
                let (hint, validity) = filter_presentation(&mode_presentation, include);
                if self.input_presented(
                    ui,
                    format!("kuc.dialog.filter.{mode_key}.{include}"),
                    &label,
                    value,
                    style,
                    super::input::InputPresentation {
                        focus: false,
                        placeholder: hint,
                        invalid: validity == Some(SearchFilterValidity::Invalid),
                    },
                    operations,
                )? {
                    self.selected = None;
                    self.event(
                        events,
                        if include {
                            SelectionDialogOperation::IncludeChanged {
                                mode: target.clone(),
                                value: value.clone(),
                            }
                        } else {
                            SelectionDialogOperation::ExcludeChanged {
                                mode: target.clone(),
                                value: value.clone(),
                            }
                        },
                    );
                }
            }
        }
        Ok(())
    }

    pub(super) fn search_options(
        &mut self,
        ui: &mut egui::Ui,
        mode: &mut super::SearchResultMode,
        allowed: bool,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
        events: &mut Vec<SelectionDialogEvent>,
    ) -> Result<(), String> {
        let target = mode.target.clone();
        let mode_key = target.interaction_key();
        for option in &mut mode.options {
            let enabled = allowed && option.enabled;
            let response = self.painter.label(
                ui,
                &option.label,
                &format!(
                    "kuc.dialog.option.{mode_key}.{}",
                    option.target.interaction_key()
                ),
                enabled,
                true,
                option.selected,
                style,
                operations,
            )?;
            if enabled && activated(ui, &response) {
                option.selected = !option.selected;
                self.selected = None;
                self.event(
                    events,
                    SelectionDialogOperation::OptionChanged {
                        mode: target.clone(),
                        option: option.target.clone(),
                        selected: option.selected,
                    },
                );
            }
        }
        Ok(())
    }
}

fn filter_presentation(
    presentation: &SearchModePresentation,
    include: bool,
) -> (&str, Option<SearchFilterValidity>) {
    if include {
        (
            presentation.include_hint.as_deref().unwrap_or_default(),
            presentation.include_validity,
        )
    } else {
        (
            presentation.exclude_hint.as_deref().unwrap_or_default(),
            presentation.exclude_validity,
        )
    }
}
