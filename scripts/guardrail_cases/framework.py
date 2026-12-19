import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class FrameworkTest(unittest.TestCase):
    def test_rejects_format_or_framework_tokens_in_generic_grid(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            grid = root / "crates/katana-ui-core/src/molecule/generic_grid"
            write_text(grid / "mod.rs", "struct Grid { formula: String }\n")
            write_text(
                root / "crates/katana-ui-core/src/render_model/typed_grid.rs",
                "struct Props;\n",
            )

            failures = KucGuardrails(root).generic_grid_boundary_failures()

            self.assertTrue(
                any("forbidden format or framework token `formula`" in it for it in failures),
                failures,
            )

    def test_accepts_neutral_generic_grid_boundary(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            grid = root / "crates/katana-ui-core/src/molecule/generic_grid"
            required = (
                grid / "mod.rs",
                grid / "axis.rs",
                grid / "axis_types.rs",
                grid / "component.rs",
                grid / "component_types.rs",
                grid / "geometry.rs",
                grid / "selection.rs",
                root / "crates/katana-ui-core/src/render_model/typed_grid.rs",
                root / "crates/katana-ui-core/src/render_model/typed_grid_types.rs",
                root / "crates/katana-ui-core/tests/generic_grid_axis_contract.rs",
                root / "crates/katana-ui-core/tests/generic_grid_component_contract.rs",
                root / "examples/kuc-consumer-app/tests/generic_public_contract.rs",
            )
            for path in required:
                write_text(path, "struct NeutralGrid;\n")
            write_text(root / "Cargo.toml", "[workspace]\n")
            write_text(root / "crates/katana-ui-core/Cargo.toml", "[dependencies]\n")

            failures = KucGuardrails(root).generic_grid_boundary_failures()

            self.assertEqual([], failures)

    def test_allows_optional_egui_dependency_outside_neutral_grid_module(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            grid = root / "crates/katana-ui-core/src/molecule/generic_grid"
            required = (
                grid / "mod.rs",
                grid / "axis.rs",
                grid / "axis_types.rs",
                grid / "component.rs",
                grid / "component_types.rs",
                grid / "geometry.rs",
                grid / "selection.rs",
                root / "crates/katana-ui-core/src/render_model/typed_grid.rs",
                root / "crates/katana-ui-core/src/render_model/typed_grid_types.rs",
                root / "crates/katana-ui-core/tests/generic_grid_axis_contract.rs",
                root / "crates/katana-ui-core/tests/generic_grid_component_contract.rs",
                root / "examples/kuc-consumer-app/tests/generic_public_contract.rs",
            )
            for path in required:
                write_text(path, "struct NeutralGrid;\n")
            write_text(
                root / "crates/katana-ui-core/Cargo.toml",
                "[dependencies]\negui = { workspace = true, optional = true }\n",
            )

            failures = KucGuardrails(root).generic_grid_boundary_failures()

            self.assertEqual([], failures)
