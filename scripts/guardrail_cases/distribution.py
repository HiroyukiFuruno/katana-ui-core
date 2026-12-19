import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class DistributionTest(unittest.TestCase):
    def test_single_crate_distribution_requires_feature_gated_public_modules(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/Cargo.toml",
                "[features]\n"
                "default = []\n"
                'text-raster = ["dep:cosmic-text"]\n'
                'svg-raster = ["dep:resvg"]\n'
                'egui = ["text-raster", "svg-raster"]\n',
            )
            write_text(
                root / "crates/katana-ui-core/src/lib.rs",
                '#[cfg(feature = "egui")]\npub mod egui;\n'
                '#[cfg(feature = "text-raster")]\npub mod text_raster;\n'
                '#[cfg(feature = "svg-raster")]\npub mod svg_raster;\n',
            )
            for module in ("egui", "text_raster", "svg_raster"):
                write_text(root / f"crates/katana-ui-core/src/{module}/mod.rs", "")
            write_text(
                root / "crates/katana-ui-core/tests/egui_contract.rs",
                '#![cfg(feature = "egui")]\n',
            )

            failures = KucGuardrails(root).single_crate_distribution_failures()

            self.assertEqual([], failures)

    def test_single_crate_distribution_rejects_ungated_egui_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/Cargo.toml",
                "[features]\ndefault = []\n"
                'text-raster = []\nsvg-raster = []\n'
                'egui = ["text-raster", "svg-raster"]\n',
            )
            write_text(
                root / "crates/katana-ui-core/src/lib.rs",
                '#[cfg(feature = "egui")]\npub mod egui;\n'
                '#[cfg(feature = "text-raster")]\npub mod text_raster;\n'
                '#[cfg(feature = "svg-raster")]\npub mod svg_raster;\n',
            )
            for module in ("egui", "text_raster", "svg_raster"):
                write_text(root / f"crates/katana-ui-core/src/{module}/mod.rs", "")
            write_text(
                root / "crates/katana-ui-core/tests/egui_contract.rs",
                "use katana_ui_core::egui;\n",
            )

            failures = KucGuardrails(root).single_crate_distribution_failures()

            self.assertTrue(
                any("egui integration contract must be feature-gated" in item for item in failures),
                failures,
            )

    def test_single_crate_distribution_rejects_retired_package_reintroduction(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(root / "crates/katana-ui-core/Cargo.toml", "[features]\ndefault = []\n")
            write_text(root / "crates/katana-ui-core/src/lib.rs", "")
            write_text(
                root / "crates/katana-ui-core-egui-adapter/Cargo.toml",
                "[package]\nname = \"katana-ui-core-egui-adapter\"\n",
            )

            failures = KucGuardrails(root).single_crate_distribution_failures()

            self.assertTrue(
                any("retired capability must remain inside katana-ui-core" in item for item in failures),
                failures,
            )
