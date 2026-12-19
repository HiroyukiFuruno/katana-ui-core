use super::{
    RGBA_CHANNELS, paint_plan_has_colored_star_texture, paint_plan_has_star_variation_selector,
    render_command_chrome_plan, texture_identities,
};
use katana_ui_core::egui::command_chrome::{
    CommandChromePaintOperation, CommandChromePaintOperationKind::Fill,
    CommandChromePaintOperationKind::Texture, CommandChromePaintPlan, CommandChromePaintTexture,
    EguiCommandChromeDrawLayer,
};
use katana_ui_core::render_model::UiRect;

const CANVAS: UiRect = UiRect::new(0, 0, 16, 16);

#[test]
fn paint_plan_feature_checks_detect_star_variation_states() {
    let plain = solid_fill_plan([1, 2, 3, 4]);
    let uncolored = textured_plan("⭐️", [10, 10, 10, 255]);
    let colored = textured_plan("⭐️", [10, 11, 12, 255]);

    assert!(!paint_plan_has_star_variation_selector(&plain));
    assert!(paint_plan_has_star_variation_selector(&uncolored));
    assert!(paint_plan_has_star_variation_selector(&colored));
    assert!(!paint_plan_has_colored_star_texture(&uncolored));
    assert!(paint_plan_has_colored_star_texture(&colored));
}

#[test]
fn command_chrome_plan_renders_and_records_hashes() -> Result<(), String> {
    let plan = solid_fill_plan([255, 0, 0, 255]);
    let pixels = render_command_chrome_plan(&plan, CANVAS)?;

    assert_eq!(CANVAS.width, pixels.width);
    assert_eq!(CANVAS.height, pixels.height);
    assert!(!pixels.rgba.is_empty());
    assert!(!pixels.pixel_hash.is_empty());
    assert!(!pixels.paint_plan_hash.is_empty());
    assert_eq!(
        pixels.rgba.len(),
        (CANVAS.width as usize) * (CANVAS.height as usize) * RGBA_CHANNELS
    );
    Ok(())
}

#[test]
fn render_command_chrome_plan_rejects_invalid_texture_pixels() {
    let invalid = textured_plan_with_invalid_pixels();
    assert!(render_command_chrome_plan(&invalid, CANVAS).is_err());
}

#[test]
fn texture_identities_collects_only_texture_operations() {
    let plan = CommandChromePaintPlan {
        surface_bounds: CANVAS,
        operations: vec![
            CommandChromePaintOperation {
                layer: EguiCommandChromeDrawLayer::PanelFill,
                clip_bounds: CANVAS,
                kind: Fill {
                    bounds: CANVAS,
                    color_rgba: [1, 2, 3, 4],
                },
            },
            CommandChromePaintOperation {
                layer: EguiCommandChromeDrawLayer::PanelFill,
                clip_bounds: CANVAS,
                kind: Texture {
                    bounds: CANVAS,
                    texture: CommandChromePaintTexture {
                        identity: "keep-me".into(),
                        width: 1,
                        height: 1,
                        rgba_pixels: vec![1, 2, 3, 4],
                    },
                },
            },
        ],
    };
    assert_eq!(texture_identities(&plan), vec!["keep-me".to_string()]);
}

fn solid_fill_plan(color: [u8; RGBA_CHANNELS]) -> CommandChromePaintPlan {
    CommandChromePaintPlan {
        surface_bounds: CANVAS,
        operations: vec![CommandChromePaintOperation {
            layer: EguiCommandChromeDrawLayer::PanelFill,
            clip_bounds: UiRect::new(0, 0, CANVAS.width, CANVAS.height),
            kind: Fill {
                bounds: UiRect::new(0, 0, CANVAS.width, CANVAS.height),
                color_rgba: color,
            },
        }],
    }
}

fn textured_plan(identity: &str, color: [u8; RGBA_CHANNELS]) -> CommandChromePaintPlan {
    CommandChromePaintPlan {
        surface_bounds: CANVAS,
        operations: vec![CommandChromePaintOperation {
            layer: EguiCommandChromeDrawLayer::IconTexture,
            clip_bounds: UiRect::new(0, 0, CANVAS.width, CANVAS.height),
            kind: Texture {
                bounds: UiRect::new(0, 0, 1, 1),
                texture: CommandChromePaintTexture {
                    identity: identity.to_string(),
                    width: 1,
                    height: 1,
                    rgba_pixels: color.to_vec(),
                },
            },
        }],
    }
}

fn textured_plan_with_invalid_pixels() -> CommandChromePaintPlan {
    CommandChromePaintPlan {
        surface_bounds: CANVAS,
        operations: vec![CommandChromePaintOperation {
            layer: EguiCommandChromeDrawLayer::IconTexture,
            clip_bounds: UiRect::new(0, 0, CANVAS.width, CANVAS.height),
            kind: Texture {
                bounds: UiRect::new(0, 0, 2, 2),
                texture: CommandChromePaintTexture {
                    identity: "broken".into(),
                    width: 2,
                    height: 2,
                    rgba_pixels: vec![0; 3],
                },
            },
        }],
    }
}
