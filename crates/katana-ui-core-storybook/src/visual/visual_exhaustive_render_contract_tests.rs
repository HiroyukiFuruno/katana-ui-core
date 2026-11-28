use crate::StoryCatalog;
use crate::catalog::StoryPresetLabels;

use super::StorybookVisual;
use std::fs;
use std::path::PathBuf;

const DEFAULT_OUTPUT: usize = 0;
const SCENARIO_OUTPUT: usize = 1;
const PRESET_OUTPUT: usize = 2;
const SCROLLED_PRESET_OUTPUT: usize = 3;
const SCROLLBAR_PRESET_OUTPUT: usize = 4;
const CLICKED_PRESET_OUTPUT: usize = 5;
const MODAL_OUTPUT: usize = 6;
const SCROLLED_PRESET_INDEX: usize = 1;
const SCROLLBAR_PRESET_INDEX: usize = 5;
const FULL_SCROLL_Y: usize = 10_000;

#[test]
fn every_declared_preset_renders_before_and_after_interaction() {
    let examples = StoryCatalog.examples();
    let mut rendered = 0;
    let mut pixel_signature = 0_u64;

    for example in &examples {
        let presets = StoryPresetLabels::for_page(example.page);
        let preset_count = presets.len().max(1);

        for preset_index in 0..preset_count {
            let scroll_y = if preset_index % 2 == 0 { 0 } else { 10_000 };
            let scrollbar_visible = preset_index % 3 != 0;
            let initial = StorybookVisual.render_preset_with_scrollbar(
                "dark",
                example.page,
                preset_index,
                scroll_y,
                scrollbar_visible,
            );
            let interacted = StorybookVisual.render_clicked_preset_with_scrollbar(
                "light",
                example.page,
                preset_index,
                scroll_y,
                !scrollbar_visible,
            );

            assert_eq!(initial.width(), interacted.width());
            assert_eq!(initial.height(), interacted.height());
            assert!(!initial.pixels().is_empty());
            assert!(!interacted.pixels().is_empty());

            pixel_signature = pixel_signature
                .wrapping_add(u64::from(initial.pixels()[0]))
                .wrapping_add(u64::from(
                    interacted.pixels()[interacted.pixels().len() - 1],
                ));
            rendered += 2;
        }
    }

    assert!(rendered > examples.len() * 2);
    assert_ne!(pixel_signature, 0);
}

#[test]
fn every_public_png_entrypoint_writes_a_non_empty_png() -> Result<(), Box<dyn std::error::Error>> {
    let output_dir = std::env::temp_dir().join(format!(
        "katana-ui-core-storybook-png-contract-{}",
        std::process::id()
    ));
    fs::create_dir_all(&output_dir)?;
    let outputs = [
        output_dir.join("default.png"),
        output_dir.join("scenario.png"),
        output_dir.join("preset.png"),
        output_dir.join("preset-scrolled.png"),
        output_dir.join("preset-scrollbar.png"),
        output_dir.join("preset-clicked.png"),
        output_dir.join("modal.png"),
    ];

    write_png_contract_outputs(&outputs)?;

    for output in &outputs {
        let bytes = fs::read(output)?;
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(bytes.len() > 8);
    }
    fs::remove_dir_all(output_dir)?;
    assert_eq!(StorybookVisual.coverage_report().required_ui, 77);
    assert_eq!(
        StorybookVisual
            .live_interaction_audit_report()
            .scenarios
            .len(),
        403
    );
    Ok(())
}

fn write_png_contract_outputs(
    outputs: &[PathBuf; MODAL_OUTPUT + 1],
) -> Result<(), Box<dyn std::error::Error>> {
    StorybookVisual.save_png(&outputs[DEFAULT_OUTPUT])?;
    StorybookVisual.save_scenario_png(&outputs[SCENARIO_OUTPUT], "light", "button", true)?;
    StorybookVisual.save_preset_png(
        &outputs[PRESET_OUTPUT],
        "dark",
        "checkbox",
        SCROLLED_PRESET_INDEX,
    )?;
    StorybookVisual.save_preset_scrolled_png(
        &outputs[SCROLLED_PRESET_OUTPUT],
        "dark",
        "panel",
        SCROLLED_PRESET_INDEX,
        FULL_SCROLL_Y,
    )?;
    StorybookVisual.save_preset_scrolled_png_with_scrollbar(
        &outputs[SCROLLBAR_PRESET_OUTPUT],
        "light",
        "text-area",
        SCROLLBAR_PRESET_INDEX,
        FULL_SCROLL_Y,
        false,
    )?;
    StorybookVisual.save_clicked_preset_scrolled_png_with_scrollbar(
        &outputs[CLICKED_PRESET_OUTPUT],
        "dark",
        "button",
        0,
        0,
        true,
    )?;
    StorybookVisual.save_modal_png(&outputs[MODAL_OUTPUT])?;

    Ok(())
}
