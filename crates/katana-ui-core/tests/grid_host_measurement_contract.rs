#![cfg(feature = "raster-host")]

use katana_ui_core::raster_host::{UiTreeStorybookHost, UiTreeSurfaceHost};
use katana_ui_core::render_model::{UiGridCellAppearance, UiGridWrapMode};
use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn hosts_expose_grid_cell_measurement_to_consumers() {
    let surface = UiTreeSurfaceHost::new(ThemeSnapshot::light());
    let storybook = UiTreeStorybookHost::new(ThemeSnapshot::light());
    let appearance = UiGridCellAppearance {
        wrap_text: true,
        wrap_mode: UiGridWrapMode::Grapheme,
        ..Default::default()
    };
    let text = "alpha漢字\nβeta";
    let count = surface.grid_cell_line_count(text, &appearance, 48);
    assert!(count >= 2);
    assert_eq!(storybook.grid_cell_line_count(text, &appearance, 48), count);
}
