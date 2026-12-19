use super::*;

pub(super) fn dropdown_close(self_: &mut RunHarness) -> Result<(), Box<dyn std::error::Error>> {
    let _ = harness::run_frame(
        &self_.context,
        &mut self_.adapter,
        &mut self_.surface,
        &self_.style,
        vec![harness::button(
            self_.selected_trigger.expect("selected trigger"),
            true,
        )],
    )?;
    let (dropdown_full, dropdown_opened) = harness::run_frame(
        &self_.context,
        &mut self_.adapter,
        &mut self_.surface,
        &self_.style,
        vec![harness::button(
            self_.selected_trigger.expect("selected trigger"),
            false,
        )],
    )?;
    let floating_dropdown = dropdown_opened
        .floating
        .as_ref()
        .expect("floating")
        .record
        .as_ref()
        .and_then(|record| record.toolbar.dropdown.as_ref())
        .expect("actual floating toolbar should expose a dropdown");
    assertions::assert_inside(
        floating_dropdown.trigger_bounds,
        dropdown_opened.root_bounds,
    );
    assertions::assert_inside(floating_dropdown.bounds, dropdown_opened.root_bounds);
    assertions::assert_inside(
        dropdown_opened
            .floating
            .as_ref()
            .expect("floating")
            .record
            .as_ref()
            .expect("actual floating toolbar should expose panel bounds")
            .panel_bounds,
        dropdown_opened.root_bounds,
    );
    assertions::assert_artifact_output_contract(&dropdown_opened)?;
    assert!(
        dropdown_opened
            .floating
            .as_ref()
            .and_then(|value| value.artifact.as_ref())
            .is_some()
    );
    assert_eq!(
        dropdown_opened.artifact_order(),
        assertions::expected_artifact_order(&dropdown_opened)
    );
    let (_, dropdown_repeat) = harness::run_frame(
        &self_.context,
        &mut self_.adapter,
        &mut self_.surface,
        &self_.style,
        Vec::new(),
    )?;
    assert_eq!(
        assertions::composite_hash(&dropdown_opened)?,
        assertions::composite_hash(&dropdown_repeat)?
    );
    assertions::assert_accesskit(
        &dropdown_full,
        dropdown_opened.root_bounds,
        &[
            "TextSurface story",
            "太字",
            "検索",
            "置換",
            "選択ツール",
            "選択コード",
        ],
        &[],
    );

    let outside = assertions::overlay_outside_point(&dropdown_opened);
    let (outside_press_full, outside_press_output) = harness::run_frame(
        &self_.context,
        &mut self_.adapter,
        &mut self_.surface,
        &self_.style,
        vec![harness::button(outside, true)],
    )?;
    let _ = outside_press_full;
    assert!(
        outside_press_output
            .floating
            .as_ref()
            .and_then(|value| value.record.as_ref())
            .is_none()
    );
    assert!(
        outside_press_output
            .floating
            .as_ref()
            .and_then(|value| value.artifact.as_ref())
            .is_none()
    );
    assert!(outside_press_output.floating.as_ref().map_or_else(Vec::new, |value| value.events.clone()).iter().any(|event| {
            matches!(
                event,
                katana_ui_core::molecule::command_chrome::FloatingCommandToolbarEvent::Closed { .. }
            )
        }));
    let (outside_full, outside_closed) = harness::run_frame(
        &self_.context,
        &mut self_.adapter,
        &mut self_.surface,
        &self_.style,
        vec![harness::button(outside, false)],
    )?;
    assert!(
        outside_closed
            .floating
            .as_ref()
            .and_then(|value| value.record.as_ref())
            .is_none()
    );
    assert!(
        outside_closed
            .floating
            .as_ref()
            .and_then(|value| value.artifact.as_ref())
            .is_none()
    );
    assert_eq!(
        outside_closed.artifact_order(),
        self_.initial.artifact_order()
    );
    assert_eq!(
        outside_closed.artifact_order(),
        assertions::expected_artifact_order(&outside_closed)
    );
    assertions::assert_accesskit(
        &outside_full,
        outside_closed.root_bounds,
        &["TextSurface story", "太字", "検索", "置換"],
        &[support::FORBIDDEN_LABEL],
    );
    assert!(self_.surface.text().state().text_area.focused);

    let hash_once = assertions::composite_hash(&outside_closed)?;
    let (_, repeat_output) = harness::run_frame(
        &self_.context,
        &mut self_.adapter,
        &mut self_.surface,
        &self_.style,
        Vec::new(),
    )?;
    assert_eq!(hash_once, assertions::composite_hash(&repeat_output)?);

    assert_ne!(
        self_.initial_text,
        self_.surface.text().state().text_area.value
    );
    Ok(())
}
