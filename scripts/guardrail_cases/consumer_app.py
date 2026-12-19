import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_generic_ui_contract, write_storybook_live_component_contract, write_text


class ConsumerAppTest(unittest.TestCase):
    def test_rejects_consumer_app_without_public_molecule_usage(self) -> None:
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
                root / "examples/kuc-consumer-app/src/lib.rs",
                "quick_search: SearchBox\n",
            )

            failures = KucGuardrails(root).generic_rust_ui_boundary_failures()

            self.assertTrue(
                any("workspace_select: SelectBox" in failure for failure in failures),
                failures,
            )

    def test_rejects_missing_generic_app_layout_contract(self) -> None:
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
            (root / "crates/katana-ui-core/tests/generic_rust_app_layout_contract.rs").unlink()

            failures = KucGuardrails(root).generic_rust_ui_boundary_failures()

            self.assertIn(
                "generic Rust UI boundary file is missing",
                failures[0],
            )

    def test_rejects_missing_generic_app_action_contract(self) -> None:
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
            (root / "crates/katana-ui-core/tests/generic_rust_app_action_contract.rs").unlink()

            failures = KucGuardrails(root).generic_rust_ui_boundary_failures()

            self.assertIn(
                "generic Rust UI boundary file is missing",
                failures[0],
            )

    def test_rejects_storybook_katana_icon_pack_fixture(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/bad.rs",
                "mod katana_svg_icons; enum KatanaSvgIcon { Search }\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/assets/katana-icons/ui/search.svg",
                "<svg />\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertEqual(3, len(failures))

    def test_accepts_storybook_live_component_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/page.rs",
                "fn page() { StoryCatalog::interactive_story(); }\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertEqual([], failures)
