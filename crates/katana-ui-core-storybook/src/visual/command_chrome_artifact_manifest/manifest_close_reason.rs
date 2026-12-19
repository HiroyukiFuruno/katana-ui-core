use super::{
    CommandChromeArtifactFrame, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
    FloatingManifestValues, StorybookCommandChromeManifestFrame, StorybookCommandChromeTypedEvent,
    UiRect, paint_plan_has_star_variation_selector, texture_identities,
};

impl CommandChromeArtifactFrame {
    pub(crate) fn manifest_entry(&self) -> StorybookCommandChromeManifestFrame {
        let dropdown_close_reason = self.dropdown_close_reason();
        let floating_close_reason = self.floating_close_reason();
        let typed_events = self.typed_events();
        let palette_identities = self.palette_identities();
        let star_variation_selector_present = self.has_star_variation_selector();
        let color_emoji_texture_present = self.has_colored_star_texture();
        let accessibility_labels = self.accessibility_labels();
        let floating = self.floating_manifest_values();

        StorybookCommandChromeManifestFrame {
            index: self.index,
            name: self.name.clone(),
            png: format!("{:02}-{}.png", self.index, self.name),
            frame_bounds: UiRect::new(0, 0, self.frame_width, self.frame_height),
            toolbar_bounds: self.toolbar.record.bounds,
            floating_bounds: floating.bounds,
            search_bounds: self.search.record.bounds,
            toolbar_frame_record_hash: self.toolbar.artifact.frame_record_hash.clone(),
            toolbar_paint_plan_hash: self.toolbar.artifact.paint_plan_hash.clone(),
            toolbar_pixel_hash: self.toolbar_pixels.pixel_hash.clone(),
            floating_frame_record_hash: floating.frame_record_hash,
            floating_paint_plan_hash: floating.paint_plan_hash,
            floating_pixel_hash: floating.pixel_hash,
            search_frame_record_hash: self.search.artifact.frame_record_hash.clone(),
            search_paint_plan_hash: self.search.artifact.paint_plan_hash.clone(),
            search_pixel_hash: self.search_pixels.pixel_hash.clone(),
            composite_pixel_hash: self.composite_pixels.pixel_hash.clone(),
            focused_action_id: self.toolbar.record.focused_action_id.clone(),
            search_focused_target: self.search.record.focused_target.clone(),
            dropdown_open: self.toolbar.record.dropdown.is_some(),
            dropdown_item_count: self
                .toolbar
                .record
                .dropdown
                .as_ref()
                .map_or(0, |dropdown| dropdown.items.len()),
            floating_tooltip_bounds: floating.tooltip_bounds,
            toolbar_dropdown_close_reason: dropdown_close_reason,
            floating_close_reason,
            accessibility_labels,
            typed_events,
            star_variation_selector_present,
            color_emoji_texture_present,
            palette_identities,
        }
    }

    pub(super) fn dropdown_close_reason(
        &self,
    ) -> Option<katana_ui_core::molecule::command_chrome::CommandChromeDropdownCloseReason> {
        self.toolbar
            .events
            .iter()
            .rev()
            .find_map(|event| match event {
                CommandChromeToolbarEvent::DropdownClosed { reason, .. } => Some(*reason),
                _ => None,
            })
    }

    pub(super) fn floating_close_reason(
        &self,
    ) -> Option<katana_ui_core::molecule::command_chrome::FloatingCommandToolbarCloseReason> {
        self.floating.as_ref().and_then(|floating| {
            floating.events.iter().rev().find_map(|event| match event {
                FloatingCommandToolbarEvent::Closed { reason } => Some(*reason),
                _ => None,
            })
        })
    }

    pub(super) fn floating_manifest_values(&self) -> FloatingManifestValues {
        let record = self
            .floating
            .as_ref()
            .and_then(|floating| floating.record.as_ref());
        let artifact = self
            .floating
            .as_ref()
            .and_then(|floating| floating.artifact.as_ref());
        FloatingManifestValues {
            bounds: record.map(|record| record.panel_bounds),
            frame_record_hash: artifact.map(|artifact| artifact.frame_record_hash.clone()),
            paint_plan_hash: artifact.map(|artifact| artifact.paint_plan_hash.clone()),
            pixel_hash: self
                .floating_pixels
                .as_ref()
                .map(|pixels| pixels.pixel_hash.clone()),
            tooltip_bounds: record.and_then(|record| record.tooltip_bounds),
        }
    }

    pub(super) fn typed_events(&self) -> Vec<StorybookCommandChromeTypedEvent> {
        self.toolbar
            .events
            .iter()
            .cloned()
            .map(StorybookCommandChromeTypedEvent::Toolbar)
            .chain(
                self.floating
                    .as_ref()
                    .into_iter()
                    .flat_map(|floating| floating.events.iter().cloned())
                    .map(StorybookCommandChromeTypedEvent::Floating),
            )
            .chain(
                self.search
                    .events
                    .iter()
                    .cloned()
                    .map(StorybookCommandChromeTypedEvent::Search),
            )
            .chain(
                self.search
                    .text_events
                    .iter()
                    .cloned()
                    .map(StorybookCommandChromeTypedEvent::SearchText),
            )
            .collect()
    }

    pub(super) fn palette_identities(&self) -> Vec<String> {
        let mut identities = texture_identities(&self.toolbar.artifact.paint_plan);
        if let Some(floating) = self
            .floating
            .as_ref()
            .and_then(|floating| floating.artifact.as_ref())
        {
            identities.extend(texture_identities(&floating.paint_plan));
        }
        identities.extend(texture_identities(&self.search.artifact.paint_plan));
        identities
    }

    pub(super) fn has_star_variation_selector(&self) -> bool {
        paint_plan_has_star_variation_selector(&self.toolbar.artifact.paint_plan)
            || self
                .floating
                .as_ref()
                .and_then(|floating| floating.artifact.as_ref())
                .is_some_and(|floating| {
                    paint_plan_has_star_variation_selector(&floating.paint_plan)
                })
            || paint_plan_has_star_variation_selector(&self.search.artifact.paint_plan)
    }

    pub(super) fn accessibility_labels(&self) -> Vec<String> {
        let mut labels = self.accesskit_labels.clone();
        labels.sort();
        labels.dedup();
        labels
    }
}
