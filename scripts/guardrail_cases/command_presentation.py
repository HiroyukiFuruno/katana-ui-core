import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class CommandPresentationTest(unittest.TestCase):
    def test_rejects_storybook_private_svg_raster_dependencies(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core-storybook/Cargo.toml",
                "[dependencies]\nkatana-ui-core = { workspace = true }\nresvg.workspace = true\ntiny-skia.workspace = true\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/ui_tree_canvas_svg_icon.rs",
                "use resvg::usvg;\nuse tiny_skia::Pixmap;\nfn rasterize_svg() {\n"
                "    let _ = usvg::Tree::from_str(\"<svg/>\", &usvg::Options::default());\n"
                "}\n",
            )

            failures = KucGuardrails(root).storybook_svg_runtime_boundary_failures()

            self.assertTrue(
                any("must depend on katana-ui-core with the storybook-artifacts feature" in failure for failure in failures),
                failures,
            )
            self.assertTrue(
                any("private SVG raster dependency `resvg`" in failure for failure in failures), failures)
            self.assertTrue(
                any("private SVG raster path `resvg::`" in failure for failure in failures), failures)

    def test_accepts_storybook_public_svg_raster_runtime_adapter(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core-storybook/Cargo.toml",
                "[dependencies]\nkatana-ui-core = { workspace = true, features = [\"storybook-artifacts\"] }\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/ui_tree_canvas_svg_icon.rs",
                "use katana_ui_core::svg_raster::{UiSvgRasterRequest, UiSvgRasterizer};\n"
                "fn draw(request: UiSvgRasterRequest, rasterizer: &mut UiSvgRasterizer) {\n"
                "    let _ = rasterizer.rasterize(&request);\n"
                "}\n",
            )

            failures = KucGuardrails(root).storybook_svg_runtime_boundary_failures()

            self.assertEqual([], failures)

    def test_rejects_command_chrome_host_fixed_text_and_glyph_fallback(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / "crates/katana-ui-core/src/molecule/command_chrome/model.rs"
            write_text(
                source,
                "use katana_language_editor::Editor;\n"
                "fn draw() {\n"
                "    let _ = egui::TextEdit::singleline(&mut String::new());\n"
                "    let _ = UiIconProps::new(\"⭐️\");\n"
                "    let _ = \"Search controls\";\n"
                "}\n",
            )

            failures = KucGuardrails(root).command_chrome_boundary_failures()

            self.assertTrue(any("katana_language_editor" in failure for failure in failures), failures)
            self.assertTrue(any("egui::" in failure for failure in failures), failures)
            self.assertTrue(any("UiIconProps::new(" in failure for failure in failures), failures)
            self.assertTrue(any("Search controls" in failure for failure in failures), failures)

    def test_accepts_generic_injected_command_chrome_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/molecule/command_chrome/model.rs",
                "pub struct CommandChromeAction { icon: Option<UiIconProps> }\n"
                "pub struct SearchControlStrings { label: String }\n",
            )

            failures = KucGuardrails(root).command_chrome_boundary_failures()

            self.assertEqual([], failures)

    def test_rejects_missing_retained_context_presentation_and_root_style_literals(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            adapter = root / "crates/katana-ui-core/src/egui"
            write_text(
                adapter / "text_command_surface/types.rs",
                "pub struct EguiTextCommandSurfacePresentation {}\n"
                "impl TextCommandSurfaceStyle { fn context_menu_raster_style() {} fn context_menu_paint_style() {} }\n",
            )
            write_text(
                adapter / "text_command_surface/synchronization.rs",
                "fn synchronize_context_menu() {}\n",
            )
            write_text(
                adapter / "text_command_surface/context_menu.rs",
                "fn show() { let color = [1, 2, 3, 4]; }\n",
            )
            write_text(
                root / "crates/katana-ui-core/tests/text_command_surface/context_menu.rs",
                "context_menu: Some(context_menu)\n"
                "ContextMenuEvent::TypeAheadMatched\n"
                "fn assert_focus_restored() {}\n"
                "AccessKitActionRequest\n"
                "assert_menu_closed(&outside_restored);\n"
                "assert_context_menu_opened(&accesskit_open)\n",
            )

            failures = KucGuardrails(root).text_command_surface_context_menu_root_contract_failures()

            self.assertTrue(any("presentation contract missing" in item for item in failures), failures)
            self.assertTrue(any("in-module color literal" in item for item in failures), failures)

    def test_rejects_prospective_consumer_context_menu_composition(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/text_command_surface_integration_tests/harness.rs",
                "use adapter::{EguiTextCommandSurfaceAdapter, EguiContextMenuAdapter};\n"
                "fn show() { request_open(anchor); plans.push(ArtifactPaintPlanRef::ContextMenu(plan)); }\n"
                "fn reorder() { output.artifact_order.insert(0, layer); output.artifact_order.remove(0); output.artifact_order.sort(); output.artifact_order.reverse(); output.artifact_order.extend(layers); output.artifact_order.splice(.., layers); }\n",
            )

            failures = KucGuardrails(root).text_command_surface_context_menu_consumer_failures()

            self.assertTrue(any("sequential EguiContextMenuAdapter" in item for item in failures), failures)
            self.assertTrue(any("request_open(" in item for item in failures), failures)
            self.assertTrue(any("ArtifactPaintPlanRef::ContextMenu" in item for item in failures), failures)
            for token in (".artifact_order.insert(", ".artifact_order.remove(", ".artifact_order.sort(", ".artifact_order.reverse(", ".artifact_order.extend(", ".artifact_order.splice("):
                self.assertTrue(any(token in item for item in failures), failures)
