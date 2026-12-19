import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class PublicBoundariesTest(unittest.TestCase):
    def test_rejects_public_app_shell_api(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/molecule/mod.rs",
                "pub use app_primitives::{AppShell, CollapsiblePanel};\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/widget/molecules.rs",
                "pub use crate::molecule::{AppShellSlot, CollapsiblePanel};\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/catalog/preset_labels.rs",
                '"app-shell" => &["shell"],\n',
            )
            write_text(
                root / "crates/katana-ui-core/src/render_model/kind.rs",
                "pub enum UiNodeKind { AppShell, CollapsiblePanel }\n",
            )

            failures = KucGuardrails(root).public_app_shell_failures()

            self.assertEqual(4, len(failures))

    def test_accepts_collapsible_panel_without_public_app_shell(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/molecule/mod.rs",
                "pub use structured::CollapsiblePanel;\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/widget/molecules.rs",
                "pub use crate::molecule::CollapsiblePanel;\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/catalog/preset_labels.rs",
                '"collapsible-panel" => &["Explorer panel"],\n',
            )
            write_text(
                root / "crates/katana-ui-core/src/render_model/kind.rs",
                "pub enum UiNodeKind { CollapsiblePanel }\n",
            )

            failures = KucGuardrails(root).public_app_shell_failures()

            self.assertEqual([], failures)

    def test_rejects_text_surface_storybook_canvas_and_direct_core_action(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            runtime = root / "crates/katana-ui-core-storybook/src/visual/text_surface_runtime.rs"
            artifact = root / "crates/katana-ui-core-storybook/src/visual/text_surface_artifact.rs"
            write_text(
                runtime,
                "EguiTextSurfaceAdapter\n"
                "adapter.show(ui, surface\n"
                "egui::RawInput\n"
                "fn run_scripted_sequence() {}\n"
                "TextSurfaceArtifactFrame\n"
                "TextSurfaceEvent\n"
                "fn actual_egui_script_is_deterministic_and_covers_editor_surface_events() {}\n"
                "fn scripted_artifact_writes_plan_only_png_gif_and_manifest() {}\n"
                "egui::Canvas\n"
                "surface.apply_action(\n",
            )
            write_text(
                artifact,
                "TextSurfacePaintOperationKind\n"
                "fn render_artifact_frame() {}\n"
                "fn write_png() {}\n"
                "fn write_gif() {}\n"
                "adapter-paint-plan-only\n"
                "actual-egui-raw-input\n"
                "color_emoji_texture_present\n"
                "star_variation_selector_present\n",
            )

            failures = KucGuardrails(root).text_surface_storybook_artifact_boundary_failures()

            self.assertTrue(
                any("must not contain `egui::Canvas`" in failure for failure in failures), failures
            )
            self.assertTrue(
                any("must not contain `surface.apply_action(`" in failure for failure in failures),
                failures,
            )

    def test_accepts_text_surface_storybook_actual_egui_paint_plan_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            runtime = root / "crates/katana-ui-core-storybook/src/visual/text_surface_runtime.rs"
            artifact = root / "crates/katana-ui-core-storybook/src/visual/text_surface_artifact.rs"
            write_text(
                runtime,
                "EguiTextSurfaceAdapter\n"
                "adapter.show(ui, surface\n"
                "egui::RawInput\n"
                "fn run_scripted_sequence() {}\n"
                "TextSurfaceArtifactFrame\n"
                "TextSurfaceEvent\n"
                "fn actual_egui_script_is_deterministic_and_covers_editor_surface_events() {}\n"
                "fn scripted_artifact_writes_plan_only_png_gif_and_manifest() {}\n",
            )
            write_text(
                artifact,
                "TextSurfacePaintOperationKind\n"
                "fn render_artifact_frame() {}\n"
                "fn write_png() {}\n"
                "fn write_gif() {}\n"
                "adapter-paint-plan-only\n"
                "actual-egui-raw-input\n"
                "color_emoji_texture_present\n"
                "star_variation_selector_present\n",
            )

            failures = KucGuardrails(root).text_surface_storybook_artifact_boundary_failures()

            self.assertEqual([], failures)
