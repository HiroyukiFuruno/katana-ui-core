import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class ControlledPresentationTest(unittest.TestCase):
    def test_rejects_public_text_command_surface_artifact_order_storage(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/egui/text_command_surface/types.rs",
                "pub struct EguiTextCommandSurfaceOutput {\n"
                "    pub artifact_order: Vec<EguiTextCommandSurfaceChild>,\n"
                "}\n",
            )

            failures = KucGuardrails(
                root
            ).text_command_surface_artifact_order_ownership_failures()

            self.assertTrue(any("mutable public artifact_order storage" in item for item in failures), failures)
            self.assertTrue(any("read-only" in item for item in failures), failures)

    def test_rejects_controlled_presentation_geometry_and_legacy_gutter_escape_hatches(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/text_surface/gutter_types.rs",
                "pub struct TextSurfaceGutterRowId;\n"
                "pub struct TextSurfaceGutterRow;\n"
                "pub struct TextSurfaceAutomaticGutterOverride;\n"
                "pub struct TextSurfaceAutomaticGutterPresentation {\n"
                "    pub width: u32,\n"
                "    pub display_label: String,\n"
                "    pub logical_row: usize,\n"
                "    pub bounds: UiRect,\n"
                "    pub overrides: Vec<(TextSurfaceGutterRowId, TextSurfaceAutomaticGutterOverride)>,\n"
                "}\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/text_surface/gutter.rs",
                "impl TextSurfaceAutomaticGutterPresentation {\n"
                "    pub const fn new(width: u32) -> Self { todo!() }\n"
                "}\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/text_surface/props.rs",
                "pub struct TextSurfacePresentation {\n"
                "    pub gutter: TextSurfaceGutter,\n"
                "}\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/text_surface/surface_controlled.rs",
                "fn synchronize() { TextSurfaceGutter::new(32); }\n",
            )
            write_text(
                root
                / "crates/katana-ui-core/src/molecule/command_chrome/floating_model.rs",
                "pub struct FloatingCommandToolbarPresentation {\n"
                "    pub anchor: Rect,\n"
                "    pub viewport: Rect,\n"
                "    pub panel_size: Size,\n"
                "}\n",
            )

            failures = KucGuardrails(root).controlled_presentation_boundary_failures()

            self.assertTrue(any("automatic gutter DTO must not accept `width`" in item for item in failures), failures)
            self.assertTrue(any("automatic gutter DTO must not accept `display_label`" in item for item in failures), failures)
            self.assertTrue(any("automatic gutter DTO must not accept `logical_row`" in item for item in failures), failures)
            self.assertTrue(any("automatic gutter constructor must not accept consumer geometry" in item for item in failures), failures)
            self.assertTrue(any("must not expose legacy gutter props" in item for item in failures), failures)
            self.assertTrue(any("must not require consumer gutter geometry" in item for item in failures), failures)
            self.assertTrue(any("floating toolbar DTO must not accept `panel_size`" in item for item in failures), failures)

    def test_accepts_controlled_presentation_without_consumer_geometry(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/text_surface/gutter_types.rs",
                "pub struct TextSurfaceGutterRowId;\n"
                "pub struct TextSurfaceAutomaticGutterOverride;\n"
                "pub struct TextSurfaceAutomaticGutterPresentation {\n"
                "    pub overrides: Vec<(TextSurfaceGutterRowId, TextSurfaceAutomaticGutterOverride)>,\n"
                "}\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/text_surface/gutter.rs",
                "impl TextSurfaceAutomaticGutterPresentation {\n"
                "    pub const fn new() -> Self { todo!() }\n"
                "}\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/text_surface/props.rs",
                "pub struct TextSurfacePresentation {\n"
                "    pub automatic_gutter: Option<TextSurfaceAutomaticGutterPresentation>,\n"
                "}\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/text_surface/surface_controlled.rs",
                "fn synchronize() { TextSurfaceGutter::from_controlled_automatic(value); }\n",
            )
            write_text(
                root
                / "crates/katana-ui-core/src/molecule/command_chrome/floating_model.rs",
                "pub struct FloatingCommandToolbarPresentation {\n"
                "    pub anchor: Rect,\n"
                "    pub viewport: Rect,\n"
                "    pub visibility: FloatingCommandToolbarVisibility,\n"
                "}\n"
                "impl FloatingCommandToolbarPresentation {\n"
                "    pub const fn new(anchor: Rect, viewport: Rect, visibility: FloatingCommandToolbarVisibility) -> Self { todo!() }\n"
                "}\n",
            )

            failures = KucGuardrails(root).controlled_presentation_boundary_failures()

            self.assertEqual([], failures)
