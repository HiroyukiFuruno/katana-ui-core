import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_generic_ui_contract, write_text


class SvgOwnershipTest(unittest.TestCase):
    def test_rejects_katana_specific_svg_boundary_in_core(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_generic_ui_contract(root)
            write_text(
                root / "crates/katana-ui-core/src/render_model/typed_icon.rs",
                "pub struct UiIconProps { pub svg_source: String }\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/atom/typed.rs",
                "fn leading_svg_icon_slot() {}\n"
                "fn trailing_svg_icon_button() {}\n"
                "fn icon(svg_source: String) { UiIconProps::new(svg_source); }\n",
            )
            write_text(
                root
                / "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar/options.rs",
                "pub icon: Option<UiIconProps>\n"
                "pub fn svg_icon(mut self, value: UiIconProps) -> Self { self }\n"
                "fn icon(value: String) { UiIconProps::new(value); }\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/render_model/bad.rs",
                "pub enum KatanaSvgIcon { Search }\n",
            )

            failures = KucGuardrails(root).generic_rust_ui_boundary_failures()

            self.assertEqual(1, len(failures))
            self.assertIn("KUC core must stay generic", failures[0])

    def test_accepts_external_svg_props_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_generic_ui_contract(root)
            write_text(
                root / "crates/katana-ui-core/src/render_model/typed_icon.rs",
                "pub struct UiIconProps { pub svg_source: String }\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/atom/typed.rs",
                "fn leading_svg_icon_slot() {}\n"
                "fn trailing_svg_icon_button() {}\n"
                "fn icon(svg_source: String) { UiIconProps::new(svg_source); }\n",
            )
            write_text(
                root
                / "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar/options.rs",
                "pub icon: Option<UiIconProps>\n"
                "pub fn svg_icon(mut self, value: UiIconProps) -> Self { self }\n"
                "fn icon(value: String) { UiIconProps::new(value); }\n",
            )

            failures = KucGuardrails(root).generic_rust_ui_boundary_failures()

            self.assertEqual([], failures)
