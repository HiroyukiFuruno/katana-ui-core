import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class AdaptersTest(unittest.TestCase):
    def test_rejects_private_text_surface_adapter_paths_and_emoji_substitution(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/Cargo.toml",
                "[dependencies]\n"
                "cosmic-text.workspace = true\n"
                "katana-language-editor.workspace = true\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/egui/text_surface/adapter.rs",
                "fn draw() {\n"
                "    let _ = egui::TextEdit::singleline(&mut String::new());\n"
                "    let _ = FontDefinitions::default();\n"
                "    let _ = input.replace(\"⭐️\", \"☆\");\n"
                "    ui.painter().text(Default::default(), Default::default(), \"x\", Default::default(), Default::default());\n"
                "}\n",
            )

            failures = KucGuardrails(root).egui_text_surface_adapter_boundary_failures()

            self.assertTrue(any("katana-language-editor" in failure for failure in failures), failures)
            self.assertTrue(any("egui::TextEdit" in failure for failure in failures), failures)
            self.assertTrue(any("FontDefinitions" in failure for failure in failures), failures)
            self.assertTrue(any('replace(\"⭐' in failure for failure in failures), failures)
            self.assertTrue(any("painter().text(" in failure for failure in failures), failures)

    def test_accepts_shared_text_surface_adapter_boundary(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/Cargo.toml", "[dependencies]\negui.workspace = true\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/egui/text_surface/adapter.rs",
                "use crate::text_raster::PlatformTextRasterizer;\n"
                "fn draw(_rasterizer: &mut PlatformTextRasterizer) {}\n",
            )

            failures = KucGuardrails(root).egui_text_surface_adapter_boundary_failures()

            self.assertEqual([], failures)

    def test_rejects_command_chrome_adapter_private_text_paths(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/egui/command_chrome_future.rs",
                "fn draw() {\n"
                "    let _ = egui::TextEdit::singleline(&mut String::new());\n"
                "    let _ = egui::Popup::from_response;\n"
                "    let _ = ui.button(\"fallback\");\n"
                "    ui.painter().text(Default::default(), Default::default(), \"x\", Default::default(), Default::default());\n"
                "}\n",
            )

            failures = KucGuardrails(root).egui_command_chrome_adapter_boundary_failures()

            self.assertTrue(any("egui::TextEdit" in failure for failure in failures), failures)
            self.assertTrue(any("egui::Popup" in failure for failure in failures), failures)
            self.assertTrue(any("ui.button(" in failure for failure in failures), failures)
            self.assertTrue(any("painter().text(" in failure for failure in failures), failures)
