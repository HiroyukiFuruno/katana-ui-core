use super::*;

use crate::raster_host::{UiTreeDocumentTypography, UiTreeTextRoleBaselineTypography};

use katana_ui_core::atom::Text;

use katana_ui_core::render_model::{UiDimension, UiInteractionState, UiPosition, UiTextProps};

use katana_ui_core::theme::ThemeSnapshot;

#[path = "tests/assert_cursor_container.rs"]
mod assert_cursor_container;
use assert_cursor_container::{
    assert_empty_overlay_cursor_path, assert_fixed_container_cursor,
    assert_labeled_container_cursor, assert_offscreen_container_cursor,
    assert_overlay_cursor_paths,
};

#[path = "tests/container_extent_fractional.rs"]
mod container_extent_fractional;

#[path = "tests/accordion_document_covers.rs"]
mod accordion_document_covers;
